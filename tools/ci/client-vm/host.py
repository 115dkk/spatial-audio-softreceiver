#!/usr/bin/env python3
"""Run Windows in a throwaway QEMU/KVM machine and collect what it finds.

    python3 host.py --iso WINDOWS.iso --config CONFIG.iso --serve DIR --out DIR

The guest reaches this process at http://10.0.2.2:8080 (QEMU's address for the
host): GET /NAME reads a file of --serve, PUT /out/NAME stores one in --out,
POST /log prints lines, POST /shot/NAME takes a picture of the screen, and
POST /done ends the run with the guest's word (ok or failed). A picture is
also taken every minute, which is all there is to see when setup stops.
"""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import re
import shutil
import socket
import subprocess
import sys
import threading
import time

NAME = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,120}")
FIRMWARE = Path("/usr/share/OVMF")


def wait_for(path, what, seconds=20):
    for _ in range(seconds * 10):
        if Path(path).exists():
            return
        time.sleep(0.1)
    sys.exit(f"{what} did not appear at {path}")


class Qmp:
    """QEMU's machine protocol: one command at a time, events printed."""

    def __init__(self, path, say):
        self.say = say
        self.lock = threading.Lock()
        self.socket = socket.socket(socket.AF_UNIX)
        wait_for(path, "QEMU's control socket")
        self.socket.connect(str(path))
        self.lines = self.socket.makefile("r", encoding="utf-8")
        json.loads(self.lines.readline())
        self.run("qmp_capabilities")

    def run(self, command, **arguments):
        with self.lock:
            request = {"execute": command, "arguments": arguments}
            self.socket.sendall(json.dumps(request).encode() + b"\n")
            while line := self.lines.readline():
                answer = json.loads(line)
                if "event" in answer:
                    if answer["event"] in ("RESET", "SHUTDOWN", "GUEST_PANICKED"):
                        self.say(f"machine: {answer['event']}")
                    continue
                if "error" in answer:
                    raise RuntimeError(f"{command}: {answer['error']['desc']}")
                return answer.get("return")
            raise RuntimeError(f"{command}: QEMU closed the connection")


