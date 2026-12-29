#!/usr/bin/env python3
"""Fail when a program we ship needs a library that a new Windows lacks.

    python3 check_imports.py FILE_OR_FOLDER...

Reads the import and delay-import tables of every .exe and .dll. The Visual
C++ runtime is a separate install; our programs carry it inside instead (ADR
0050), and one that asks for it does not start on a PC where no other program
has brought it. The driver (.sys) is not looked at.
"""
from pathlib import Path
import re
import struct
import sys

# What Visual C++ redistributes. ucrtbase and api-ms-win-crt-* are Windows'.
SEPARATE = re.compile(r"(vcruntime|msvcp|msvcr|concrt|vcomp|vcamp|vccorlib|mfc|atl)\d+.*\.dll", re.IGNORECASE)


def imports(data):
    """The names of the DLLs a PE file links to, delay-loaded ones included."""
    if data[:2] != b"MZ":
        raise ValueError("not a PE file")
    header = struct.unpack_from("<I", data, 0x3C)[0]
    if data[header:header + 4] != b"PE\0\0":
        raise ValueError("not a PE file")
    sections, optional_size = struct.unpack_from("<H12xH", data, header + 6)
    optional = header + 24
    wide = struct.unpack_from("<H", data, optional)[0] == 0x20B
    directories = optional + (112 if wide else 96)
    count = struct.unpack_from("<I", data, directories - 4)[0]
    table = [struct.unpack_from("<IIII", data, optional + optional_size + 40 * index + 8) for index in range(sections)]

    def offset(address):
        for size, start, raw_size, raw in table:
            if start <= address < start + max(size, raw_size):
                return raw + address - start
        raise ValueError(f"address {address:#x} is in no section")

    names = []
    # Directory 1: 20-byte entries, the name at 12. Directory 13: 32 and 4.
    for index, size, name_at in ((1, 20, 12), (13, 32, 4)):
        if index >= count:
            continue
        address = struct.unpack_from("<I", data, directories + 8 * index)[0]
        at = offset(address) if address else None
        while at is not None:
            name = struct.unpack_from("<I", data, at + name_at)[0]
            if not name:
                break
            start = offset(name)
            names.append(data[start:data.index(b"\0", start)].decode("ascii"))
            at += size
    return names


def files(arguments):
    for argument in map(Path, arguments):
        if argument.is_dir():
            yield from sorted(path for path in argument.rglob("*") if path.suffix.lower() in (".exe", ".dll"))
        else:
            yield argument


def main(arguments):
    looked, bad = 0, 0
    for path in files(arguments):
        looked += 1
        names = imports(path.read_bytes())
        separate = sorted({name for name in names if SEPARATE.fullmatch(name)})
        bad += bool(separate)
        print(f"{'FAIL' if separate else 'ok  '} {path}: " + (f"needs {', '.join(separate)}" if separate else f"{len(names)} libraries, all of Windows"))
    if not looked:
        print("no .exe or .dll to look at")
    return 1 if bad or not looked else 0


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    sys.exit(main(sys.argv[1:]))
