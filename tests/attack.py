"""Real programs attack real decoys, in a throwaway folder. Needs only Python and Windows."""

import ctypes
import json
import subprocess
import sys
import time

from support import PROGRAM, Refused, run, wait

READ = "import sys; data = open(sys.argv[1], 'rb').read(); print(len(data), flush=True)"
SPOIL = "import os, sys\nfor path in sys.argv[1:]:\n    data = os.urandom(5000)\n    open(path, 'r+b').write(data)\n    os.rename(path, path + '.locked')\nprint('done', flush=True)"


def a_reader_is_frozen_before_it_reads(judas):
    target = judas.plant()[1]
    thief = judas.visit(READ, target)
    incident = judas.incident(lambda incident: incident["status"] == "frozen")
    assert incident["program"]["pid"] == thief.pid, "the wrong program was frozen"
    assert incident["program"]["kind"] == "interpreter" and str(target) in incident["program"]["command"]
    time.sleep(0.6)
    assert thief.poll() is None, "it should be frozen"
    judas.post("decide", id=incident["id"], choice="kill")
    assert thief.wait(5) == 1 and thief.stdout.read() == "", "it read the file"
    assert judas.incident()["status"] == "killed"


def a_released_program_goes_on(judas):
    target = judas.plant()[0]
    thief = judas.visit(READ, target)
    incident = judas.incident(lambda incident: incident["status"] == "frozen")
    judas.post("decide", id=incident["id"], choice="release")
    assert thief.wait(5) == 0 and int(thief.stdout.read()) == target.stat().st_size
    judas.armed()


def a_ransomware_loses(judas):
    decoys = judas.plant()
    before = {path: path.read_bytes() for path in judas.folder.iterdir() if path not in decoys}
    for name in ("Vacances.txt", "Thèse.txt"):
        before[judas.folder / name] = name.encode() * 50
        (judas.folder / name).write_bytes(before[judas.folder / name])
    order = sorted(judas.folder.iterdir(), key=lambda path: path.name.lower())
    judas.visit(SPOIL, *order)
    incident = judas.incident(lambda incident: incident["status"] == "frozen")
    judas.post("decide", id=incident["id"], choice="kill")
    assert all(path.read_bytes() == data for path, data in before.items()), "a real file was lost"
    assert all(path.exists() for path in judas.armed())


def watching_only_lets_it_happen_and_tells(judas):
    judas.post("configure", protect=False)
    decoys = judas.plant()
    thief = judas.visit(SPOIL, *decoys)
    assert thief.wait(8) == 0
    incident = judas.incident(lambda incident: len(incident["renamed"]) == 3 and len(incident["scrambled"]) == 3)
    assert incident["score"] == 100 and incident["level"] == "attack" and incident["fast"]
    assert "T1486" in [item["id"] for item in incident["techniques"]]
    assert {decoy["state"] for decoy in judas.state()["decoys"]} == {"damaged"}
    judas.post("repair")
    fresh = judas.armed()
    assert len(fresh) == 3 and not list(judas.folder.glob("*.locked")), "the damaged decoys should be replaced"


def deleting_is_seen(judas):
    judas.post("configure", protect=False)
    target = judas.plant()[2]
    judas.visit("import os, sys; os.remove(sys.argv[1])", target).wait(8)
    incident = judas.incident(lambda incident: incident["deleted"])
    assert any(step["kind"] == "delete" for step in incident["steps"])
    judas.post("repair")
    judas.armed()


def changing_the_date_back_does_not_help(judas):
    judas.post("configure", protect=False)
    target = judas.plant()[0]
    judas.visit("import os, sys; about = os.stat(sys.argv[1]); data = bytearray(open(sys.argv[1], 'rb').read()); data[-30] ^= 1; open(sys.argv[1], 'r+b').write(data); os.utime(sys.argv[1], ns=(about.st_atime_ns, about.st_mtime_ns))", target).wait(8)
    judas.incident(lambda incident: incident["changed"] and not incident["scrambled"], "the discreet change was missed")


def two_thieves_are_told_apart(judas):
    decoys = judas.plant()
    thieves = [judas.visit(READ, decoys[0]), judas.visit(READ, decoys[2])]
    wait(lambda: len([incident for incident in judas.state()["incidents"] if incident["status"] == "frozen"]) == 2, "both should be frozen")
    found = {incident["program"]["pid"]: incident["steps"][0]["decoy"] for incident in judas.state()["incidents"]}
    assert found == {thieves[0].pid: decoys[0].name, thieves[1].pid: decoys[2].name}


def many_threads_are_one_thief(judas):
    decoys = judas.plant(6)
    thief = judas.visit("import sys, threading\nfor path in sys.argv[1:]: threading.Thread(target=lambda path=path: print(len(open(path, 'rb').read()), flush=True)).start()", *decoys)
    judas.incident(lambda incident: incident["status"] == "frozen")
    time.sleep(0.5)
    incidents = judas.state()["incidents"]
    assert len(incidents) == 1 and incidents[0]["program"]["pid"] == thief.pid
    judas.post("decide", id=incidents[0]["id"], choice="release")
    assert thief.wait(5) == 0 and len(thief.stdout.read().split()) == 6, "one release should be enough"