class Machine:
    def __init__(self, options):
        self.serve = Path(options.serve)
        self.out = Path(options.out)
        self.out.mkdir(parents=True, exist_ok=True)
        self.started = time.monotonic()
        self.heard = None
        self.verdict = None
        self.log = (self.out / "guest.log").open("a", encoding="utf-8")
        self.print_lock = threading.Lock()
        work = Path(options.work)
        work.mkdir(parents=True, exist_ok=True)
        disk = work / "disk.qcow2"
        subprocess.run(["qemu-img", "create", "-q", "-f", "qcow2", disk, "80G"], check=True)
        # A firmware that can do Secure Boot, with no keys enrolled: Windows
        # setup asks for the ability, and test signing needs it to be off.
        variables = work / "vars.fd"
        shutil.copy(FIRMWARE / "OVMF_VARS_4M.fd", variables)
        tpm = work / "tpm"
        tpm.mkdir(exist_ok=True)
        self.tpm = subprocess.Popen(
            ["swtpm", "socket", "--tpm2", "--tpmstate", f"dir={tpm}", "--ctrl", f"type=unixio,path={tpm}/socket"])
        wait_for(tpm / "socket", "the TPM's socket")
        monitor = work / "qmp"
        self.qemu = subprocess.Popen([
            "qemu-system-x86_64", "-enable-kvm", "-name", "client", "-nodefaults", "-display", "none",
            "-machine", "q35,smm=on", "-m", "8G", "-smp", "4,sockets=1,cores=4,threads=1",
            "-cpu", "host,migratable=no,hv_relaxed,hv_vapic,hv_spinlocks=0x1fff,hv_time,hv_vpindex,"
                    "hv_runtime,hv_synic,hv_stimer,hv_reset,hv_frequencies",
            "-global", "driver=cfi.pflash01,property=secure,value=on",
            "-global", "ICH9-LPC.disable_s3=1",
            "-drive", f"if=pflash,format=raw,readonly=on,file={FIRMWARE}/OVMF_CODE_4M.secboot.fd",
            "-drive", f"if=pflash,format=raw,file={variables}",
            "-chardev", f"socket,id=tpm,path={tpm}/socket", "-tpmdev", "emulator,id=tpm0,chardev=tpm",
            "-device", "tpm-crb,tpmdev=tpm0",
            "-drive", f"id=disk,if=none,format=qcow2,cache=unsafe,discard=unmap,file={disk}",
            "-device", "nvme,drive=disk,serial=client,bootindex=0",
            "-drive", f"id=setup,if=none,media=cdrom,readonly=on,file={options.iso}",
            "-device", "ide-cd,drive=setup,bus=ide.0,bootindex=1",
            "-drive", f"id=config,if=none,media=cdrom,readonly=on,file={options.config}",
            "-device", "ide-cd,drive=config,bus=ide.1",
            "-device", "VGA,edid=on,xres=1600,yres=1000",
            "-device", "qemu-xhci", "-device", "usb-tablet", "-device", "usb-kbd",
            "-netdev", "user,id=net", "-device", "e1000e,netdev=net",
            # An output that is not ours, for the app to play to. What it
            # plays goes nowhere.
            "-audiodev", "none,id=sound", "-device", "ich9-intel-hda", "-device", "hda-output,audiodev=sound",
            "-rtc", "base=utc,driftfix=slew",
            "-qmp", f"unix:{monitor},server=on,wait=off",
        ])
        self.qmp = Qmp(monitor, self.say)

    def say(self, text):
        elapsed = int(time.monotonic() - self.started)
        with self.print_lock:
            for line in text.splitlines():
                line = f"[{elapsed // 60:3}:{elapsed % 60:02}] {line}"
                print(line, flush=True)
                self.log.write(line + "\n")
            self.log.flush()

    def picture(self, name):
        target = (self.out / f"{name}.png").resolve()
        self.qmp.run("screendump", filename=str(target), format="png")
        return target

    def press(self, *keys):
        self.qmp.run("send-key", keys=[{"type": "qcode", "data": key} for key in keys])

    def where_it_stands(self):
        """What each processor runs, three times: with every one halted the
        machine waits for an interrupt that does not come, and one that stays
        in a driver tells which (guest.ps1 has written down where they are)."""
        listed = self.out / "drivers.txt"
        drivers = read_drivers(listed.read_text(encoding="utf-8")) if listed.exists() else []
        self.say(f"QEMU says it is {self.qmp.run('query-status')['status']}")
        for _ in range(3):
            registers = self.qmp.run("human-monitor-command", **{"command-line": "info registers -a"})
            self.say("; ".join(processors(registers, drivers)))
            time.sleep(1)

    def run(self, patience, silence, limit):
        """Minutes: `patience` until the guest first speaks, `silence` between
        its words after that, `limit` in all."""
        # "Press any key to boot from CD or DVD", which is asked once more
        # after setup restarts; by then the disk comes first.
        for _ in range(15):
            time.sleep(1)
            self.press("ret")
        last = 0
        setup, work = Frozen(), Frozen()
        while self.verdict is None:
            time.sleep(2)
            minutes = (time.monotonic() - self.started) / 60
            if self.qemu.poll() is not None:
                self.say(f"QEMU ended with {self.qemu.returncode}")
                self.verdict = "failed: the machine stopped"
            elif int(minutes) > last:
                last = int(minutes)
                try:
                    shown = self.picture(f"minute-{last:03}").read_bytes()
                    if self.heard is None and setup.see(shown):
                        self.say("the picture has not changed for five minutes: restarting the machine")
                        self.qmp.run("system_reset")
                    # The clock on the taskbar turns every minute.
                    elif self.heard and work.see(shown):
                        self.verdict = "failed: Windows froze: the picture has not changed for five minutes"
                        self.where_it_stands()
                except RuntimeError as error:
                    self.say(str(error))
                if last % 5 == 0 and self.heard is None:
                    self.say("Windows setup is still at work")
            if self.verdict is None and minutes > limit:
                self.verdict = f"failed: {limit} minutes are up"
            if self.verdict is None and self.heard is None and minutes > patience:
                self.verdict = f"failed: the guest said nothing in {patience} minutes"
            # Its longest step takes three.
            if self.verdict is None and self.heard and time.monotonic() - self.heard > 60 * silence:
                self.verdict = f"failed: the guest has been silent for {silence} minutes"
        self.say(f"done: {self.verdict}")
        try:
            self.picture("end")
        except (RuntimeError, OSError):
            pass
        for process in (self.qemu, self.tpm):
            process.terminate()
            try:
                process.wait(20)
            except subprocess.TimeoutExpired:
                process.kill()
        return self.verdict


