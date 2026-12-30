"""Gives the two EDID monitors of Microsoft's IndirectDisplay sample an audio
block (experiment, not for merging): the first takes Dolby Atmos over HDMI, the
second plain stereo.

    python idd_patch.py DIR   # DIR has Driver.cpp and Driver.h
"""
from pathlib import Path
import re
import sys

ATMOS = bytes.fromhex(
    "02031b40"          # CTA-861, basic audio
    "2c" "0f7f07" "150750" "570603" "675403"  # LPCM 8 ch, AC-3, E-AC-3 with JOC, MAT with objects
    "835f0000"          # speakers
    "65030c001000")     # HDMI
STEREO = bytes.fromhex("02031240" "23" "090707" "83010000" "65030c002000")


def checked(block):
    block = bytes(block).ljust(127, b"\0")[:127]
    return block + bytes([-sum(block) % 256])


def edid(base, extension):
    base = bytearray(base)
    assert len(base) == 128 and sum(base) % 256 == 0
    base[20] = base[20] & 0xF0 | 0x02   # the interface: HDMI, not DisplayPort
    base[126] = 1                       # one extension
    return checked(base[:127]) + checked(extension)


def patch(source, header):
    blocks = list(re.finditer(r"\{\s*((?:0x[0-9A-Fa-f]{2}\s*,\s*){127}0x[0-9A-Fa-f]{2})\s*\}", source))
    assert len(blocks) == 2, len(blocks)
    for found, extension in reversed(list(zip(blocks, (ATMOS, STEREO)))):
        base = bytes(int(one, 16) for one in re.findall(r"0x([0-9A-Fa-f]{2})", found[1]))
        body = ",".join(f"0x{one:02X}" for one in edid(base, extension))
        source = source[: found.start()] + "{" + body + "}" + source[found.end():]
    assert header.count("szEdidBlock = 128") == 1
    return source, header.replace("szEdidBlock = 128", "szEdidBlock = 256")


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    source, header = (folder / name for name in ("Driver.cpp", "Driver.h"))
    new = patch(source.read_text(encoding="utf-8-sig"), header.read_text(encoding="utf-8-sig"))
    source.write_text(new[0], encoding="utf-8")
    header.write_text(new[1], encoding="utf-8")
    print("patched", folder)
