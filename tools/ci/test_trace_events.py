from contextlib import redirect_stderr, redirect_stdout
import io
import json
from pathlib import Path
import struct
import tempfile
import unittest
import uuid

if __package__:
    from . import trace_events
else:
    import trace_events


HEADER = struct.pack("<4sHBBQ", b"ETW0", 16, 0, 1, 0xBB8A052B88040E86)
GUID = uuid.UUID("12345678-9abc-def0-1234-56789abcdef0")


def sized(body):
    return struct.pack("<H", len(body) + 2) + body


def provider():
    # Include an optional trait after the NUL, not part of the name.
    return b"\x04" + GUID.bytes_le + sized(b"Example\0" + sized(b"\x01" + GUID.bytes_le))


def event(name, fields=b"", kind=6):
    return struct.pack("<BBBBQ", kind, 11, 4, 2, 0x8000000000000001) + sized(
        b"\x81\x80\x01" + name.encode() + b"\0" + fields)


class TraceEventsTests(unittest.TestCase):
    def test_blobs_and_fields(self):
        fields = (b"Result\0\x87\x8f\x80\x83\x00"  # INT32 with HRESULT and tags
                  b"Outer\0\x98\x01Inner\0\x98\x01Id\0\x0f"
                  b"List\0\x48Fixed\0\x26\x04\x00"
                  b"Opaque\0\x6e\x03\x00\xff\0\x01Reason\0\x01")
        data = (b"MZ" + HEADER + b"\0\0" + event("EncoderNotUsable", fields)
                + b"\0" * 9 + event("Other", kind=3) + provider() + b"\0\x01trailer")
        report = trace_events.inspect_file("file", data)
        self.assertIsNone(report["error"])
        self.assertEqual(report["providers"], [{"name": "Example", "guid": str(GUID)}])
        first, second = report["events"]
        self.assertEqual(first, dict(name="EncoderNotUsable", channel=11, level=4, opcode=2,
                                    keyword=0x8000000000000001, fields=[
            ["Result", "INT32"], ["Outer", "STRUCT"], ["Inner", "STRUCT"], ["Id", "GUID"],
            ["List", "UINT32[]"], ["Fixed", "UINT16[4]"], ["Opaque", "CUSTOM(BINARY)"],
            ["Reason", "UNICODESTRING"],
        ]))
        self.assertEqual(second["name"], "Other")
        self.assertEqual(second["fields"], [])

    def test_bad_blob_stops_only_its_block(self):
        for bad, note in [(b"\xfe" + event("Ignored"), "unknown blob"),
                          (event("Short")[:-1], "truncated"),
                          (event("BadTags", b"x\0\x81\x80\xff"), "truncated"),
                          (event("BadSize", b"x\0\x60\xff\xff"), "truncated"),
                          (b"", "truncated")]:
            with self.subTest(bad=bad), redirect_stderr(io.StringIO()) as errors:
                data = HEADER + event("Before") + bad + HEADER + event("Next") + b"\x01"
                report = trace_events.inspect_file("file", data)
                self.assertEqual([e["name"] for e in report["events"]], ["Before", "Next"])
                self.assertIn(note, errors.getvalue())

    def test_truncated_at_eof(self):
        for data in (HEADER[:-1], HEADER + provider()[:-2], HEADER + event("Short")[:-2]):
            with self.subTest(data=data), redirect_stderr(io.StringIO()) as errors:
                report = trace_events.inspect_file("file", data)
                self.assertIn("truncated", errors.getvalue())
                self.assertEqual(report["providers"], [])
                self.assertEqual(report["events"], [])

    def run_cli(self, *args):
        with redirect_stdout(io.StringIO()) as output:
            status = trace_events.main([str(arg) for arg in args])
        return status, output.getvalue()

    def test_cli(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "audio.dll"
            missing = Path(tmp) / "missing"
            path.write_bytes(HEADER + event("Encoder", b"x\0\x08") + event("Other", b"Encoder\0\x01")
                             + provider() + b"\x01")
            status, text = self.run_cli(path, "--match", "^enc")
            self.assertEqual(status, 0)
            self.assertIn("Encoder (level 4): x:UINT32", text.splitlines())
            self.assertNotIn("Other", text)
            status, text = self.run_cli(missing, path, "--match", "ER$", "--json")
            self.assertEqual(status, 0)
            absent, present = json.loads(text)
            self.assertTrue(absent["error"])
            self.assertEqual(len(present["providers"]), 1)
            self.assertEqual([e["name"] for e in present["events"]], ["Encoder", "Other"])
            self.assertEqual(self.run_cli(missing)[0], 1)
            path.write_bytes(HEADER[:-1] + b"?" + event("Decoy") + b"\x01")
            status, text = self.run_cli(path)
            self.assertEqual(status, 0)
            self.assertIn("no TraceLogging metadata block", text)
            self.assertNotIn("Decoy", text)
