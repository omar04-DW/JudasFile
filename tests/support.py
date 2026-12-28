"""Starts the real program in a throwaway folder, and talks to it like its own window does."""

import http.client
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROGRAM = ROOT / "target" / "release" / "judasfile.exe"


class Refused(Exception):
    pass


class Judas:
    def __init__(self):
        self.home = Path(tempfile.mkdtemp(prefix="judas-")).resolve()
        self.folder = self.home / "Mes papiers"
        self.folder.mkdir()
        self.data = self.home / "data"
        for name in ("Documents", "Bureau"):
            (self.home / name).mkdir()
        self.visitors = []
        self.start()

    def start(self):
        self.process = subprocess.Popen([PROGRAM, "--sans-icone"], env={**os.environ, "JUDASFILE_HOME": str(self.data), "JUDASFILE_DOSSIERS": str(self.home)})
        session = self.data / "session.json"
        def ready():
            try:
                info = json.loads(session.read_text("utf-8"))
            except (OSError, ValueError):
                return None
            return info if info["pid"] == self.process.pid else None
        info = wait(ready, "the program did not start")
        self.address = info["address"]
        self.port, self.key = int(self.address.split(":")[2].split("/")[0]), self.address.split("cle=")[1]

    def stop(self):
        self.process.kill()
        self.process.wait()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        for visitor in self.visitors:
            visitor.kill()
            visitor.wait()
        self.stop()
        shutil.rmtree(self.home, ignore_errors=True)

    def request(self, method, path, body=None, headers=None):
        link = http.client.HTTPConnection("127.0.0.1", self.port, timeout=20)
        link.request(method, path, json.dumps(body or {}) if method == "POST" else None, {"X-Judas": self.key, **(headers or {})})
        answer = link.getresponse()
        return answer.status, answer.read().decode("utf-8")

    def post(self, path, **body):
        status, text = self.request("POST", f"/api/{path}", body)
        if status != 200:
            raise Refused(json.loads(text)["error"])
        return json.loads(text)

    def state(self):
        return json.loads(self.request("GET", "/api/state")[1])

    def plant(self, count=3, hidden=False):
        self.post("plant", folder=str(self.folder), count=count, hidden=hidden)
        return self.armed()

    def armed(self):
        def all_armed():
            decoys = self.state()["decoys"]
            return decoys if decoys and all(decoy["state"] == "armed" for decoy in decoys) else None
        return sorted((Path(decoy["folder"]) / decoy["name"] for decoy in wait(all_armed, "the decoys are not armed")))

    def visit(self, code, *arguments, program=sys.executable):
        """Runs a few lines of Python as another program, the way a thief would."""
        visitor = subprocess.Popen([program, "-c", code, *map(str, arguments)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        self.visitors.append(visitor)
        return visitor

    def incident(self, condition=lambda incident: True, text="no such incident"):
        return wait(lambda: next((incident for incident in self.state()["incidents"] if condition(incident)), None), text)


def wait(check, problem, seconds=12):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        found = check()
        if found:
            return found
        time.sleep(0.04)
    raise AssertionError(problem)


def run(tests) -> int:
    """One at a time: two guards on the same computer would see each other's visitors."""
    failed = 0
    for test in tests:
        problem = None
        try:
            with Judas() as judas:
                test(judas)
        except Exception as error:
            problem, failed = f"{type(error).__name__}: {error}"[:900], failed + 1
        print(("FAIL  " if problem else "ok    ") + test.__name__.replace("_", " ") + (f"\n      {problem}" if problem else ""), flush=True)
    print(f"{len(tests) - failed} passed, {failed} failed")
    return 1 if failed else 0
