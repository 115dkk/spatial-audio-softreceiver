"""The list of formats Windows caches for an endpoint (tools/ci/format-cache.ps1)."""
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import unittest

SCRIPT = Path(__file__).with_name("format-cache.ps1")
AUDIO = bytes.fromhex("0000 1000 8000 00aa00389b71")
IEC = bytes.fromhex("ea0c 1000 8000 00aa00389b71")


def entry(data1, tail, channels, rate, bits, mask, iec=False):
    """Five periods and a WAVEFORMATEXTENSIBLE, or its longer IEC 61937 kin."""
    align = channels * bits // 8
    return struct.pack("<5I", *[rate // 100] * 5) + struct.pack(
        "<HHIIHHHHI", 0xFFFE, channels, rate, rate * align, align, bits, 34 if iec else 22, bits, mask,
    ) + struct.pack("<I", data1) + tail + (struct.pack("<3I", 48000, 8, 0) if iec else b"")


class FormatCacheTests(unittest.TestCase):
    def read(self, pwsh, reader, entries, count):
        blob = struct.pack("<8s2I", b"\x41\0\0\0\x01\0\0\0", 10, 1) + bytes(16) + struct.pack("<I", count) + b"".join(entries)
        command = f"""{reader}
try {{ ConvertTo-Json -Compress -InputObject (Read-Entries ([Convert]::FromHexString($env:BLOB))) }} catch {{ "refused: $($_.Exception.Message)" }}"""
        return subprocess.run([pwsh, "-NoProfile", "-NonInteractive", "-Command", command],
                              env={**os.environ, "BLOB": blob.hex()}, capture_output=True, text=True, check=True)

    def test_a_list_cut_short_or_with_other_formats_is_not_misread(self):
        pwsh = os.environ.get("SSR_TEST_PWSH") or shutil.which("pwsh")
        if not pwsh:
            self.skipTest("set SSR_TEST_PWSH to run the script's own reader")
        reader = re.search(r"^\$Mat = .*?^}", SCRIPT.read_text(encoding="utf-8-sig"), re.M | re.S)[0]
        mat = entry(0x030C, IEC, 8, 192000, 16, 0x63F, iec=True)
        self.assertEqual(self.read(pwsh, reader, [mat[:-12]], 1).stdout.strip(), "refused: the list ends inside entry 1 of 1")
        self.assertEqual(self.read(pwsh, reader, [mat], 2).stdout.strip(), "refused: the list says 2 entries and ends after 1")
        # Data1 of MAT 2.1 in a GUID of another family, and a format named by its tag alone.
        foreign = entry(0x030C, bytes.fromhex("ea0c 9999 8888 112233445566"), 8, 192000, 16, 0x63F)
        plain = struct.pack("<5I", *[480] * 5) + struct.pack("<HHIIHHH", 1, 2, 48000, 192000, 4, 16, 0)
        found = [one["format"] for one in json.loads(self.read(pwsh, reader, [foreign, plain, mat], 3).stdout)]
        self.assertEqual(found, ["0000030c-0cea-9999-8888-112233445566", "tag-0001", "mat21"])

    def test_longer_entries_do_not_shift_the_ones_after_them(self):
        pwsh = os.environ.get("SSR_TEST_PWSH") or shutil.which("pwsh")
        if not pwsh:
            self.skipTest("set SSR_TEST_PWSH to run the script's own reader")
        source = SCRIPT.read_text(encoding="utf-8-sig")
        reader = re.search(r"^\$Mat = .*?^}", source, re.M | re.S)[0]
        entries = [
            entry(3, AUDIO, 8, 48000, 32, 0x63F),
            entry(0x030C, IEC, 8, 192000, 16, 0x63F, iec=True),
            entry(0x070C, IEC, 8, 192000, 16, 0x63F, iec=True),
            entry(1, AUDIO, 2, 44100, 16, 3),
        ]
        run = self.read(pwsh, reader, entries, len(entries))
        found = [(one["format"], one["channels"], one["rate"], one["bits"], one["mask"]) for one in json.loads(run.stdout)]
        self.assertEqual(found, [("float", 8, 48000, 32, "0x63f"), ("mat21", 8, 192000, 16, "0x63f"),
                                 ("mat21-profile4", 8, 192000, 16, "0x63f"), ("pcm", 2, 44100, 16, "0x3")], run.stderr)


if __name__ == "__main__":
    unittest.main()
