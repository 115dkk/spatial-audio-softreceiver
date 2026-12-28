#!/usr/bin/env python3
"""List TraceLogging metadata in Windows binaries, without loading them.

    python trace_events.py FILE... [--match REGEX] [--json]

JSON is a list of file reports. The event blobs don't identify a provider;
providers and events are independent lists even within one metadata block.
"""
import argparse
import json
from pathlib import Path
import re
import struct
import sys
import uuid


# Windows SDK 10.0.26100.0, shared/TraceLoggingProvider.h:
# _TraceLoggingMetadata_t, _TlgBlob_t, _tlgProviderMetadata_t and
# _tlgEventMetadata_t. Blobs are packed, independent of pointer size.
HEADER = struct.Struct("<4sHBBQ")
MAGIC = 0xBB8A052B88040E86
EVENT = struct.Struct("<BBBQ")  # channel, level, opcode, keyword
IN_TYPES = (  # TlgIn_t
    "NULL UNICODESTRING ANSISTRING INT8 UINT8 INT16 UINT16 INT32 UINT32 INT64 UINT64 "
    "FLOAT DOUBLE BOOL32 BINARY GUID POINTER FILETIME SYSTEMTIME SID HEXINT32 HEXINT64 "
    "COUNTEDSTRING COUNTEDANSISTRING STRUCT COUNTEDBINARY"
).split()


class Reader:
    def __init__(self, data: bytes, start: int, end: int):
        self.data = data
        self.pos = start
        self.end = end

    def take(self, size):
        start = self.pos
        if start + size > self.end:
            raise ValueError("truncated metadata")
        self.pos += size
        return self.data[start:self.pos]

    def byte(self):
        return self.take(1)[0]

    def word(self):
        return int.from_bytes(self.take(2), "little")

    def remaining_blob(self):
        # RemainingSize includes the size word itself. Bound every name,
        # extension and custom type to this blob, not the rest of the file.
        size = self.word()
        if size < 2:
            raise ValueError("invalid RemainingSize")
        start = self.pos
        self.take(size - 2)
        return Reader(self.data, start, self.pos)

    def name(self):
        stop = self.data.find(b"\0", self.pos, self.end)
        if stop == -1:
            raise ValueError("truncated metadata name")
        return self.take(stop + 1 - self.pos)[:-1].decode("utf-8", errors="replace")

    def tags(self):
        while self.byte() & 0x80:
            pass


def read_event(block):
    channel, level, opcode, keyword = EVENT.unpack(block.take(EVENT.size))
    metadata = block.remaining_blob()
    metadata.tags()
    name = metadata.name()
    fields = []
    # A struct's OutType counts subsequent logical fields. They have the same
    # encoding as top-level fields, so list the declarations in wire order.
    while metadata.pos < metadata.end:
        field = metadata.name()
        flags = metadata.byte()
        if flags & 0x80 and metadata.byte() & 0x80:  # chained OutType, then tags
            metadata.tags()
        base = flags & 0x1f
        kind = IN_TYPES[base] if base < len(IN_TYPES) else f"type{base}"
        count = flags & 0x60
        if count == 0x20:
            kind += f"[{metadata.word()}]"
        elif count == 0x40:
            kind += "[]"  # count is in the payload, not in the metadata
        elif count == 0x60:
            metadata.take(metadata.word())  # TypeInfoSize, TypeInfo
            kind = f"CUSTOM({kind})"
        fields.append([field, kind])
    return dict(name=name, level=level, channel=channel, opcode=opcode, keyword=keyword, fields=fields)


def read_block(block, providers, events, match):
    _, size, version, _, _ = HEADER.unpack(block.take(HEADER.size))
    if version != 0 or size < HEADER.size:
        raise ValueError(f"unsupported metadata header (version {version}, size {size})")
    block.take(size - HEADER.size)
    while True:
        blob = block.byte()
        if blob == 0:  # linker padding
            continue
        if blob == 1:  # _TlgBlobEnd
            return
        if blob == 4:  # _TlgBlobProvider3
            guid = uuid.UUID(bytes_le=block.take(16))
            traits = block.remaining_blob()
            providers.append(dict(guid=str(guid), name=traits.name()))
        elif blob in (3, 6):  # _TlgBlobEvent3 and _TlgBlobEvent4 share a layout
            event = read_event(block)
            if not match or match.search(event["name"]):
                events.append(event)
        else:
            raise ValueError(f"unknown blob type {blob}")


def inspect_file(path, data, match=None):
    providers, events = [], []
    starts = []
    for signature in re.finditer(b"ETW0", data):
        start = signature.start()
        if start + HEADER.size > len(data):
            print(f"{path}: truncated metadata header at {start:#x}", file=sys.stderr)
        elif HEADER.unpack_from(data, start)[-1] == MAGIC:
            starts.append(start)
    for start, end in zip(starts, starts[1:] + [len(data)]):
        block = Reader(data, start, end)
        try:
            read_block(block, providers, events, match)
        except ValueError as error:
            print(f"{path}: block at {start:#x}: {error}", file=sys.stderr)
    return dict(file=str(path), providers=providers, events=events,
                error=None if starts else "no TraceLogging metadata block")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="+", type=Path)
    parser.add_argument("--match", help="event name regular expression (case insensitive)")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    try:
        match = re.compile(args.match, re.IGNORECASE) if args.match else None
    except re.error as error:
        parser.error(f"--match: {error}")
    reports = []
    read = False
    for path in args.files:
        try:
            data = path.read_bytes()
        except OSError as error:
            reports.append(dict(file=str(path), providers=[], events=[], error=error.strerror))
            continue
        read = True
        reports.append(inspect_file(path, data, match))
    if args.json:
        print(json.dumps(reports, indent=2))
    else:
        for report in reports:
            print(f"{report['file']}: {report['error'] or ''}".rstrip())
            for provider in report["providers"]:
                print(f"Provider {provider['guid']} {provider['name']}")
            for event in report["events"]:
                fields = ", ".join(f"{name}:{kind}" for name, kind in event["fields"])
                print(f"{event['name']} (level {event['level']}): {fields}".rstrip())
    return 0 if read else 1


if __name__ == "__main__":
    sys.exit(main())
