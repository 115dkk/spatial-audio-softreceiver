"""What Dolby Access said of each output, read from its logs (tools/ci/dolby-answers.ps1)."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("dolby-answers.ps1")
ID = "{11111111-2222-3333-4444-5555555555aa}"
OTHER = "{99999999-2222-3333-4444-5555555555bb}"


def answer(time, endpoint, codec, capable):
    return (
        f"[2026/12/30 {time}.100][INF][RequestProcessor.cs+<ProcessRequest>]::0a:: GetLicenseInfo response details:\n"
        f"\tAudioRendererId: \\\\?\\SWD#MMDEVAPI#{{0.0.0.00000000}}.{endpoint.upper()}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}\n"
        f"\tMediaCodecName: {codec}\n\tSku: Retail\n\tIsTrial: False\n"
        f"\tExpirationDate: 12/31/9999 11:59:59 PM +00:00\n\tIsAudioRendererCapable: {capable}\n"
        f"[2026/12/30 {time}.101][INF][SpatialCodecsAppService.cs+<_onRequestReceived>]::0a:: "
        "Response message : [Status, OK] [IsAudioRendererCapable, True]\n"
    )


class DolbyAnswersTests(unittest.TestCase):
    def test_the_last_answer_counts_and_the_others_are_not_lost(self):
        pwsh = os.environ.get("SSR_TEST_PWSH") or shutil.which("pwsh")
        if not pwsh:
            self.skipTest("set SSR_TEST_PWSH to run the script")
        with tempfile.TemporaryDirectory() as folder:
            Path(folder, "appservice_20261230.log").write_text(
                answer("01:00:00", ID, "DolbyAtmosForHomeTheater", True)
                + answer("01:00:01", ID, "DolbyAtmosForHeadphones", True)
                + answer("01:00:02", OTHER, "DolbyAtmosForHomeTheater", True)
                + answer("02:00:00", ID, "DolbyAtmosForHomeTheater", False), encoding="utf-8")
            Path(folder, "DolbyAccess_20261230.log").write_text(
                "[2026/12/30 01:30:00.671][ERR][AudioEndpointService.cs+<_sendLogFailed>]::[AppCenter] Setting codec failed\n"
                "\tCodec: DolbyAtmosForHomeTheater\n\tForm Factor: DigitalAudioDisplayDevice\n\tHardware ID: USB\\VID_1234&PID_5678\\SN42\n"
                "\tStatus: Invalid request\n\tStatus details: Cannot open C:\\Users\\some body\\x.dat\n"
                "[2026/12/30 01:30:00.700][INF][AudioEndpointService.cs+<x>]::Device: somebody's headphones\n", encoding="utf-8")
            # Not a name the app gives.
            Path(folder, "appservice_20261230_someone.log").write_text(answer("03:00:00", ID, "DolbyAtmosForHomeTheater", True), encoding="utf-8")
            out = Path(folder, "answers.json")
            subprocess.run([pwsh, "-NoProfile", "-NonInteractive", "-File", str(SCRIPT), "-Logs", folder, "-Out", str(out)],
                           capture_output=True, text=True, check=True)
            said = out.read_text(encoding="utf-8")
        report = json.loads(said)
        self.assertEqual(report["logs"], ["appservice_20261230.log", "DolbyAccess_20261230.log"])
        outputs = {one["id"]: one["answers"] for one in report["outputs"]}
        self.assertEqual(outputs[ID]["DolbyAtmosForHomeTheater"], {
            "capable": False, "sku": "Retail", "last": "2026/12/30 02:00:00", "said_true": 1, "said_false": 1})
        self.assertTrue(outputs[ID]["DolbyAtmosForHeadphones"]["capable"])
        self.assertTrue(outputs[OTHER]["DolbyAtmosForHomeTheater"]["capable"])
        self.assertEqual(report["setup"], [{
            "time": "2026/12/30 01:30:00", "result": "failed", "codec": "DolbyAtmosForHomeTheater",
            "form_factor": "DigitalAudioDisplayDevice", "hardware_id": "USB\\VID_1234&PID_5678", "status": "Invalid request",
            "status_details": "Cannot open (path)"}])
        for private in ("somebody", "some body", "someone", "SN42"):
            self.assertNotIn(private, said)

    def test_a_failure_is_named_without_the_path_it_met(self):
        pwsh = os.environ.get("SSR_TEST_PWSH") or shutil.which("pwsh")
        if not pwsh:
            self.skipTest("set SSR_TEST_PWSH to run the script")
        with tempfile.TemporaryDirectory(prefix="somebody") as folder:
            # A log that is listed and cannot be read.
            try:
                Path(folder, "appservice_20261230.log").symlink_to(Path(folder, "gone"))
            except OSError:
                self.skipTest("no symbolic links here")
            run = subprocess.run([pwsh, "-NoProfile", "-NonInteractive", "-File", str(SCRIPT), "-Logs", folder],
                                 capture_output=True, text=True, check=True)
        errors = json.loads(run.stdout)["errors"]
        self.assertTrue(any(one.startswith("logs: ") for one in errors), errors)
        self.assertNotIn("somebody", run.stdout)

    def test_a_state_with_more_bits_is_the_state_everywhere(self):
        """0x10000001 is an active output: every reader of the registry's value masks it."""
        readers = [path for path in SCRIPT.parent.glob("*.ps1") if "MMDevices\\Audio" in path.read_text(encoding="utf-8-sig")
                   and "DeviceState" in path.read_text(encoding="utf-8-sig")]
        self.assertGreaterEqual(len(readers), 4)
        for path in readers:
            self.assertIn("-band 0xf)", path.read_text(encoding="utf-8-sig"), path.name)


if __name__ == "__main__":
    unittest.main()