def read_drivers(text):
    """`base name` lines, bases in hexadecimal, as pairs in order."""
    pairs = (line.split(None, 1) for line in text.splitlines() if line.strip())
    return sorted((int(base, 16), name.strip()) for base, name in pairs)


def processors(registers, drivers):
    """One phrase for each processor in the answer to `info registers -a`."""
    phrases = []
    number = "?"
    for line in registers.splitlines():
        if head := re.match(r"CPU#(\d+)", line):
            number = head[1]
        elif state := re.match(r"[RE]IP=([0-9a-f]+) .*CPL=(\d).*HLT=(\d)", line):
            address = int(state[1], 16)
            below = [one for one in drivers if one[0] <= address]
            place = f"{below[-1][1]}+0x{address - below[-1][0]:x}" if below else f"0x{address:x}"
            phrases.append(f"processor {number} in {place}, ring {state[2]}{', halted' if state[3] == '1' else ''}")
    return phrases


class Frozen:
    """Whether the machine has stopped, told once. In setup a spinner turns all
    the time: a healthy one never showed the same picture two minutes in a row,
    and one that had stopped on "Sit back and relax" showed it for 32."""

    def __init__(self):
        self.last, self.times, self.told = None, 0, False

    def see(self, picture):
        self.times = self.times + 1 if picture == self.last else 0
        self.last = picture
        if self.times < 5 or self.told:
            return False
        self.told = True
        return True


def handler(machine):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def answer(self, status, body=b""):
            self.send_response(status)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def body(self):
            return self.rfile.read(int(self.headers.get("Content-Length") or 0))

        def do_GET(self):
            name = self.path.lstrip("/")
            file = machine.serve / name
            if not NAME.fullmatch(name) or not file.is_file():
                return self.answer(404)
            self.answer(200, file.read_bytes())

        def do_PUT(self):
            body = self.body()
            name = self.path.removeprefix("/out/")
            if not NAME.fullmatch(name):
                return self.answer(400)
            (machine.out / name).write_bytes(body)
            self.answer(200)

        def do_POST(self):
            text = self.body().decode("utf-8", errors="replace")
            machine.heard = time.monotonic()
            if self.path == "/log":
                machine.say(text)
            elif self.path == "/done":
                machine.verdict = text.strip() or "failed: no word"
            elif self.path.startswith("/shot/") and NAME.fullmatch(self.path[6:]):
                try:
                    machine.picture(self.path[6:])
                except RuntimeError as error:
                    machine.say(str(error))
            else:
                return self.answer(400)
            self.answer(200)

    return Handler


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--iso", required=True, help="Windows setup")
    parser.add_argument("--config", required=True, help="a CD with autounattend.xml and start.ps1")
    parser.add_argument("--serve", required=True, help="files the guest may read")
    parser.add_argument("--out", required=True, help="where its results go")
    parser.add_argument("--work", default="work", help="the machine's disk and state")
    parser.add_argument("--patience", type=float, default=40, help="minutes until the guest first speaks")
    parser.add_argument("--silence", type=float, default=12, help="minutes it may stay silent after that")
    parser.add_argument("--limit", type=float, default=110, help="minutes in all")
    options = parser.parse_args()
    machine = Machine(options)
    server = ThreadingHTTPServer(("127.0.0.1", 8080), handler(machine))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    verdict = machine.run(options.patience, options.silence, options.limit)
    server.shutdown()
    return 0 if verdict == "ok" else 1


if __name__ == "__main__":
    sys.exit(main())