def its_children_are_frozen_too(judas):
    target = judas.plant()[0]
    code = "import subprocess, sys, time\nchild = subprocess.Popen([sys.executable, '-c', 'import time\\nwhile True: time.sleep(.05)'])\nprint(child.pid, flush=True)\ntime.sleep(.4)\nopen(sys.argv[1], 'rb').read()"
    judas.visit(code, target)
    incident = judas.incident(lambda incident: incident["status"] == "frozen")
    assert len(incident["frozen"]) >= 2
    judas.post("decide", id=incident["id"], choice="kill")


def looking_at_the_folder_is_allowed(judas):
    decoys = judas.plant()
    visitor = judas.visit("import os, sys; folder = os.path.dirname(sys.argv[1]); print([entry.stat().st_size for entry in os.scandir(folder)], os.path.getmtime(sys.argv[1]))", decoys[0])
    assert visitor.wait(8) == 0
    assert judas.state()["incidents"] == []


def a_frozen_program_survives_a_restart(judas):
    target = judas.plant()[0]
    thief = judas.visit(READ, target)
    judas.incident(lambda incident: incident["status"] == "frozen")
    judas.stop()
    judas.start()
    incident = judas.incident(lambda incident: incident["status"] == "frozen", "the frozen program was forgotten")
    judas.post("decide", id=incident["id"], choice="release")
    assert thief.wait(5) == 0


def a_change_while_away_is_noticed(judas):
    target = judas.plant()[0]
    judas.stop()
    target.write_bytes(b"autre chose")
    judas.start()
    wait(lambda: any(decoy["state"] == "lost" for decoy in judas.state()["decoys"]), "the change was missed")
    judas.post("repair")
    assert target.read_bytes() == b"autre chose", "a file that is not ours was removed"
    assert len(judas.armed()) == 3


def the_drill_loses_nothing(judas):
    judas.post("drill")
    incident = judas.incident(lambda incident: incident["drill"] and incident["status"] == "frozen")
    state = judas.state()["drill"]
    assert state["total"] == 40 and state["lost"] == 0, state
    judas.post("decide", id=incident["id"], choice="kill")
    assert not (judas.data / "Exercice").exists() and judas.state()["decoys"] == []


def the_intruder_ends_with_the_program(judas):
    judas.post("drill")
    incident = judas.incident(lambda incident: incident["drill"] and incident["status"] == "frozen")
    kernel = ctypes.WinDLL("kernel32")
    kernel.OpenProcess.restype = ctypes.c_void_p
    # 0x100000: only the right to wait for its end.
    intruder = ctypes.c_void_p(kernel.OpenProcess(0x100000, False, incident["program"]["pid"]))
    assert intruder and kernel.WaitForSingleObject(intruder, 0) != 0, "it should still be there, frozen"
    judas.stop()
    ended = kernel.WaitForSingleObject(intruder, 5000) == 0
    kernel.CloseHandle(intruder)
    assert ended, "the frozen intruder has outlived the program"


def without_protection_the_drill_loses_everything(judas):
    judas.post("configure", protect=False)
    judas.post("drill")
    wait(lambda: judas.state()["drill"]["phase"] == "done", "the drill never ended")
    assert judas.state()["drill"]["lost"] == 40
    judas.post("drill/end")
    assert not (judas.data / "Exercice").exists()


def pausing_lets_everybody_in(judas):
    target = judas.plant()[0]
    judas.post("configure", paused=True)
    assert judas.visit(READ, target).wait(5) == 0 and judas.state()["incidents"] == []
    judas.post("configure", paused=False)
    judas.armed()


def taking_the_decoys_away_leaves_the_rest(judas):
    (judas.folder / "à moi.txt").write_text("intact", "utf-8")
    judas.plant(5, hidden=True)
    judas.post("uproot", folder=str(judas.folder))
    assert [path.name for path in judas.folder.iterdir()] == ["à moi.txt"] and judas.state()["decoys"] == []


def the_diary_holds(judas):
    target = judas.plant()[0]
    judas.visit(READ, target)
    incident = judas.incident(lambda incident: incident["status"] == "frozen")
    judas.post("decide", id=incident["id"], choice="kill")
    diary = json.loads(judas.request("GET", "/api/diary")[1])
    assert diary["broken"] is None and {"start", "plant", "incident", "choice"} <= {line["kind"] for line in diary["lines"]}
    status, report = judas.request("GET", f"/api/report/{incident['id']}")
    assert status == 200 and "Minute par minute" in report and incident["program"]["name"] in report


def strangers_cannot_give_orders(judas):
    for headers, expected in (({"X-Judas": "0" * 48}, 401), ({"Host": "evil.example"}, 403), ({"Origin": "https://evil.example"}, 403)):
        assert judas.request("POST", "/api/configure", {"paused": True}, headers)[0] == expected, headers
    assert not judas.state()["paused"]
    assert judas.request("GET", "/../Cargo.toml")[0] == 404
    for folder in (r"C:\Windows", "C:\\", str(judas.data), r"C:\n'existe pas"):
        try:
            judas.post("plant", folder=folder, count=3)
        except Refused:
            continue
        raise AssertionError(f"{folder} should be refused")


TESTS = [value for name, value in list(globals().items()) if callable(value) and getattr(value, "__module__", "") == "__main__"]

if __name__ == "__main__":
    assert subprocess.run([PROGRAM, "--version"], capture_output=True, text=True).stdout.strip(), "build first: cargo build --release"
    sys.exit(run([test for test in TESTS if len(sys.argv) < 2 or sys.argv[1] in test.__name__]))
