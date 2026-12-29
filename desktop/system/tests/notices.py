"""The helper's notices family against files written as the account service writes them (T1621,
T1781): `<uid>.json`, there before the helper starts.

    python3 tests/notices.py TARGET_DIR

TARGET_DIR holds kit-system-fake-helper (cargo's release folder), which takes the folder and the
user a file must be of from the check. Prints one PASS or FAIL line a case, and exits non-zero on
any FAIL.
"""
import json, os, select, subprocess, sys, tempfile

HELPER = os.path.join(sys.argv[1], "kit-system-fake-helper")
failed = 0
root = tempfile.mkdtemp(prefix="t1781-notices-")
path = os.path.join(root, f"{os.getuid()}.json")
NONE = {"source": "notices.session", "state": "noService"}


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} notices.{name}{': ' + detail if detail and not ok else ''}", flush=True)
    failed += not ok


def put(text):
    if os.path.lexists(path):
        os.remove(path)
    with open(path, "w") as f:
        f.write(text)


def line(proc, timeout=5.0):
    """The next line of the helper's, or None where none comes."""
    buf = b""
    while not buf.endswith(b"\n"):
        if not select.select([proc.stdout], [], [], timeout)[0]:
            return None
        chunk = os.read(proc.stdout.fileno(), 1)
        if not chunk:
            return None
        buf += chunk
    return json.loads(buf)


def run(owner=os.getuid()):
    """What a helper says of the file as it is, and how it ends as its input closes."""
    env = dict(os.environ, KIT_FAKE_UNITS=root, KIT_FAKE_NOTICES=root, KIT_FAKE_SPACE_OWNER=str(owner))
    proc = subprocess.Popen([HELPER, "notices"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env, bufsize=0)
    first, said = line(proc), line(proc)
    proc.stdin.close()
    try:
        code = proc.wait(5)
    except subprocess.TimeoutExpired:
        proc.kill()
        code = "still running"
    return first, said, code


first, said, code = run()
report(first == {"protocol": 1, "family": "notices"} and said == NONE and code == 0, "no-file", json.dumps([first, said, code]))

put('{"last_changes_lost": true, "later": [1]}')
_, said, code = run()
report(bool(said) and said.get("state") == "value" and said["value"]["lastChangesLost"] is True and code == 0, "lost", json.dumps([said, code]))
_, again, _ = run()
report(again == said, "the-same-file-the-same-stamp", json.dumps([said, again]))
os.utime(path, ns=(0, 1_000_000_007))
_, newer, _ = run()
report(bool(newer) and newer["value"]["stamp"] != said["value"]["stamp"], "another-time-another-stamp", json.dumps([said, newer]))

put('{"last_changes_lost": false}')
_, said, _ = run()
report(bool(said) and said.get("value", {}).get("lastChangesLost") is False, "not-lost", json.dumps(said))

for name, text in (("empty", ""), ("not-an-object", "[true]"), ("too-large", '{"last_changes_lost": true, "x": "' + "x" * 5000 + '"}')):
    put(text)
    _, said, _ = run()
    report(said == NONE, name, json.dumps(said))

put('{"last_changes_lost": true}')
_, said, _ = run(owner=os.getuid() + 1)
report(said == NONE, "not-the-services-file", json.dumps(said))

os.rename(path, path + ".real")
os.symlink(path + ".real", path)
_, said, _ = run()
report(said == NONE, "a-link", json.dumps(said))

sys.exit(1 if failed else 0)
