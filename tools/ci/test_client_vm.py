"""What the guest may read and write on the host (tools/ci/client-vm/host.py)."""
from http.client import HTTPConnection
from http.server import ThreadingHTTPServer
import importlib.util
from pathlib import Path
import tempfile
import threading
import unittest

SCRIPT = Path(__file__).with_name("client-vm") / "host.py"
SPEC = importlib.util.spec_from_file_location("client_vm_host", SCRIPT)
host = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(host)


class FakeMachine:
    def __init__(self, folder):
        self.serve, self.out = folder / "serve", folder / "out"
        self.serve.mkdir()
        self.out.mkdir()
        self.said, self.pictures = [], []
        self.heard = self.verdict = None

    def say(self, text):
        self.said.append(text)

    def picture(self, name):
        self.pictures.append(name)


class ClientVmTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        self.machine = FakeMachine(self.folder)
        server = ThreadingHTTPServer(("127.0.0.1", 0), host.handler(self.machine))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.port = server.server_port

    def ask(self, method, path, body=b""):
        connection = HTTPConnection("127.0.0.1", self.port, timeout=10)
        try:
            connection.request(method, path, body)
            answer = connection.getresponse()
            return answer.status, answer.read()
        finally:
            connection.close()

    def test_the_guest_reads_only_what_is_served(self):
        (self.machine.serve / "kit.zip").write_bytes(b"kit")
        (self.folder / "secret").write_bytes(b"secret")
        self.assertEqual(self.ask("GET", "/kit.zip"), (200, b"kit"))
        for path in ("/missing", "/../secret", "/..%2fsecret", "/", "/.."):
            self.assertEqual(self.ask("GET", path), (404, b""), path)

    def test_a_frozen_machine_says_which_driver_each_processor_is_in(self):
        drivers = host.read_drivers("fffff80200000000 ntoskrnl.exe\nfffff80312340000 ours.sys\n")
        registers = (
            "\nCPU#0\nRAX=0000000000000000 RBX=0000000000000000 RCX=0000000000000000 RDX=0000000000000000\n"
            "RIP=fffff80312341234 RFL=00000046 [---Z-P-] CPL=0 II=0 A20=1 SMM=0 HLT=0\n"
            "\nCPU#1\nRIP=fffff80200000010 RFL=00000246 [---Z-P-] CPL=0 II=0 A20=1 SMM=0 HLT=1\n"
            "\nCPU#2\nRIP=00007ff600001000 RFL=00000246 [---Z-P-] CPL=3 II=0 A20=1 SMM=0 HLT=0\n"
        )
        self.assertEqual(host.processors(registers, drivers), [
            "processor 0 in ours.sys+0x1234, ring 0",
            "processor 1 in ntoskrnl.exe+0x10, ring 0, halted",
            "processor 2 in 0x7ff600001000, ring 3",
        ])

    def test_a_setup_that_stopped_is_restarted_once(self):
        frozen = host.Frozen()
        self.assertFalse(any(frozen.see(bytes([minute])) for minute in range(9)))
        same = [frozen.see(b"spinner") for _ in range(20)]
        self.assertEqual(same.index(True), 5)
        self.assertEqual(sum(same), 1)

    def test_results_stay_in_one_folder(self):
        self.assertEqual(self.ask("PUT", "/out/api-trace.json", b"{}")[0], 200)
        self.assertEqual((self.machine.out / "api-trace.json").read_bytes(), b"{}")
        for path in ("/out/../x", "/out/a/b", "/out/", "/out/.hidden", "/x/y"):
            self.assertEqual(self.ask("PUT", path, b"no")[0], 400, path)
        self.assertEqual([file.name for file in self.machine.out.iterdir()], ["api-trace.json"])

    def test_the_guest_speaks_and_ends_the_run(self):
        self.assertIsNone(self.machine.heard)
        self.assertEqual(self.ask("POST", "/log", "빌드 26300".encode())[0], 200)
        self.assertEqual(self.machine.said, ["빌드 26300"])
        self.assertIsNotNone(self.machine.heard)
        self.assertEqual(self.ask("POST", "/shot/settings-list")[0], 200)
        self.assertEqual(self.ask("POST", "/shot/../x")[0], 400)
        self.assertEqual(self.machine.pictures, ["settings-list"])
        self.assertEqual(self.ask("POST", "/done", b"failed: a step\n")[0], 200)
        self.assertEqual(self.machine.verdict, "failed: a step")


if __name__ == "__main__":
    unittest.main()
