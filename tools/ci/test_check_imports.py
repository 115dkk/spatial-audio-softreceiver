"""Which libraries a PE file asks for (tools/ci/check_imports.py)."""
import contextlib
import io
from pathlib import Path
import struct
import tempfile
import unittest

import check_imports


def pe(linked=(), delayed=()):
    """The least of a 64-bit PE file that check_imports reads."""
    base, start = 0x1000, 0x400  # where the one section is, in memory and in the file
    tables = 20 * (len(linked) + 1) + 32 * (len(delayed) + 1)
    names, body = b"", b""
    for name in linked:
        body += struct.pack("<5I", 0, 0, 0, base + tables + len(names), 0)
        names += name.encode() + b"\0"
    body += bytes(20)
    for name in delayed:
        body += struct.pack("<8I", 1, base + tables + len(names), 0, 0, 0, 0, 0, 0)
        names += name.encode() + b"\0"
    body += bytes(32) + names
    directories = [(0, 0)] * 16
    directories[1] = (base, 20) if linked else (0, 0)
    directories[13] = (base + 20 * (len(linked) + 1), 32) if delayed else (0, 0)
    optional = struct.pack("<H", 0x20B).ljust(108, b"\0") + struct.pack("<I", 16)
    optional += b"".join(struct.pack("<II", *one) for one in directories)
    header = b"MZ".ljust(0x3C, b"\0") + struct.pack("<I", 0x40)
    header += b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664, 1, 0, 0, 0, len(optional), 0) + optional
    header += b".rdata\0\0" + struct.pack("<IIII", len(body), base, len(body), start) + bytes(16)
    return header.ljust(start, b"\0") + body


class CheckImportsTests(unittest.TestCase):
    def run_on(self, **files):
        with tempfile.TemporaryDirectory() as folder:
            for name, data in files.items():
                Path(folder, name.replace("_", ".")).write_bytes(data)
            said = io.StringIO()
            with contextlib.redirect_stdout(said):
                code = check_imports.main([folder])
            return code, said.getvalue()

    def test_linked_and_delay_loaded_names(self):
        self.assertEqual(check_imports.imports(pe(["KERNEL32.dll", "ole32.dll"], ["ksuser.dll"])),
                         ["KERNEL32.dll", "ole32.dll", "ksuser.dll"])
        self.assertEqual(check_imports.imports(pe()), [])
        with self.assertRaises(ValueError):
            check_imports.imports(b"#!/bin/sh\n")

    def test_the_runtime_of_visual_cpp_fails(self):
        for name in ("VCRUNTIME140.dll", "vcruntime140_1.dll", "MSVCP140.dll", "CONCRT140.dll"):
            code, said = self.run_on(app_exe=pe(["KERNEL32.dll", name]))
            self.assertEqual(code, 1, name)
            self.assertIn(f"needs {name}", said)
        self.assertEqual(self.run_on(app_dll=pe(delayed=["VCRUNTIME140.dll"]))[0], 1)

    def test_what_windows_has_passes(self):
        code, said = self.run_on(app_exe=pe(["KERNEL32.dll", "ucrtbase.dll", "api-ms-win-crt-heap-l1-1-0.dll"]), readme_txt=b"")
        self.assertEqual(code, 0, said)

    def test_an_empty_folder_is_not_a_pass(self):
        self.assertEqual(self.run_on(readme_txt=b"")[0], 1)


if __name__ == "__main__":
    unittest.main()
