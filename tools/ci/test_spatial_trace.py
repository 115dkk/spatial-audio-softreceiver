"""The recording volunteers send holds no names (tools/ci/spatial-trace.ps1)."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import unittest

SCRIPT = Path(__file__).with_name("spatial-trace.ps1")
ENDPOINT = "{0.0.0.00000000}.{498a91eb-522a-4916-ae12-75ff66c7e65e}"
ENCODER = "{a289735d-fa3e-4e35-9d7d-b6f896acb2e7}"


class SpatialTraceTests(unittest.TestCase):
    def test_the_events_that_answer_are_kept(self):
        """What was asked for, what became of it, and the refusals (#150)."""
        source = SCRIPT.read_text(encoding="utf-8-sig")
        patterns = [re.search(rf"^\${name} = '(.*)'\s*$", source, re.M)[1]
                    for name in ("EncoderEvents", "ServiceEvents")]
        def kept(event):
            # PowerShell's -match ignores case.
            return [bool(re.search(pattern, event, re.I)) for pattern in patterns]
        # Kept, and by the filter that takes the free text out.
        for event in ("EncoderNotUsable", "SetDeviceSpatialSettingsRPC", "SetDeviceSpatialSettingsNullFormat",
                      "SetSpatialAudioSettingsTarget", "SetSpatialAudioSettingsFailed", "SetSpatialSettingsFailed",
                      "SetSpatialAudioSettingsNotSupported", "SetSpatialAudioEndpointSettings",
                      "GetSpatialFormatForAudioFormatDisableInMAT"):
            self.assertEqual(kept(event), [True, False], event)
        for event in ("AudioSessionCreated", "SetEndpointVolume", "ProcessName"):
            self.assertEqual(kept(event), [False, False], event)

    def test_numbers_and_ids_stay_and_text_goes(self):
        pwsh = os.environ.get("SSR_TEST_PWSH") or shutil.which("pwsh")
        if not pwsh:
            self.skipTest("set SSR_TEST_PWSH to run the script's own filter")
        source = SCRIPT.read_text(encoding="utf-8-sig")
        function = re.search(r"^function Protect-ServiceValue.*?^}", source, re.M | re.S)[0]
        cases = [
            ("EndpointId", ENDPOINT, ENDPOINT),
            ("SpatialEncoderId", ENCODER, ENCODER),
            # tracerpt pads numbers, as the first recording showed.
            ("SamplesPerSec", "  192000", "192000"),
            ("Mask", "    1599", "1599"),
            ("License HResult", "-2147024891", "-2147024891"),
            ("SpatialEnabled", "Disabled", "Disabled"),
            ("SpatialAudioEnabled", "true", "true"),
            ("Reason", "No license", "No license"),
            ("Reason", r"C:\Users\someone\app.exe", "(text, 24 characters)"),
            ("FriendlyName", "Someone's TV", "(text, 12 characters)"),
            ("ProcessName", "chrome", "(text, 6 characters)"),
            ("DeepLink", "", "(text, 0 characters)"),
        ]
        asked = json.dumps([[name, value] for name, value, _ in cases])
        command = f"""{function}
foreach ($case in (ConvertFrom-Json -InputObject $env:CASES)) {{ Protect-ServiceValue $case[0] $case[1] }}"""
        run = subprocess.run(
            [pwsh, "-NoProfile", "-NonInteractive", "-Command", command],
            env={**os.environ, "CASES": asked}, capture_output=True, text=True, check=True)
        self.assertEqual(run.stdout.splitlines(), [kept for _, _, kept in cases], run.stderr)


if __name__ == "__main__":
    unittest.main()
