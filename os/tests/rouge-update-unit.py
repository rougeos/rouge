#!/usr/bin/env python3
"""The tests of rouge-update (os/files/update/rouge-update), from a checkout:

    python3 -I os/tests/rouge-update-unit.py

They run as anybody, with no disk and no network. The program is loaded as it
is. Nothing of this file is in an image.

The checks of keep-screen take more than half of the time, so they run beside
all the others, in a process of their own (the argument keep-screen: those
checks only), and are printed after them.
"""
import io
import errno
import os
import sys

PROGRAM = os.path.join(os.path.dirname(os.path.realpath(__file__)), "../files/update/rouge-update")
TESTS = os.path.realpath(__file__)
RUN_AS = __name__

# The tests replace the program's functions and constants by name, through
# globals(), and find the scripts beside the program through __file__. So the
# program is run into this file's own names, under a name that does not start
# its main().
__file__, __name__ = os.path.realpath(PROGRAM), "rouge_update"
with open(__file__, "rb") as _f:
    exec(compile(_f.read(), __file__, "exec"), globals())


class Started(subprocess.Popen):
    """A test writes a small program and starts it at once. A process that another thread started in that
    moment holds the file open until it runs its own program, and the kernel says "Text file busy"."""

    def __init__(self, *args, **kw):
        for left in range(100, -1, -1):
            try:
                return super().__init__(*args, **kw)
            except OSError as e:
                if e.errno != errno.ETXTBSY or not left:
                    raise
                time.sleep(0.02)


subprocess.Popen = Started


def self_test(only_keep_screen=False):
    import tempfile
    import threading
    failed = 0

    def check(name, f):
        nonlocal failed
        try:
            ok = bool(f())
        except Exception as e:  # noqa: BLE001
            ok = False
            name += f" ({type(e).__name__}: {e})"
        print(f"{'ok' if ok else 'FAILED'}: {name}")
        failed += 0 if ok else 1

    def raises(f, kinds=(ValueError, Stop)):
        try:
            f()
        except kinds:
            return True
        return False

    def stops(f, code):
        try:
            f()
        except Stop as e:
            return e.code == code
        return False

    if only_keep_screen:
        self_test_keep_screen(check)
        return 1 if failed else 0
    # Its output goes to a file: a full pipe would make it wait for us.
    beside_said = tempfile.TemporaryFile("w+")
    beside = subprocess.Popen([sys.executable, "-I", "-B", TESTS, "keep-screen"], stdout=beside_said)

    lay = lambda *s: {"layers": [{"size": x} for x in s]}  # noqa: E731
    # What bootc adds up: every layer's size (the 2.1 GB of 2026-12-21).
    check("the sum of every layer", lambda: layers_total(lay(2137320344 - 5, 5)) == 2137320344)
    check("no layers is an error", lambda: raises(lambda: layers_total(lay())))
    check("a layer without a size is an error", lambda: raises(lambda: layers_total({"layers": [{"size": 1}, {}]})))
    check("a size that is not a whole number is an error", lambda: raises(lambda: layers_total(lay("1"))))
    check("a negative size is an error", lambda: raises(lambda: layers_total(lay(-1))))
    check("true is not a size", lambda: raises(lambda: layers_total(lay(True))))
    check("a registry name", lambda: skopeo_ref("registry", "ghcr.io/rougeos/rouge-dev:latest") == "docker://ghcr.io/rougeos/rouge-dev:latest")
    check("local storage", lambda: skopeo_ref("containers-storage", "localhost/x:y") == "containers-storage:localhost/x:y")
    check("an unknown transport stops", lambda: raises(lambda: skopeo_ref("ftp", "x")))
    check("the margin is above bootc's number", lambda: MARGIN >= 256 << 20)
    numbers = {"folders_can_give": 100000000, "folders_used": 9000000000, "headroom": 804257792, "needed": 2393320344,
               "open_count": 1, "partition_free": 2016522240}
    msg = lambda: no_room_message(numbers)  # noqa: E731
    check("F7: the refusal, from its numbers as fields, says what it needs", lambda: "It needs 2.4 GB free" in msg())
    check("the refusal says what can be made free", lambda: "only 2.1 GB can be made free" in msg())
    check("the refusal says what to do", lambda: "Delete files you no longer need" in msg())
    check("the refusal names no updater command", lambda: "bootc" not in msg())
    check("one person", lambda: "the person signed in (9.0 GB)" in msg())
    check("a refusal without numbers is still said", lambda: "not enough free space" in no_room_message(None))
    check("the steps, in order", lambda: [s.__name__ for s in STEPS] == ["step_queued", "step_trial", "step_good", "step_target",
                                                                          "step_new", "step_between", "step_signer",
                                                                          "step_room",
                                                                          "step_stage"])

    # U1 (review round 2): before any thread of this test is started (fork).
    with tempfile.TemporaryDirectory() as d:
        pidf = os.path.join(d, "pid")
        sleeper = ["/bin/sh", "-c", f"echo $$ > {pidf}; exec sleep 60"]

        def alive(pid):
            try:
                os.kill(pid, 0)
            except ProcessLookupError:
                return False
            # A zombie is not alive.
            try:
                with open(f"/proc/{pid}/stat") as f:
                    return f.read().split(") ")[-1][:1] != "Z"
            except OSError:
                return False

        def child_pid():
            for _ in range(100):
                try:
                    with open(pidf) as f:
                        return int(f.read())
                except (OSError, ValueError):
                    time.sleep(0.05)
            raise ValueError("no child")

        def gone(pid, within=3):
            end = time.monotonic() + within
            while time.monotonic() < end:
                if not alive(pid):
                    return True
                time.sleep(0.05)
            return False

        def limit_kept():
            t0 = time.monotonic()
            try:
                os.remove(pidf)
            except OSError:
                pass
            ok = stops(lambda: staged(sleeper, limit=1), 1)
            return ok and time.monotonic() - t0 < 10 and gone(child_pid())
        check("U1: the staging command has an end, then is ended", limit_kept)

        def outlives(sig):
            try:
                os.remove(pidf)
            except OSError:
                pass
            pid = os.fork()
            if pid == 0:
                try:
                    staged(sleeper, limit=30)
                finally:
                    os._exit(0)
            c = child_pid()
            os.kill(pid, sig)
            os.waitpid(pid, 0)
            ok = gone(c)
            if not ok:
                os.kill(c, signal.SIGKILL)
            return ok
        check("U1: bootc does not outlive rouge-update killed", lambda: outlives(signal.SIGKILL))
        check("U1: SIGTERM to rouge-update ends bootc first", lambda: outlives(signal.SIGTERM))
        check("U1: SIGINT to rouge-update ends bootc first", lambda: outlives(signal.SIGINT))

        # A program that survives SIGKILL (a write the kernel cannot
        # interrupt) cannot be made in a test: this stands in for it, a
        # process object that is never ended, with the waits cut to a
        # moment. The wait after SIGKILL has an end and says so (exit 1).
        class Unkillable:
            def __init__(self):
                self.sent = []

            def poll(self):
                return None

            def terminate(self):
                self.sent.append("TERM")

            def kill(self):
                self.sent.append("KILL")

            def wait(self, timeout=None):
                raise subprocess.TimeoutExpired("bootc", timeout)

        def not_ended():
            p = Unkillable()
            t0 = time.monotonic()
            try:
                end_child(p, grace=0.1, after_kill=0.2)
            except Stop as e:
                return (e.code == 1 and "could not be ended" in str(e) and p.sent == ["TERM", "KILL"]
                        and time.monotonic() - t0 < 5)
            return False
        check("U1: a program that survives SIGKILL is waited for 10 s at most, then said", not_ended)

    # F1: nothing new, nothing asked.
    idx = json.dumps({"mediaType": INDEX_TYPES[0], "manifests": [
        {"digest": "sha256:" + "1" * 64, "platform": {"os": "linux", "architecture": "amd64"}}]}).encode()
    man = json.dumps(lay(10, 20)).encode()
    mdig = sha256(man)
    idx2 = json.dumps({"mediaType": INDEX_TYPES[0], "manifests": [
        {"digest": "sha256:" + "1" * 64, "platform": {"os": "linux", "architecture": "amd64"}},
        {"digest": mdig, "platform": {"os": "linux", "architecture": "arm64"}}]}).encode()
    reads = {"docker://r.example/os:latest": idx2, f"docker://r.example/os@{mdig}": man, "docker://r.example/os:one": man}
    check("F1: an index gives this machine's manifest",
          lambda: resolve("registry", "r.example/os:latest", "arm64", reads.__getitem__)[1] == mdig)
    check("F1: a single manifest is its own digest",
          lambda: resolve("registry", "r.example/os:one", "arm64", reads.__getitem__)[1] == mdig)
    check("F1: an index without this machine's architecture is an error",
          lambda: raises(lambda: resolve("registry", "r.example/os:x", "arm64", {"docker://r.example/os:x": idx}.__getitem__)))
    check("F1: a manifest that is not the one its index names is an error",
          lambda: raises(lambda: resolve("registry", "r.example/os:latest", "arm64",
                                         {**reads, f"docker://r.example/os@{mdig}": man + b" "}.__getitem__)))
    check("F1: a tag after a registry's port", lambda: by_digest("10.0.2.2:5000/rouge-test:ours", "sha256:ab") == "10.0.2.2:5000/rouge-test@sha256:ab")
    check("F1: a name without a tag", lambda: by_digest("10.0.2.2:5000/rouge-test", "sha256:ab") == "10.0.2.2:5000/rouge-test@sha256:ab")
    names = {mdig, sha256(idx2)}
    check("F1: the version it runs: nothing to do", lambda: "already runs" in (nothing_new(names, mdig, None, True) or ""))
    check("F1: the version it has staged: nothing to do", lambda: "already staged" in (nothing_new(names, "sha256:0", mdig, True) or ""))
    check("F1: a new version goes on", lambda: nothing_new(names, "sha256:0", None, True) is None)
    check("F1: another name for the same version goes to bootc", lambda: nothing_new(names, mdig, None, False) is None)
    check("F1: nothing new is said before the room step", lambda: STEPS.index(step_new) < STEPS.index(step_room))
    check("F1: digests from bootc's status", lambda: digests({"status": {"booted": {"image": {"imageDigest": "sha256:" + "b" * 64}},
                                                                         "staged": None}}) == ("sha256:" + "b" * 64, None))

    # F12: bounds.
    check("F12: more than 4096 layers is an error", lambda: raises(lambda: layers_total(lay(*([1] * 4097)))))
    check("F12: a sum past what the service counts is an error", lambda: raises(lambda: layers_total(lay(U64_MAX - MARGIN, 1))))
    check("F12: a description that is not an object is an error, not a traceback",
          lambda: raises(lambda: resolve("registry", "r/x:y", "arm64", lambda ref: b"[1]")))
    check("F12: a state that is not an object", lambda: raises(lambda: json_object(b"[]", "x")))
    check("F12: a program that does not end is stopped",
          lambda: stops(lambda: bounded(["/bin/sh", "-c", "sleep 5"], timeout=1), 1))
    check("F12: a program that talks too much is stopped",
          lambda: stops(lambda: bounded(["/bin/sh", "-c", "head -c 100000 /dev/zero"], limit=1000), 1))
    check("F12: a program's answer", lambda: bounded(["/bin/sh", "-c", "printf ok"])[:2] == (0, b"ok"))

    # F13: arguments and environment.
    check("F13: --to with nothing is a usage error", lambda: parse_args(["--to", ""]) is None)
    check("F13: --to IMAGE", lambda: parse_args(["--to", "r/x:y"]) == ("update", "r/x:y"))
    check("F13: no arguments", lambda: parse_args([]) == ("update", None))
    check("F13: anything else is a usage error", lambda: parse_args(["--to"]) is None and parse_args(["x"]) is None)
    check("F13: bootc gets -- before IMAGE", lambda: stage_command("registry", "-x", "-x", "sha256:ab")[-2:] == ["--", "-x@sha256:ab"])
    check("F13: an upgrade from a local transport", lambda: stage_command("oci", "/x", "/x", "sha256:ab") == [BOOTC, "upgrade"])
    check("F13: programs by full path", lambda: BOOTC.startswith("/") and SKOPEO.startswith("/"))
    with tempfile.TemporaryDirectory() as d:
        lockf = os.path.join(d, "lock")
        with open(lockf, "w") as f:
            f.write("kept")
        check("F13: the lock is opened without truncating it", lambda: (os.close(open_lock(lockf)), open(lockf).read())[1] == "kept")
        global AUTH
        saved = AUTH
        AUTH = (os.path.join(d, "missing"), d)
        check("F13: a credentials path that is not a regular file stops", lambda: stops(auth_file, 1))
        AUTH = saved

        # F7, F14: a fake account service.
        path = os.path.join(d, "socket")
        answers = []

        def serve(srv):
            while True:
                try:
                    conn, _ = srv.accept()
                except OSError:
                    return
                conn.makefile("rb").readline()
                a = answers.pop(0) if answers else {"ok": True, "partition_free": 1}
                conn.sendall((json.dumps(a) + "\n").encode())
                if not isinstance(a, dict) or not a.get("ok"):
                    conn.close()
                else:
                    held.append(conn)

        held = []
        srv = socket.socket(socket.AF_UNIX)
        srv.bind(path)
        srv.listen(4)
        threading.Thread(target=serve, args=(srv,), daemon=True).start()
        c = {"need": 5, "socket": path, "busy_pause": 0.05, "busy_retry": 5}

        def room_after(seq):
            answers[:] = seq
            c["room"] = None
            step_room(c)
            return c["room"] is not None
        check("F7: Busy is asked again", lambda: room_after([{"ok": False, "error": "Busy: x"}] * 2 + [{"ok": True}]))
        check("F7: Busy for too long fails, not as a shortage",
              lambda: stops(lambda: room_after([{"ok": False, "error": "Busy: x"}] * 400), 1))
        check("F7: NoRoom with its numbers as fields",
              lambda: stops(lambda: room_after([{"ok": False, "error": "NoRoom: x", "numbers": numbers}]), 3))
        check("F7: a storage error is not a shortage", lambda: stops(lambda: room_after([{"ok": False, "error": "Failed: x"}]), 1))
        check("F12: an answer that is not an object", lambda: stops(lambda: room_after(["x"]), 1))
        srv.close()
        c2 = {"need": 5, "socket": os.path.join(d, "none"), "connect_retry": 1}
        t0 = time.monotonic()
        check("F14: no account service stops the update", lambda: stops(lambda: step_room(c2), 1))
        check("F14: ... after trying for a while", lambda: time.monotonic() - t0 >= 1)
    # Review round 2 (T262): one check per ruling, written before its fix.

    def target_stops(raw, never=None):
        refs = []

        def read(ref):
            refs.append(ref)
            return raw
        c2 = {"target": ("registry", "r/x:y"), "arch": "arm64", "read": read}
        return stops(lambda: step_target(c2), 1) and not any(never in r for r in refs if never)
    check("U2: manifests that are not a list stop plainly", lambda: target_stops(b'{"manifests": 1}'))
    check("U2: manifests entries that are not objects stop plainly", lambda: target_stops(b'{"manifests": [1, "x"]}'))
    check("U2: a description nested too deep stops plainly", lambda: target_stops(b"[" * 100000 + b"]" * 100000))
    check("U2: a digest that is not sha256 and 64 hex digits is not used",
          lambda: target_stops(json.dumps({"manifests": [{"digest": "sha256:" + "z" * 64,
                                                          "platform": {"os": "linux", "architecture": "arm64"}}]}).encode(), "z" * 64))
    check("U2: a digest of 200 KiB is not used",
          lambda: target_stops(json.dumps({"manifests": [{"digest": "sha256:" + "a" * 204800,
                                                          "platform": {"os": "linux", "architecture": "arm64"}}]}).encode(), "a" * 204800))
    check("U2: layers past 1 TiB stop", lambda: target_stops(json.dumps(lay(1 << 40, 1)).encode()))
    check("U2: a layer that is a list stops plainly", lambda: target_stops(b'{"layers": [[1]]}'))
    check("U4: running the target with a different version staged says so",
          lambda: "a different version is staged" in (nothing_new(names, mdig, "sha256:" + "9" * 64, True) or ""))
    check("U4: ... and still stops with nothing to do", lambda: nothing_new(names, mdig, "sha256:" + "9" * 64, True) is not None)
    check("U5: --to with a control character is a usage error", lambda: parse_args(["--to", "r/x\x1b[31m:y"]) is None)
    check("U5: ... a tab inside", lambda: parse_args(["--to", "r/x\t:y"]) is None)
    check("U5: ... a C1 control", lambda: parse_args(["--to", "r/x\x9b:y"]) is None)
    check("H5: the room asked is 8/3 of the layers plus the margin", lambda: wants(3 << 30) == (8 << 30) + MARGIN)
    check("T1571: the image unpacked (3,564 MB) is asked for, by its zstd layers and by its gzip ones",
          lambda: min(wants(1343 * 10 ** 6), wants(1617 * 10 ** 6)) - MARGIN >= 3564 * 10 ** 6)

    with tempfile.TemporaryDirectory() as d:
        path = os.path.join(d, "socket")
        plan, seen, held2 = [], [], []

        def serve2(srv):
            while True:
                try:
                    conn, _ = srv.accept()
                except OSError:
                    return
                seen.append(json.loads(conn.makefile("rb").readline()))
                delay, a = plan.pop(0) if plan else (0, {"ok": True, "held": 1})
                time.sleep(delay)
                conn.sendall((json.dumps(a) + "\n").encode())
                if a.get("ok"):
                    held2.append(conn)
                else:
                    conn.close()
        srv = socket.socket(socket.AF_UNIX)
        srv.bind(path)
        srv.listen(4)
        threading.Thread(target=serve2, args=(srv,), daemon=True).start()
        c3 = {"need": 5, "want": 9, "socket": path, "busy_pause": 0.05, "busy_retry": 1}

        def room3(seq):
            plan[:] = seq
            seen.clear()
            c3["room"] = None
            step_room(c3)
            return c3["room"] is not None
        check("U3: the time to ask again counts from the first Busy answer",
              lambda: room3([(1.5, {"ok": False, "error": "Busy: x"}), (0, {"ok": True, "held": 9})]))
        check("H5: the request carries bytes and want",
              lambda: room3([]) and seen[-1].get("bytes") == 5 and seen[-1].get("want") == 9)
        srv.close()
    # Their failures are counted by check() itself (an augmented assignment
    # here would read `failed` before they run, and lose them).
    self_test_t265(check, stops)
    self_test_review(check, stops)
    self_test_t325(check, stops)
    self_test_order(check, stops)
    self_test_between(check)
    self_test_points(check)
    self_test_strangers(check)
    self_test_empty_entries(check)
    self_test_trial(check, stops)
    self_test_refusal(check)
    self_test_signer(check, stops)
    ended = beside.wait()
    with beside_said:
        beside_said.seek(0)
        said = beside_said.read()
    print(said, end="")
    theirs = sum(line.startswith("FAILED: ") for line in said.splitlines())
    failed += theirs
    if ended and not theirs:
        check("the checks of keep-screen ran to their end", lambda: False)
    print(f"self-test: {failed} failed")
    return 1 if failed else 0


def self_test_signer(check, stops):
    """The withdrawn signing key (D440): the module's own self-test, and what
    this command does with it."""
    import tempfile
    import unittest.mock
    with contextlib.redirect_stdout(io.StringIO()) as said:
        failed = rouge_signer.self_test()
    check("signer: the module's self-test", lambda: not failed or print(said.getvalue(), file=sys.__stdout__))
    old = rouge_signer.made_certificate(b"key1")[3]
    # A Mac calls its processor by a name that no image has.
    names = contextlib.nullcontext() if platform.machine() in ("x86_64", "aarch64") else \
        unittest.mock.patch("platform.machine", return_value="aarch64")
    with names, tempfile.TemporaryDirectory() as d:
        vars_, boot, entries, mark = (os.path.join(d, n) for n in ("vars", "boot", "entries.staged", "mark"))
        uki = os.path.join(boot, "EFI", "Linux", "bootc", f"bootc_composefs-{'a' * 128}.efi")
        os.makedirs(vars_)
        os.makedirs(os.path.dirname(uki))

        def put(path, data):
            with open(path, "wb") as f:
                f.write(data)
        put(os.path.join(vars_, rouge_signer.SECURE_BOOT), bytes([6, 0, 0, 0, 1]))
        put(os.path.join(vars_, rouge_signer.DBX), bytes(4) + rouge_signer.made_list(old))

        def step(signer):
            step_signer({"new": {"signer": signer}, "efivars": vars_, "tree": d})
        check("signer: a version of a refused key is not staged", lambda: stops(lambda: step(old.hex()), 1))
        check("signer: another is", lambda: step("0" * 64) is None and step(None) is None)
        status = {"status": {"staged": {"image": {"imageDigest": "sha256:" + "1" * 64},
                                        "composefs": {"verity": "a" * 128}}}}

        def staged_as(key):
            put(uki, rouge_signer.made_program(b"u", key=key))
            os.makedirs(entries, exist_ok=True)
            put(mark, b"{}")
            check_staged(boot, vars_, lambda: status, mark, entries, d)
        check("signer: a staged start file of the newer key stays",
              lambda: staged_as(b"key2") is None and os.path.exists(mark) and os.path.isdir(entries))

        def moved():
            os.unlink(uki)
            put(mark, b"{}")
            with contextlib.redirect_stdout(io.StringIO()) as said:
                check_staged(boot, vars_, lambda: status, mark, entries, d)
            return "not where it is expected" in said.getvalue() and os.path.exists(mark)
        check("signer: a staged start file that is not where expected is said", moved)

        def refused():
            was = say
            try:
                globals().update(say=lambda level, message: None)
                return stops(lambda: staged_as(b"key1"), 1) and not os.path.exists(mark) and not os.path.exists(entries)
            finally:
                globals().update(say=was)
        check("signer: a staged one of the refused key is unstaged", refused)
    with tempfile.TemporaryDirectory() as d:
        here, uuid = os.stat(d).st_dev, "0123abcd-0000-4000-8000-000000000000"

        def says(name, value):
            with open(os.path.join(d, f"{name}-{LOADER_GUID}"), "wb") as f:
                f.write(bytes(4) + (value + "\0").encode("utf-16-le"))

        def came(device=here):
            return started_from(d, d, lambda asked: device if asked == uuid else 0)
        check("signer: started from: a loader that says nothing", lambda: came() == (None, False))
        says("LoaderDevicePartUUID", uuid.upper())
        says("LoaderImageIdentifier", "\\EFI\\systemd\\x.efi")
        check("signer: started from: a file of this partition",
              lambda: came() == (os.path.join(d, "EFI", "systemd", "x.efi"), False))
        check("signer: started from: another partition", lambda: came(here + 1) == (None, True))

        def missing(asked):
            raise FileNotFoundError(asked)
        check("signer: started from: one that is not found", lambda: started_from(d, d, missing) == (None, True))
        says("LoaderImageIdentifier", "\\EFI\\..\\x.efi")
        check("signer: started from: a name with ..", lambda: came() == (None, False))
    check("signer: the command of its unit", lambda: parse_args(["keys"]) == ("keys", None))


def self_test_trial(check, stops):
    """A version on trial (spec 08): the pure decisions, and the fallback
    against entries in a folder."""
    import tempfile
    new, old = "a" * 128, "b" * 128
    A, B = "sha256:" + "a" * 64, "sha256:" + "b" * 64
    when = "2026-12-24T00:00:00Z"

    def write(folder, name, files, key):
        with open(os.path.join(folder, name), "w") as f:
            f.write(f"title x\nsort-key {key}\nuki /EFI/Linux/bootc/bootc_composefs-{files}.efi\n")

    with tempfile.TemporaryDirectory() as d:
        write(d, "bootc_x-1.conf", new, "bootc-x-0")
        write(d, "bootc_x-0.conf", old, "bootc-x-1")
        os.mkdir(os.path.join(d, "bootc_dir.conf"))
        os.mkfifo(os.path.join(d, "bootc_pipe.conf"))
        os.symlink("nowhere", os.path.join(d, "bootc_link.conf"))
        with open(os.path.join(d, "other.conf"), "w") as f:
            f.write("title another system\n")
        check("trial: only regular files that start a version of bootc's are read",
              lambda: sorted(e["files"] for e in boot_entries(d)) == [new, old])
        count_entry(d, new)
        check("trial: the new entry is counted, the other is not",
              lambda: "bootc_x-1+3.conf" in os.listdir(d) and "bootc_x-0.conf" in os.listdir(d))
        count_entry(d, new)
        check("trial: counting again changes nothing", lambda: "bootc_x-1+3.conf" in os.listdir(d))
        check("trial: no entry for those files is an error", lambda: _err(lambda: count_entry(d, "c" * 128)) != "")
        check("trial: tries left: nothing is given up", lambda: not given_up(boot_entries(d), old, new))
        os.rename(os.path.join(d, "bootc_x-1+3.conf"), os.path.join(d, "bootc_x-1+0-3.conf"))
        check("trial: the version kept has no tries left and another runs: given up",
              lambda: given_up(boot_entries(d), old, new))
        check("trial: not when it runs (chosen by a person), or what runs or is kept is not known",
              lambda: not given_up(boot_entries(d), new, old) and not given_up(boot_entries(d), new, new)
              and not given_up(boot_entries(d), None, new) and not given_up(boot_entries(d), old, None))

    with tempfile.TemporaryDirectory() as d:
        var = os.path.join(d, f"LoaderFeatures-{LOADER_GUID}")
        check("trial: no loader variables, no counting", lambda: not loader_counts(d))
        for features, says in ((1 << 4, True), (0x0f, False)):
            with open(var, "wb") as f:
                f.write(b"\x07\0\0\0" + features.to_bytes(8, "little"))
            check(f"trial: the loader's features {features:#x}", lambda: loader_counts(d) is says)

    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "mountinfo")

        def mounts(point):
            with open(p, "w") as f:
                f.write(f"20 1 0:1 / {point} rw - btrfs /dev/x rw\n")
            return signed_in(p)
        check("trial: a folder mounted under /home is a person signed in", lambda: mounts("/home/dev"))
        check("trial: /home itself, or deeper, is not", lambda: not mounts("/home") and not mounts("/home/dev/.cache"))
        var = os.path.join(d, f"LoaderBootCountPath-{LOADER_GUID}")
        check("trial: a start that is not counted is not on trial", lambda: not on_trial(d, lambda: False))
        with open(var, "wb") as f:
            f.write(b"\x07\0\0\0" + "\\loader\\entries\\x+2-1.conf\0".encode("utf-16-le"))
        check("trial: a counted start is on trial until it is good",
              lambda: on_trial(d, lambda: False) and not on_trial(d, lambda: True))

    card = {"id": "0x1:0x2", "driver": "amdgpu"}
    gone = {"id": "0x1:0x2", "driver": None}
    check("trial: a display device that lost its driver is missing",
          lambda: displays_missing({"0": card}, {"0": gone}) == ["0"])
    check("trial: one that is gone, another in its place, or new asks nothing",
          lambda: not displays_missing({"0": card}, {}) and not displays_missing({"0": card}, {"0": dict(gone, id="0x3:0x4")})
          and not displays_missing({}, {"0": gone}))
    check("trial: one that had no driver asks none", lambda: not displays_missing({"0": gone}, {"0": gone}))

    def version(digest, files):
        return {"digest": digest, "image": "r.example/os:latest", "version": None, "timestamp": None, "files": files}
    dep = {"running": version(A, old), "staged": None, "kept": version(B, new)}
    rec = empty_record()
    rec["last_update"] = change(rec, B, A, "r.example/os:latest", when, "update")
    done = record_failed(rec, dep, when)
    check("trial: a version this command staged that did not start is set aside, with the reason",
          lambda: done["set_aside"]["digest"] == B and done["set_aside"]["reason"] == "did not start"
          and done["set_aside"]["how"] == "noticed" and done["last_update"] is None)
    check("trial: the record is one an older version reads", lambda: check_record(done) == done)
    check("trial: done again after a cut, it changes nothing", lambda: record_failed(done, dep, when) == done)
    held = json.loads(json.dumps(rec))
    held["set_aside"] = {"digest": "sha256:" + "c" * 64, "image": None, "version": "1.20260101.1", "since": when,
                         "went_back_to": A, "how": "back", "reason": None, "login_uid": None}
    for number in (None, "1.20250101.1", "1.20270101.1"):
        d2 = dict(dep, kept=dict(dep["kept"], version=number))
        two = record_failed(held, d2, when)
        check(f"trial: the one set aside before stays in force beside the one that did not start ({number})",
              lambda: two["set_aside"]["digest"] == B and [x["digest"] for x in two["also_set_aside"]]
              == ["sha256:" + "c" * 64] and two["history"] == [])
    tried = {"running": dict(dep["kept"], version="1.20270101.1"), "staged": None, "kept": dep["running"]}
    check("trial: a later version on trial closes none",
          lambda: notice(held, tried, False, when, True)[0]["set_aside"] == held["set_aside"]
          and notice(held, tried, False, when)[0]["set_aside"] is None)
    check("trial: a version this command did not stage is not set aside",
          lambda: record_failed(empty_record(), dep, when) == empty_record())
    check("trial: status and the refusal say why",
          lambda: "it did not start" in aside_message(done["set_aside"], "hand")
          and "did not start" in status_text(status_view(dep, False, done, None, "r.example/os:latest", False)))
    check("trial: and the version is not taken again by itself",
          lambda: decide("auto", {B}, dep, done["set_aside"], True) is not None)
    check("trial: nothing is staged on a first start",
          lambda: stops(lambda: step_trial({"form": "hand", "trial": lambda: True}), 1)
          and stops(lambda: step_trial({"form": "auto", "trial": lambda: True}), 0))

    import io

    def waits(ends):
        """wait_for_check with a made-up clock, on a start checked `ends`
        seconds in: (seconds waited, lines said)."""
        now, said = [100.0], io.StringIO()

        def passes(s):
            now[0] += s
        with contextlib.redirect_stdout(said):
            wait_for_check(lambda: now[0] < 100 + ends, lambda: now[0], passes)
        return now[0] - 100, said.getvalue().splitlines()
    check("trial: by hand, a start that is not on trial is not waited for", lambda: waits(0) == (0, []))
    check("trial: by hand, a first start is waited for, with one line",
          lambda: waits(7)[0] == 7 and len(waits(7)[1]) == 1 and "waiting until it has been checked" in waits(7)[1][0])
    check("trial: by hand, for 60 s at most", lambda: waits(10 ** 6)[0] == 60)
    check("trial: the commands of the system's units",
          lambda: parse_args(["boot", "check"]) == ("boot", "check") and parse_args(["boot", "x"]) is None
          and parse_args(["boot", "clear"]) == ("boot", "clear"))
    check("trial: nothing is installed while a version given up is not set aside",
          lambda: stops(lambda: step_trial({"form": "hand", "trial": lambda: False, "pending": lambda: True}), 1)
          and stops(lambda: step_trial({"form": "auto", "trial": lambda: False, "pending": lambda: True}), 0))
    self_test_failed(check)
    self_test_default_entry(check)
    self_test_signals(check)
    self_test_deadline(check)


def self_test_failed(check):
    """What a start that failed wrote down (T1540), cleared by the next good
    one; and the fallback's wait."""
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        for name in (FAILED, RETRIES):
            with open(os.path.join(d, f"{name}-{ROUGE_GUID}"), "wb") as f:
                f.write(b"\x07\0\0\0B 1.20261224.2900 x.mount")
        with contextlib.redirect_stdout(io.StringIO()):
            boot_clear(efivars=d, good=lambda: False)
        check("failed: a start that is not good clears nothing", lambda: rouge_var(FAILED, d) is not None)
        with contextlib.redirect_stdout(io.StringIO()):
            boot_clear(efivars=d, good=lambda: True)
        check("failed: the next good start clears it all",
              lambda: all(rouge_var(n, d) is None for n in (FAILED, RETRIES, SCREEN_RECORD)))

        def nothing():
            raise AssertionError("waited")
        check("failed: with nothing written, nothing is waited for", lambda: boot_clear(efivars=d, good=nothing) is None)

        def fallback(pending, good):
            did = []
            with open(os.path.join(d, "lock"), "w") as lock, contextlib.redirect_stdout(io.StringIO()):
                was = say
                try:
                    globals().update(say=lambda level, message: None)
                    fallback_once_good(lock, lambda: pending, lambda: did.append("waited") or good,
                                       lambda: did.append("acted"))
                finally:
                    globals().update(say=was)
            return did
        check("failed: nothing given up: nothing is waited for", lambda: fallback(False, True) == [])
        check("failed: a version given up is set aside after this start is good",
              lambda: fallback(True, True) == ["waited", "acted"])
        check("failed: and after the wait where this start never is", lambda: fallback(True, False) == ["waited", "acted"])
    self_test_failed_script(check)
    self_test_failed_counter(check)
    self_test_check_partition(check)
    self_test_game(check)


@contextlib.contextmanager
def silent_console(folder):
    """A console that takes nothing: a FIFO that nobody reads, where a write
    stands. Those left standing are let go at the end."""
    path = os.path.join(folder, "silent")
    os.mkfifo(path)
    try:
        yield path
    finally:
        fd = os.open(path, os.O_RDONLY | os.O_NONBLOCK)
        time.sleep(0.5)
        os.close(fd)
        os.unlink(path)


def self_test_failed_script(check):
    """The shell script of emergency and rescue mode, with stand-ins."""
    import tempfile
    script = os.path.join(os.path.dirname(os.path.realpath(__file__)), "rouge-boot-failed")
    if not os.path.exists(script):
        script = "/usr/libexec/rouge/boot-failed"
    with tempfile.TemporaryDirectory() as d:
        log = os.path.join(d, "log")
        count, systemctl = os.path.join(d, "count"), os.path.join(d, "systemctl")
        with open(count, "w") as f:
            f.write('echo "count $ROUGE_FAILED_WHERE $ROUGE_FAILED_UNIT" >> "$FAKE_LOG"\nexit "$FAKE_RC"\n')
        with open(systemctl, "w") as f:
            f.write('#!/bin/sh\ncase $1 in\nlist-units) echo "x.mount loaded failed failed X" ;;\n'
                    '*) echo "$*" >> "$FAKE_LOG" ;;\nesac\n')
        os.chmod(systemctl, 0o755)

        def run(rc=0, counter=count, words=(), console="/dev/null"):
            if os.path.exists(log):
                os.unlink(log)
            env = dict(os.environ, ROUGE_TEST_COUNT=counter, ROUGE_TEST_SYSTEMCTL=systemctl, ROUGE_TEST_WAIT="0",
                       ROUGE_TEST_CONSOLE=console, FAKE_RC=str(rc), FAKE_LOG=log)
            try:
                subprocess.run(["/bin/sh", script, *words], env=env, stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL, check=False, timeout=30)
            except subprocess.TimeoutExpired:
                return ["waited for the console"]
            if not os.path.exists(log):
                return []
            with open(log) as f:
                return f.read().splitlines()
        check("failed: counted with the letter and the unit, then restarted",
              lambda: run() == ["count B x.mount", "reboot --force"])
        check("failed: a unit given is the one written down",
              lambda: run(words=("C", "rouge-greeter.service")) == ["count C rouge-greeter.service", "reboot --force"])
        check("failed: only a count that says so restarts: any other end is off",
              lambda: all(run(rc) == ["count B x.mount", "poweroff --force"] for rc in (1, 4, 124, 127))
              and run(counter=os.path.join(d, "none")) == ["poweroff --force"])
        with silent_console(d) as silent:
            check("failed: a console that takes nothing holds neither the restart nor the power-off",
                  lambda: run(console=silent) == ["count B x.mount", "reboot --force"]
                  and run(1, console=silent) == ["count B x.mount", "poweroff --force"])


def self_test_failed_counter(check):
    """The program that counts a failed start, on folders: sourced as dracut
    sources it, and as the running system runs it. In the image it is
    /usr/libexec/rouge/count-failed."""
    import tempfile
    script = os.path.join(os.path.dirname(os.path.realpath(__file__)),
                          "../bootc/dracut/90rouge-boot-failed/rouge-boot-failed.sh")
    if not os.path.exists(script):
        script = "/usr/libexec/rouge/count-failed"
    with tempfile.TemporaryDirectory() as d:
        vars_, entries = os.path.join(d, "vars"), os.path.join(d, "loader", "entries")
        os.mkdir(vars_)
        os.makedirs(entries)
        off = os.path.join(d, "off")

        def selected(name):
            with open(os.path.join(vars_, f"{SELECTED}-{LOADER_GUID}"), "wb") as f:
                f.write(b"\x07\0\0\0" + (name + "\0").encode("utf-16-le"))

        def counted_by_loader(name):
            path = os.path.join(vars_, f"LoaderBootCountPath-{LOADER_GUID}")
            if name:
                with open(path, "wb") as f:
                    f.write(b"\x07\0\0\0" + (f"\\loader\\entries\\{name}\0").encode("utf-16-le"))
            elif os.path.exists(path):
                os.unlink(path)

        # The partition this start came from, and the kernel's list of them.
        uuid, block = "1a2b3c4d-1111-4222-8333-0123456789ab", os.path.join(d, "block")
        with open(os.path.join(vars_, f"StubDevicePartUUID-{LOADER_GUID}"), "wb") as f:
            f.write(b"\x07\0\0\0" + (uuid.upper() + "\0").encode("utf-16-le"))

        def disks(*ids):
            shutil.rmtree(block, ignore_errors=True)
            for i, x in enumerate(("another", *ids)):
                os.makedirs(os.path.join(block, f"sd{i}1"))
                with open(os.path.join(block, f"sd{i}1", "uevent"), "w") as f:
                    f.write(f"MAJOR=8\nDEVNAME=sd{i}1\nDEVTYPE=partition\nPARTN=1\nPARTUUID={x}\n")

        def run(*names, esp=d, efivars=vars_, where=None, unit="", path=(), console="/dev/null"):
            for n in os.listdir(entries):
                os.unlink(os.path.join(entries, n))
            for n in names:
                with open(os.path.join(entries, n), "w") as f:
                    f.write("title x\nversion 1.20261224.2900\nsort-key bootc-x-0\n")
            env = dict(os.environ, ROUGE_TEST_EFIVARS=efivars, ROUGE_TEST_ESP=esp, ROUGE_TEST_WAIT="0",
                       ROUGE_TEST_BLOCK=block, ROUGE_TEST_CONSOLE=console, ROUGE_TEST_POWEROFF=f"touch {off}",
                       ROUGE_FAILED_WHERE=where or "", ROUGE_FAILED_UNIT=unit, PATH=os.pathsep.join((*path, os.environ["PATH"])))
            try:
                subprocess.run(["/bin/sh", "-c", '. "$1"', "sh", script], env=env, stdout=subprocess.DEVNULL,
                               stderr=subprocess.DEVNULL, check=False, timeout=30)
            except subprocess.TimeoutExpired:
                return ["waited for the console"]
            return sorted(os.listdir(entries))

        def forget():
            for path in (off, os.path.join(vars_, f"{RETRIES}-{ROUGE_GUID}"),
                         os.path.join(vars_, f"LoaderEntryOneShot-{LOADER_GUID}")):
                with contextlib.suppress(FileNotFoundError):
                    os.unlink(path)

        disks(uuid)
        selected("bootc_x-1.conf")
        check("initrd: a good version is counted, one try of three used",
              lambda: run("bootc_x-1.conf", "bootc_x-0.conf") == ["bootc_x-0.conf", "bootc_x-1+2-1.conf"]
              and rouge_var(FAILED, vars_) == "D 1.20261224.2900" and rouge_var(RETRIES, vars_) is None)
        syncs, synced = os.path.join(d, "syncs"), os.path.join(d, "synced")
        os.mkdir(syncs)
        with open(os.path.join(syncs, "sync"), "w") as f:
            f.write(f"#!/bin/sh\necho \"$* $(ls {entries})\" >>{synced}\n")
        os.chmod(f.name, 0o755)

        def said():
            with open(synced) as f:
                return f.read().splitlines()
        check("  and the new name is on the disk: the file system first, then the folder",
              lambda: run("bootc_x-1.conf", path=(syncs,)) and said() == [
                  f"-f {d} bootc_x-1+2-1.conf", f"{entries} bootc_x-1+2-1.conf"])
        for name in "bootc_x-1+1-2.conf", "bootc_x-1+0-3.conf":
            counted_by_loader(name)
            check(f"initrd: a start the loader counted is left as it is ({name})",
                  lambda: run(name) == [name] and rouge_var(RETRIES, vars_) is None)
        # The loader moves the counter of a version without tries as well.
        for i, name in enumerate(("bootc_x-1+0-4.conf", "bootc_x-1+0-5.conf", "bootc_x-1+0-6.conf", "bootc_x-1+0-10.conf")):
            counted_by_loader(name)
            check(f"initrd: a version without tries is counted in the variable, start {i + 1}: "
                  + ("a restart", "a restart", "the screen", "off")[i],
                  lambda: run(name) == [name] and rouge_var(RETRIES, vars_) == str(i + 1)
                  and (efivar("LoaderEntryOneShot", vars_) == SCREEN_ENTRY) is (i >= 2) and os.path.exists(off) is (i == 3))
        forget()
        counted_by_loader(None)
        check("initrd: a counter the loader could not move is counted in the variable",
              lambda: run("bootc_x-1+2-1.conf") == ["bootc_x-1+2-1.conf"] and rouge_var(RETRIES, vars_) == "1")
        forget()
        for what, ids in (("a copy of the disk, with the same ids", (uuid, uuid)), ("no partition with its id", ())):
            disks(*ids)
            check(f"initrd: {what}: nothing is renamed, and the variable counts",
                  lambda: run("bootc_x-1.conf") == ["bootc_x-1.conf"] and rouge_var(RETRIES, vars_) == "1")
            counted_by_loader("bootc_x-1+2-1.conf")
            check("  and a start the loader counted is not counted there too",
                  lambda: run("bootc_x-1+2-1.conf") == ["bootc_x-1+2-1.conf"] and rouge_var(RETRIES, vars_) == "1")
            counted_by_loader("bootc_x-1+0-4.conf")
            check("  but one without tries is",
                  lambda: run("bootc_x-1+0-4.conf") == ["bootc_x-1+0-4.conf"] and rouge_var(RETRIES, vars_) == "2")
            counted_by_loader(None)
            forget()
        disks(uuid)
        selected("bootc_x-1.conf")
        check("running system: the same, with the letter and the unit",
              lambda: run("bootc_x-1.conf", where="B", unit="home-a\\x2db.mount") == ["bootc_x-1+2-1.conf"]
              and rouge_var(FAILED, vars_) == "B 1.20261224.2900 home-a\\x2db.mount")
        check("running system: a unit name that is none is left out",
              lambda: run("bootc_x-1.conf", where="B", unit="a b") and rouge_var(FAILED, vars_) == "B 1.20261224.2900")
        def starts_itself(preferred=None, default=WINDOWS):
            for name, entry in ((PREFERRED, preferred), (DEFAULT, default)):
                path = os.path.join(vars_, f"{name}-{LOADER_GUID}")
                if entry:
                    with open(path, "wb") as f:
                        f.write(b"\x07\0\0\0" + (entry + "\0").encode("utf-16-le"))
                elif os.path.exists(path):
                    os.unlink(path)

        def next_try(*names, counted=None, **marks):
            """(Preferred, Default) after a start of the first one failed;
            counted: the name that the loader says it gave the entry."""
            starts_itself(**marks)
            counted_by_loader(counted)
            run(*names)
            got = efivar(PREFERRED, vars_), efivar(DEFAULT, vars_)
            starts_itself(default=None)
            counted_by_loader(None)
            with contextlib.suppress(FileNotFoundError):
                os.unlink(os.path.join(vars_, f"{RETRIES}-{ROUGE_GUID}"))
            return got
        this = "bootc_x-1.conf"
        check("initrd: Windows starts by itself: the next try is this version's, counted here or by the loader",
              lambda: next_try(this) == next_try("bootc_x-1+2-1.conf", counted="bootc_x-1+2-1.conf") == (this, WINDOWS))
        with open(os.path.join(vars_, f"{FAILED}-{ROUGE_GUID}"), "rb") as f:
            check("  and what failed is written down as before", lambda: f.read()[4:] == b"D 1.20261224.2900")
        check("  no try left, none written down, or no entry: Windows", lambda: all(
            next_try(*names, counted=c, preferred=this) == (None, WINDOWS) for names, c in (
                (["bootc_x-1+0-3.conf"], "bootc_x-1+0-3.conf"), (["bootc_x-1+0-4.conf"], "bootc_x-1+0-4.conf"),
                (["bootc_x-1+3.conf"], "bootc_x-1+2-1.conf"), (["bootc_x-1+2-1.conf"], None), ([], None))))
        disks(uuid, uuid)
        check("  a copy of the disk is attached: by the loader's word", lambda:
              next_try("bootc_x-1+2-1.conf", counted="bootc_x-1+2-1.conf") == (this, WINDOWS)
              and next_try("bootc_x-1+0-3.conf", counted="bootc_x-1+0-3.conf", preferred=this) == (None, WINDOWS)
              and next_try(this, preferred=this) == (None, WINDOWS))
        disks(uuid)
        check("  chosen with the key d: left for the next good start", lambda: next_try(this, preferred=WINDOWS, default=None) == (WINDOWS, None))
        second = WINDOWS + "-0123abcd"
        check("  the same for a second Windows, and for nothing that only looks like one", lambda:
              next_try(this, default=second) == (this, second)
              and next_try(this, preferred=second, default=None) == (second, None)
              and next_try(this, default=WINDOWS + "-0123abc") == (None, WINDOWS + "-0123abc")
              and next_try(this, default=second + "0") == (None, second + "0"))
        check("  not chosen: nothing is written", lambda: next_try(this, default=None) == (None, None)
              and next_try(this, preferred="other.conf", default=None) == ("other.conf", None))
        selected("rouge-installer.conf")
        check("initrd: what is no version of bootc's is left alone",
              lambda: run("rouge-installer.conf") == ["rouge-installer.conf"])
        selected("bootc_x-1.conf")
        for _ in range(2):
            run()
        check("initrd: with no entry to count, two restarts ask nothing",
              lambda: rouge_var(RETRIES, vars_) == "2" and efivar("LoaderEntryOneShot", vars_) is None)
        run()
        check("initrd: the third asks the loader for the screen once",
              lambda: efivar("LoaderEntryOneShot", vars_) == SCREEN_ENTRY and not os.path.exists(off))
        os.unlink(os.path.join(vars_, f"LoaderEntryOneShot-{LOADER_GUID}"))
        run()
        check("initrd: after that it is off, and the screen is not asked for again",
              lambda: os.path.exists(off) and efivar("LoaderEntryOneShot", vars_) is None)
        os.unlink(off)
        os.unlink(os.path.join(vars_, f"{SELECTED}-{LOADER_GUID}"))
        run("bootc_x-1.conf")
        check("initrd: no entry said: off, nothing to count by", lambda: os.path.exists(off))
        os.unlink(off)
        selected("bootc_x-1.conf")
        os.mkdir(os.path.join(d, "ro"))
        for n in (f"{SELECTED}-{LOADER_GUID}",):
            shutil.copy(os.path.join(vars_, n), os.path.join(d, "ro", n))
        os.mkdir(os.path.join(d, "ro", f"{RETRIES}-{ROUGE_GUID}"))
        run(efivars=os.path.join(d, "ro"))
        check("initrd: with no variable to count in either, off", lambda: os.path.exists(off))
        os.unlink(off)
        with silent_console(d) as silent:
            check("initrd: a console that takes nothing holds neither the count nor the power-off",
                  lambda: run("bootc_x-1.conf", console=silent) == ["bootc_x-1+2-1.conf"]
                  and run(efivars=os.path.join(d, "ro"), console=silent) == [] and os.path.exists(off))

        # Which partition is mounted for the entries: a mount that writes down
        # what it was asked, and fails.
        tools, asked = os.path.join(d, "tools"), os.path.join(d, "asked")
        os.mkdir(tools)
        for name, does in (("mkdir", ":"), ("mount", f'echo "$*" >"{asked}"; exit 1'), ("umount", ":")):
            with open(os.path.join(tools, name), "w") as f:
                f.write(f"#!/bin/sh\n{does}\n")
            os.chmod(os.path.join(tools, name), 0o755)

        def mounted(*there, **said):
            disks(*there)
            with contextlib.suppress(FileNotFoundError):
                os.unlink(asked)
            for name in ("Loader", "Stub"):
                path = os.path.join(vars_, f"{name}DevicePartUUID-{LOADER_GUID}")
                with contextlib.suppress(FileNotFoundError):
                    os.unlink(path)
                if name in said:
                    with open(path, "wb") as f:
                        f.write(b"\x06\0\0\0" + (said[name] + "\0").encode("utf-16-le"))
            path = os.environ["PATH"]
            os.environ["PATH"] = f"{tools}:{path}"
            try:
                run("bootc_x-1.conf", esp="")
            finally:
                os.environ["PATH"] = path
            if not os.path.exists(asked):
                return None
            with open(asked) as f:
                return f.read().split()[-2]
        check("initrd: the entries are looked for where the boot image came from",
              lambda: mounted("ab-1", "cd-2", Loader="AB-1", Stub="CD-2") == "/dev/disk/by-partuuid/cd-2")
        check("initrd: neither where a copy of that partition is attached",
              lambda: mounted("ab-1", "cd-2", "cd-2", Loader="AB-1", Stub="CD-2") is None)
        check("initrd: and never on the loader's partition, which may be another system's",
              lambda: mounted("ab-1", Loader="AB-1") is None)


def self_test_game(check):
    """An update put off for a game (task T1955)."""
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
        day = 1_800_000_000
        game = lambda t: put_off_for_game(r, playing=lambda: True, now=lambda: t)  # noqa: E731
        check("no game: nothing waits", lambda: put_off_for_game(r, playing=lambda: False) is False
              and r.read_put_off() is None)
        check("a game: put off, and since when is written", lambda: game(day) and r.read_put_off() == day)
        check("still put off a second before 24 hours, counted from the first time",
              lambda: game(day + GAME_LIMIT - 1) and r.read_put_off() == day)
        check("after 24 hours it prepares beside a game", lambda: game(day + GAME_LIMIT) is False)
        check("a clock set back counts anew", lambda: game(day - 100) and r.read_put_off() == day - 100)
        check("a note that cannot be read counts anew",
              lambda: r.write_note(GAME_NAME, {"since": 5}) is None and game(day) and r.read_put_off() == day)
        check("forgotten once it has prepared", lambda: r.forget_put_off() is None and r.read_put_off() is None
              and r.forget_put_off() is None)
        unit = os.path.join(d, "user-1.slice", "user@1.service", "session.slice")
        os.makedirs(os.path.join(unit, "rouge-game-reset@a.service"))
        pattern = os.path.join(d, "user-*.slice", "user@*.service", "session.slice", "rouge-game@*.service")
        check("no game mode unit: no game", lambda: not game_in_front(pattern))
        check("a game mode unit: a game", lambda: os.mkdir(os.path.join(unit, "rouge-game@a\\x2db.service")) is None
              and game_in_front(pattern))


def self_test_keep_screen(check):
    """The script that keeps the screen on the EFI partition (T1540), on
    folders. Its file is only in the source tree."""
    import tempfile
    script = os.path.join(os.path.dirname(os.path.realpath(__file__)), "../stop/keep-screen")
    if not os.path.exists(script):
        script = "/usr/libexec/rouge/keep-screen"
    if not os.path.exists(script):
        return
    with tempfile.TemporaryDirectory() as d:
        signed, esp = os.path.join(d, "signed"), os.path.join(d, "esp")
        os.makedirs(os.path.join(esp, "EFI", "rouge"))
        kept = os.path.join(esp, "EFI", "Linux", SCREEN_ENTRY)
        marker = os.path.join(esp, "EFI", "rouge", "cannot-start.words")

        def run(**more):
            env = dict(os.environ, ROUGE_TEST_SCREEN=signed, ROUGE_TEST_ESP=esp, **more)
            return subprocess.run(["/bin/sh", script], env=env, check=False).returncode

        def holds(text):
            with open(kept, "rb") as f:
                return f.read() == text
        check("screen: nothing to keep in an image nothing sealed", lambda: run() == 0 and not os.path.exists(kept))
        for text in (b"one", b"two"):
            with open(signed, "wb") as f:
                f.write(text)
            open(marker, "w").close()
            check(f"screen: kept as the image has it ({text.decode()}), and the installer's marker goes",
                  lambda: run() == 0 and holds(text) and not os.path.exists(marker))
        before = os.stat(kept).st_mtime_ns, os.stat(kept).st_ino
        check("screen: what is the same is not written again",
              lambda: run() == 0 and (os.stat(kept).st_mtime_ns, os.stat(kept).st_ino) == before)
        # What bootctl names where our own partition is not mounted.
        with open(signed, "wb") as f:
            f.write(b"three")
        open(marker, "w").close()
        check("screen: never on a start-up partition that stays another system's", lambda: run(ROUGE_TEST_EFI=esp) == 1
              and holds(b"two") and os.path.exists(marker))

        def ours_at(path):
            was = globals()["esp_path"]
            globals()["esp_path"] = lambda which: path
            try:
                return boot_path()
            except Stop:
                return None
            finally:
                globals()["esp_path"] = was
        check("our boot images' partition: never that one either", lambda: (ours_at("/boot"), ours_at("/efi")) == ("/boot", None))
        alone = os.path.join(os.path.dirname(script), "../presets/50-rouge-no-seed-beside.conf")
        if os.path.exists(alone):
            with open(alone) as f:
                text = f.read().split("[Unit]\n")[1].split("\n")
            check("no random seed beside another system, also before its partition is mounted", lambda: {
                "ConditionPathExists=!/run/systemd/generator.late/efi.mount", "ConditionPathIsMountPoint=!/efi"} <= set(text))

        # shared-efi, with programs that write down how they were called.
        script = os.path.join(os.path.dirname(script), "shared-efi")
        asked, synced, tools, efi, image = (os.path.join(d, n) for n in ("asked", "synced", "tools", "efi", "image"))
        os.mkdir(tools)
        ours, half, fallback = "EFI/ROUGE/BOOTX64.EFI", "EFI/ROUGE/BOOTX64.NEW", "EFI/BOOT/BOOTX64.EFI"

        def boot_loader(version, build=b"", product="systemd-boot"):
            return b"MZ\0" + build + f"\0#### LoaderInfo: {product} {version} ####\0".encode()
        new, windows = boot_loader("261.5"), b"MZ another system's program"

        def tree(top, files=None):
            """The files under top, {path: content}; made so first, if given."""
            if files is not None:
                shutil.rmtree(top, ignore_errors=True)
                os.makedirs(top)
                for path, data in files.items():
                    os.makedirs(os.path.dirname(os.path.join(top, path)), exist_ok=True)
                    with open(os.path.join(top, path), "wb") as f:
                        f.write(data)
            found = {}
            for folder, _, names in os.walk(top):
                for name in names:
                    with open(os.path.join(folder, name), "rb") as f:
                        found[os.path.relpath(os.path.join(folder, name), top)] = f.read()
            return found

        def folders(how):
            """The partition's folders really are read-only, or not (root
            writes all the same)."""
            for folder, _, _ in os.walk(efi):
                os.chmod(folder, 0o555 if how == "ro" else 0o755)

        def shared(files, *args, by=None, image_has=new, mounted=True, state="ro", fails="none", more=(), tells=None, does_cp=None,
                   does_mv=None, does_rm=None, does_sum=None, compares=None, unit="not-found", looks=0, room=1 << 30, hides="-", twice="-", signer=None,
                   fsck=(0, "fsck.fat 4.2 (2021-01-31)\n/dev/x1: 13 files, 5/99 clusters")):
            """(status, what was asked for, the partition's files after it)."""
            told = tells or f'echo "autofs rw,fd=1"; echo "vfat $(cat "{d}/state"),fmask=0177"'
            for name, does in (("mount", f'o=${{2#remount,}}; how=${{o%%,*}}; [ "$1 $3" = "-o {efi}" ] && [ "$o" != "$2" ] || exit 9; '
                                         f'echo "$2" >>"$asked"; [ "$how" != {fails} ] || exit 32; echo "$how" >"{d}/state"; '
                                         f'[ "$how" = ro ] && m=555 || m=755; find "{efi}" -type d -exec chmod "$m" {{}} +'),
                               ("findmnt", f'[ "$*" != "-nro SOURCE -t vfat -M {efi}" ] || exec echo /dev/x1; '
                                           f'[ "$*" = "-nro FSTYPE,FS-OPTIONS -M {efi}" ] || exit 9; {told}'),
                               ("fsck.vfat", f'[ "$*" = "-n /dev/x1" ] || exit 9; echo "Cannot initialize conversion from codepage 850" >&2; '
                                             f'cat <<"END"\n{fsck[1]}\nEND\nexit {fsck[0]}'),
                               ("bootctl", 'echo "bootctl $*" >>"$asked"'),
                               ("cp", does_cp or 'exec /bin/cp "$@"'), ("rm", does_rm or 'exec /bin/rm "$@"'),
                               ("sha256sum", does_sum or f'exec {shutil.which("sha256sum")} "$@"'),
                               # What it is asked, and what our folder holds then: + is the image's loader.
                               ("sync", f'cd "{efi}/EFI/ROUGE" && echo "$*:" $(for f in *; do cmp -s "$f" "{image}/systemd-bootx64.efi.signed" '
                                        f'&& echo "$f+" || echo "$f"; done) >>"{synced}"; [ {fails} != sync ]'),
                               ("mv", does_mv or f'[ "$1" = --exchange ] || exec /bin/mv "$@"; /bin/mv "$2" "{d}/x" && /bin/mv "$3" "$2" '
                                                 f'&& /bin/mv "{d}/x" "$3"'),
                               # Where there is none (a Mac), the lock is not what is tested.
                               *(() if shutil.which("flock") else (("flock", '[ "$*" = "-w 60 9" ]'),)),
                               ("mountpoint", f"exit {int(not mounted)}"),
                               ("systemctl", f'[ "$*" = "show -P LoadState efi.mount" ] || exit 9; echo {unit}'),
                               # hides: the name in the list of its folder of what one of ours leads to is another; twice: two have it.
                               ("find", f'[ "$1 $2" != "{efi} -mindepth" ] || [ {looks} = 0 ] || exit {looks}; '
                                        f'[ "$6 $7" != "-iname {hides}" ] || exit 0; '
                                        f'[ "$6 $7" != "-iname {twice}" ] || /usr/bin/find "$@"; exec /usr/bin/find "$@"'),
                               ("df", f'[ "$*" = "-P -B 1 {efi}" ] || exit 9; echo "Filesystem 1-blocks Used Available Capacity Mounted on"; '
                                      f'echo "/dev/x1  98304 7 {room} 93% {efi}"'),
                               ("systemd-analyze", compares or '[ "$1 $3" = "compare-versions gt" ] && [ "$2" != "$4" ] && '
                                                   '[ "$(printf "%s\\n" "$2" "$4" | sort -V | tail -n 1)" = "$2" ]')):
                # A new file each time: something the check before left behind may start the one there at this instant,
                # and then it cannot be opened for writing (ETXTBSY).
                at = os.path.join(tools, name)
                with open(at + ".new", "w") as f:
                    f.write(f'#!/bin/sh\nasked="{asked}"\n{does}\n')
                os.chmod(at + ".new", 0o755)
                os.replace(at + ".new", at)
            if os.path.isdir(efi):
                folders("rw")
            tree(efi, files)
            folders(state)
            tree(image, {"systemd-bootx64.efi": b"not signed", "systemd-bootx64.efi.signed": image_has, **dict(more)})
            for path, text in ((asked, ""), (synced, ""), (os.path.join(d, "state"), state)):
                with open(path, "w") as f:
                    f.write(text)
            env = dict(os.environ, ROUGE_TEST_EFI=efi, ROUGE_TEST_LOADER=image, ROUGE_TEST_KEPT=os.path.join(d, "kept"),
                       ROUGE_TEST_SIGNER=signer or rouge_signer.__file__,
                       ROUGE_TEST_LOCK=os.path.join(d, "lock"), PATH=f"{tools}:{os.environ['PATH']}")
            rc = subprocess.run(["/bin/sh", by or script, *args], env=env, check=False, stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL).returncode
            with open(asked) as f:
                return rc, f.read().split("\n")[:-1], tree(efi)

        def start(there, shut=0, asks=("rw", "ro"), left=None, **more):
            """A start where our loader is `there`, None for none: whether the
            partition is opened and shut again, and holds `left` or as before."""
            files = {fallback: windows, "EFI/BOOT/BOOTX64.EFI.new": b"theirs", "loader/loader.conf": b"theirs",
                     **({} if there is None else {ours: there}), **more.pop("besides", {})}
            files = {p: x for p, x in files.items() if x is not None}
            does = more.pop("does", None)
            rc, said, now = shared(files, *([does] if does else []), **more)
            return (rc, now) == (shut, {**files, **(left or {})} if left != "swept" else {
                p: x for p, x in files.items() if p != half}) and said == [
                    f"remount,{how},nosuid,nodev,noexec,noatime,nosymfollow" for how in asks]
        old, anew = boot_loader("261.4"), {ours: new}
        check("shared EFI partition: the image's loader is there: not opened", lambda: start(new, asks=()))
        check("  the same version in other bytes: not opened", lambda: start(boot_loader("261.5", b"signed anew"), asks=()))
        check("  a newer one: not opened", lambda: start(boot_loader("261.10"), asks=()))
        check("  an older one: opened, that one file replaced, shut", lambda: start(old, left=anew))
        check("  no fallback file: not opened, and none is put there", lambda: start(new, asks=(), besides={fallback: None}))
        check("  nor when an older one of ours is replaced", lambda: start(old, left=anew, besides={fallback: None}))
        check("  an older systemd-boot in the fallback's place is not ours: not opened", lambda: start(
            new, asks=(), besides={fallback: old}))
        check("  none of ours: not opened", lambda: start(None, asks=()))
        check("  another system's loader like ours is not touched", lambda: start(
            None, asks=(), besides={"EFI/systemd/systemd-bootx64.efi": old, "EFI/systemd/systemd-bootx64.efi.new": b"theirs"}))
        check("  one that says no version: said, not opened", lambda: start(b"MZ no word", shut=1, asks=()))
        check("  one that says something else there: the same", lambda: all(
            start(boot_loader(x), shut=1, asks=()) for x in ("--version", "bad version", "", "v1")))
        check("  one that says it too late to be ours: the same", lambda: start(b"MZ" + bytes(16 << 20) + old, shut=1, asks=()))
        check("  the two cannot be compared: the same", lambda: all(
            start(old, shut=1, asks=(), compares=f"exit {x}") for x in (2, 127)) and start(old, asks=(), compares="exit 1"))
        check("  something else where the folder of all loaders is: the same", lambda: all(shared({"EFI": b"theirs"}, *x) == (
            1, [], {"EFI": b"theirs"}) for x in ((), ("replace",))))
        for what, there in (("folder", {"EFI/ROUGE": b"theirs"}), ("loader", {f"{ours}/x": b"theirs"}), ("file that a cut leaves", {
                f"{half}/x": b"theirs"})):
            check(f"  something else where our {what} goes: said, not opened", lambda there=there: all(
                start(None, shut=1, asks=(), besides=there, does=x) for x in (None, "replace")))
        check("  another product's: the same", lambda: start(boot_loader("1", product="other-boot"), shut=1, asks=()))
        check("  the image's says no version: the same", lambda: start(boot_loader("1"), shut=1, asks=(), image_has=b"MZ no word"))
        check("  our folder without it: put back", lambda: start(None, left=anew, besides={"EFI/ROUGE/other": b"x"}))
        check("  the same beside what a cut left", lambda: shared({half: b"MZ"})[0::2] == (0, anew))
        check("  one with a number of ours is newer than systemd's", lambda: start(
            new, left={ours: boot_loader("261.5-1")}, image_has=boot_loader("261.5-1")))
        check("  what a cut left of an update opens nothing by itself", lambda: all(
            start(x, asks=(), besides={half: y}, does=z) for x, z in ((new, None), (new, "replace"), (boot_loader("261.10"), None))
            for y in (b"MZ", b"", old)))
        check("  beside an older one it goes, as that is replaced", lambda: shared({ours: old, half: b"MZ"})[2] == anew)
        # Ours is gone, and what a cut left is the one whole loader there.
        by_us, by_others = ([rouge_signer.made_program(b"x", boot_loader(v, b), key=k) for v, b in (("261.5", b""), ("261.4", b""))]
                            for k in (b"ours", b"theirs"))
        only = {"image_has": by_us[0]}
        check("  the only whole one there gets its name before another is written", lambda: shared(
            {half: by_us[1]}, does_cp='echo MZ >"$2"; exit 1', **only)[0::2] == (1, {ours: by_us[1]}))
        check("    and is replaced then", lambda: shared({half: by_us[1]}, **only)[0::2] == (0, {ours: by_us[0]}))
        check("    where it is this system's it is all there is to do", lambda: shared(
            {half: by_us[0]}, does_cp="exit 1", **only)[0::2] == (0, {ours: by_us[0]}))
        check("    one that is cut, or that somebody else signed, does not get it", lambda: all(shared(
            {half: x}, does_cp='echo MZ >"$2"; exit 1', **only)[0::2] == (1, {}) for x in (by_us[1][:-9], by_others[1], b"")))
        # Not readable is not the same as not whole.
        fails = os.path.join(d, "signer.py")

        def unread(what, half_=by_us[1]):
            """The signer's look at what a cut left ends so: nothing is opened, and nothing goes."""
            with open(fails, "w") as f:
                f.write(f"import runpy, sys\nsys.path.insert(0, {os.path.dirname(rouge_signer.__file__)!r})\n"
                        f"if sys.argv[1:2] == ['signer'] and sys.argv[2].endswith('.NEW'):\n    {what}\n"
                        f"runpy.run_path({rouge_signer.__file__!r}, run_name='__main__')\n")
            return shared({half: half_}, signer=fails, **only) == (1, [], {half: half_})
        check("    one that cannot be read may be whole: said, not opened, it stays", lambda: all(
            unread(x) for x in ("raise OSError(5, 'Input/output error')", "sys.exit(2)", "sys.exit(127)")))
        check("    nor where the look itself is not there", lambda: shared({half: by_us[1]}, signer=fails + "x", **only) == (
            1, [], {half: by_us[1]}))
        check("  the second name is made, and never opened where it is there", lambda: all(shared(
            {**x, half: b"theirs"}, does_rm="exit 0")[0::2] == (1, {**x, half: b"theirs"}) for x in ({ours: old}, {})))
        check("  a loader that cannot be compared is not another: said, not opened", lambda: all(
            start(x, shut=1, asks=(), does="replace", does_sum=f"echo x; exit {y}") for x in (old, new) for y in (1, 127)))
        check("  a name of ours that leads to something with another name, or is there twice: said, not opened", lambda: all(
            shared(x, *y, **{how: z}) == (1, [], x) for x in ({ours: old, half: b"MZ"},) for y in ((), ("replace",))
            for z in ("EFI", "ROUGE", "BOOTX64.EFI", "BOOTX64.NEW") for how in ("hides", "twice")) and start(None, shut=1, asks=(), hides="ROUGE", besides={"EFI/ROUGE/x": b"x"}))
        # FAT finds a name in any letters; a folder does so on a Mac, not on Linux.
        check("    in small letters it is the same name", lambda: shared({"efi/rouge/bootx64.efi": old})[1] != []
              or not os.path.exists(os.path.join(efi, "EFI")))
        big = boot_loader("261.5", bytes(5000))
        check("  no room for the copy: said, not opened", lambda: all(start(
            old, shut=1, asks=(), image_has=big, room=x, does=y) for x in (0, len(big) - 1) for y in (None, "replace")))
        check("    just enough", lambda: start(old, left={ours: big}, image_has=big, room=len(big)))
        check("    with what a cut left, which goes first", lambda: shared(
            {ours: old, half: bytes(3000)}, image_has=big, room=len(big) - 3000)[0::2] == (0, {ours: big})
            and shared({ours: old, half: bytes(3000)}, image_has=big, room=len(big) - 3001)[:2] == (1, []))
        larger = rouge_signer.made_program(b"x", big, key=b"ours")
        check("    the only whole one gets its name all the same", lambda: shared(
            {half: by_us[1]}, room=0, does_cp='echo MZ >"$2"; exit 1', image_has=larger)[0::2] == (1, {ours: by_us[1]})
            and shared({ours: by_us[1]}, room=0, image_has=larger)[:2] == (1, []))
        check("    how much there is cannot be told: the same as none", lambda: start(old, shut=1, asks=(), room="-"))
        check("  it cannot be opened: said, nothing written", lambda: start(old, shut=32, asks=("rw",), fails="rw"))
        check("  it cannot be shut: said", lambda: start(old, shut=1, left=anew, fails="ro"))
        check("  the copy fails: said, shut, ours as it was", lambda: start(old, shut=1, does_cp='echo MZ >"$2"; exit 1'))

        def syncs(files, **more):
            """What was put on the disk, in order, with what our folder held."""
            shared(files, **more)
            with open(synced) as f:
                return f.read().replace(f"{efi}/", "").replace(efi, "all").split("\n")[:-1]

        def settled(holds):
            """The whole file system, then our folder: FAT writes a renamed
            file's entry with the file, not with the folder."""
            return [f"--file-system all: {holds}", f"EFI/ROUGE: {holds}"]
        check("  replaced: whole before it has the name, and the one before removed only after that", lambda: syncs({ours: old}) == [
            *settled("BOOTX64.EFI BOOTX64.NEW+"), *settled("BOOTX64.EFI+ BOOTX64.NEW"), *settled("BOOTX64.EFI+")])
        check("  put back: whole before it has the name", lambda: syncs({"EFI/ROUGE/A": b"x"}) == [
            *settled("A BOOTX64.NEW+"), *settled("A BOOTX64.EFI+")])
        check("  removed: on the disk the same way", lambda: syncs({ours: old, half: b"MZ"})[:2] == settled("BOOTX64.EFI")
              and syncs({ours: old}, does_cp='echo MZ >"$2"; exit 1') == settled("BOOTX64.EFI"))
        check("  the only one there: its name is on the disk first", lambda: syncs({half: by_us[1]}, **only)[:2] == settled("BOOTX64.EFI"))
        check("  the names cannot be exchanged: said, shut, both whole", lambda: start(
            old, shut=1, left={half: new}, does_mv="exit 1"))
        # The second time that anything is put on the disk is after the exchange.
        check("  exchanged, and that does not reach the disk: said, shut, the one before stays", lambda: start(
            old, shut=1, left={ours: new, half: old}, does_mv=f'/bin/mv "$2" "{d}/x"; /bin/mv "$3" "$2"; /bin/mv "{d}/x" "$3"; '
            f'printf "#!/bin/sh\\nexit 1\\n" >"{tools}/sync"'))
        check("  stopped right after the exchange: the same", lambda: start(
            old, shut=1, left={ours: new, half: old}, does_mv=f'/bin/mv "$2" "{d}/x"; /bin/mv "$3" "$2"; /bin/mv "{d}/x" "$3"; '
            'kill -TERM $PPID; sleep 1'))
        check("  nothing to do: nothing is synced", lambda: syncs({ours: new}) == [])
        for name in ("HUP", "INT", "TERM"):
            check(f"  stopped while it copies (SIG{name}): shut", lambda name=name: (lambda r: (
                r[0], r[1][-1].split(",")[1], r[2][ours]) == (1, "ro", old))(shared({ours: old}, does_cp=f'kill -{name} $PPID; sleep 1')))
        check("  found open: shut", lambda: start(new, asks=("ro",), state="rw"))
        check("  an image with two loaders: neither", lambda: start(old, shut=1, asks=(), more={"systemd-bootia32.efi.signed": new}.items()))
        signed_anew = boot_loader("261.5", b"signed anew")
        check("  replace: whatever is there", lambda: all(start(x, left=anew, does="replace") for x in (signed_anew, b"MZ no word", None)))
        check("  replace: nothing where it is the same", lambda: start(new, asks=(), does="replace"))
        # What fsck.vfat 4.2 says, by its own words: rouge_signer has the rule
        # and all its cases.
        opens = "fsck.fat 4.2 (2021-01-31)\n"
        ends = "\n\nLeaving filesystem unchanged.\n/dev/x1: 13 files, 5/99 clusters"
        mark = (opens + "There are differences between boot sector and its backup.\nThis is mostly harmless. Differences: (offset:original/backup)\n"
                "  65:01/00\n  Not automatically fixing this.\nDirty bit is set. Fs was not properly unmounted and some data may be corrupt.\n"
                " Automatically removing dirty bit.")
        count = "Free cluster summary wrong (94 vs. really 93)\n  Auto-correcting."
        check("  opened with the mark of a partition that was not unmounted, and with a wrong count of what is free", lambda: all(
            start(old, left=anew, fsck=(1, x + ends)) for x in (mark, opens + count, f"{mark}\n{count}")))
        check("  and with a label that Windows wrote", lambda: start(old, left=anew, fsck=(1, (
            opens + "There is no label in boot sector, but there is volume label 'SYSTEM' stored in root directory\n"
            "  Auto-copying volume label from root directory to boot sector." + ends))))
        check("  not with what the look itself calls no error", lambda: start(old, shut=1, asks=(), fsck=(0, (
            opens + "There are differences between boot sector and its backup.\nThis is mostly harmless. Differences: "
            "(offset:original/backup)\n  24:20/3e\n  Not automatically fixing this.\n/dev/x1: 13 files, 5/99 clusters"))))
        broken = ("FATs differ but appear to be intact.\n  Using first FAT.", "Reclaimed 3 unused clusters (6144 bytes).",
                  "Orphaned long file name part \"notes\"\n  Auto-deleting.",
                  "/EFI/ROUGE/BOOTX64.EFI  and\n/EFI/ROUGE/BOOTX64.NEW\n  share clusters.\n  Truncating second to 0 bytes.",
                  "/EFI/Microsoft/Boot/BCD\n  Contains a free cluster (7). Assuming EOF.",
                  "There are differences between boot sector and its backup.\n  3:4d/00,65:01/00\n  Not automatically fixing this.")
        check("  anything else that is broken there: said, not opened, the loader stays", lambda: all(
            start(old, shut=1, asks=(), does=how, besides=more, fsck=(1, f"{first}{x}{ends}"))
            for x in broken for first in (opens, mark + "\n") for how, more in ((None, {}), ("replace", {}), (None, {half: b"MZ"}))))
        check("  the same where the look does not end, or fails", lambda: all(start(old, shut=1, asks=(), fsck=x) for x in (
            (1, mark), (1, ""), (2, opens + ends), (127, ""), (8, "said nothing that is known"), (1, f"{mark}{ends}{ends}"))))
        check("  not looked at where there is nothing to do", lambda: start(new, asks=(), fsck=(1, "broken")))
        check("  both names hold the same, and nothing is broken: one is left", lambda: all(shared(
            {ours: x, half: x}, y)[0::2] == (0, anew) for x, y in ((old, "update"), (signed_anew, "replace"))))
        check("  replace: said where no partition is in use", lambda: shared(anew, "replace", mounted=False)[:2] == (1, []))
        check("  close: shut where it is open", lambda: shared(anew, "close", state="rw")[:2] == (
            0, ["remount,ro,nosuid,nodev,noexec,noatime,nosymfollow"]))
        check("  close: nothing where it is not", lambda: shared(anew, "close")[:2] == (0, []))
        check("  close: nor where nothing is mounted, or not yet", lambda: shared(anew, "close", mounted=False)[:2] == (0, [])
              and shared(anew, "close", tells='echo "autofs rw,fd=1"')[:2] == (0, []))
        check("  close: said where that fails", lambda: shared(anew, "close", state="rw", fails="ro")[0] == 1)
        check("  close: said where it cannot be told", lambda: shared(anew, "close", tells="exit 1")[0] == 1)
        check("  no partition of its own: bootctl, as systemd's unit has it", lambda: shared(anew, mounted=False)[:2] == (
            0, ["bootctl --variables=no --graceful update"]))
        check("  one that is not mounted: said, and never bootctl", lambda: all(
            shared(anew, mounted=False, unit=x)[:2] == (1, []) for x in ("loaded", "error", "")))
        check("  one that cannot be mounted at the first look: said", lambda: shared({ours: old}, looks=2)[1] == []
              and shared({ours: old}, looks=2)[0] != 0)
        if shutil.which("flock"):
            # The second starts while the first copies, and finds its work done.
            both = (f'echo cp >>"{asked}"; [ -e "{d}/second" ] || {{ : >"{d}/second"; '
                    f'{{ /bin/sh "{script}"; : >"{d}/second-ended"; }} 9>&- & sleep 1; }}; exec /bin/cp "$@"')
            check("  two at once: one after the other", lambda: (lambda r: (r[0], r[1][:3], r[2]) == (
                0, [r[1][0], "cp", "remount,ro,nosuid,nodev,noexec,noatime,nosymfollow"], anew))(shared({ours: old}, does_cp=both)))
            # The next case writes these programs again: not while the second still starts one ("Text file busy").
            check("  and the second ends", lambda: any(os.path.exists(f"{d}/second-ended") or time.sleep(0.05) for _ in range(400)))

        # The installer's bootctl, called as bootc 1.17.6 does.
        by = os.path.join(os.path.dirname(script), "into-boot-bootctl")
        if not os.path.exists(by):
            by = "/usr/libexec/rouge/into-boot/bootctl"
        root, call = os.path.join(d, "root"), ("--esp-path", "/boot", "--no-variables", "--random-seed", "no")
        theirs = {fallback: windows, "EFI/Microsoft/Boot/bootmgfw.efi": windows}

        def keep(*args, has=None, again=False):
            """(status, what it kept), and nothing changes on the partition."""
            if not again:
                shutil.rmtree(os.path.join(d, "kept"), ignore_errors=True)
            tree(root, {**{f"usr/lib/systemd/boot/efi/{n}": x for n, x in (has or {
                "systemd-bootx64.efi.signed": new, "systemd-bootx64.efi": b"not signed"}).items()},
                        **{f"boot/{p}": x for p, x in theirs.items()}})
            rc, said, _ = shared({}, *args, by=by)
            return (rc, tree(os.path.join(d, "kept"))) if (said, tree(os.path.join(root, "boot"))) == ([], theirs) else None
        good, kept_ = ("install", "--root", root, *call), {"systemd-bootx64.efi": new}
        check("the installer's bootctl: keeps the signed loader, and writes nothing", lambda: keep(*good) == (0, kept_))
        check("  a second call is refused", lambda: keep(*good, again=True) == (1, kept_))
        check("  an image with none that is signed: its own", lambda: keep(*good, has={"systemd-bootx64.efi": new}) == (0, kept_))
        check("  one with the signed alone", lambda: keep(*good, has={"systemd-bootx64.efi.signed": new}) == (0, kept_))
        for has in ({"systemd-bootx64.efi": new, "systemd-bootia32.efi": new}, {"other": new},
                    {"systemd-bootx64.efi.signed": new, "systemd-bootia32.efi.signed": new}):
            check(f"  refused: {', '.join(has)}", lambda has=has: keep(*good, has=has) == (1, {}))
        for args in (("install", "--root", root, "--esp-path", "/boot"), ("install", "--root", root, *call, "--graceful"),
                     ("update", "--root", root, *call), ("install", "--root", root, "--esp-path", "/efi", *call[2:]), ("--version",), ()):
            check(f"  any other call is refused: {' '.join(args).replace(root, 'ROOT')}", lambda args=args: keep(*args) == (1, {}))


def self_test_check_partition(check):
    """The script that systemd's check of a partition goes through (T1619).
    Its file is only in the source tree."""
    import tempfile
    script = os.path.join(os.path.dirname(os.path.realpath(__file__)), "../presets/check-partition")
    if not os.path.exists(script):
        script = "/usr/libexec/rouge/check-partition"
    if not os.path.exists(script):
        return
    with tempfile.TemporaryDirectory() as d:
        # Two partitions, each by the name that systemd's generator uses.
        for n in "14":
            open(os.path.join(d, f"nvme0n1p{n}"), "w").close()
            os.symlink(f"nvme0n1p{n}", os.path.join(d, f"7-part{n}"))

        def run(device, what, by="generator.late", fails=0):
            """(status, whether systemd's check ran, for which partition). what:
            what the unit for /efi says, which the generator `by` made. fails:
            which name is not followed, the first asked for or the second."""
            asked, units, links = (os.path.join(d, n) for n in ("asked", "units", "links"))
            with open(links, "w"):
                pass
            # Linux' own follows a name whose last part is not there; a Mac's fails.
            last = "" if sys.platform == "linux" else '[ -e "$2" ] || exec echo "$2"; '
            with open(os.path.join(d, "readlink"), "w") as f:
                f.write(f'#!/bin/sh\necho >>"{links}"; [ $(wc -l <"{links}") != {fails} ] || exit 1; {last}'
                        f'exec {shutil.which("readlink")} "$@"\n')
            os.chmod(os.path.join(d, "readlink"), 0o755)
            with open(os.path.join(d, "fsck"), "w") as f:
                f.write(f'#!/bin/sh\necho "$*" >"{asked}"; exit 3\n')
            os.chmod(os.path.join(d, "fsck"), 0o755)
            # systemd is not asked: it may not answer in time.
            with open(os.path.join(d, "systemctl"), "w") as f:
                f.write("#!/bin/sh\nsleep 5\nexit 1\n")
            os.chmod(os.path.join(d, "systemctl"), 0o755)
            shutil.rmtree(units, ignore_errors=True)
            os.makedirs(os.path.join(units, by))
            if what is not None:
                with open(os.path.join(units, by, "efi.mount"), "w") as f:
                    f.write(f"# Made by a generator\n[Mount]\n{what}Where=/efi\nType=vfat\nOptions=ro\n")
            if os.path.exists(asked):
                os.unlink(asked)
            env = dict(os.environ, PATH=f"{d}:{os.environ['PATH']}", ROUGE_TEST_FSCK=os.path.join(d, "fsck"), ROUGE_TEST_UNITS=units)
            began = time.monotonic()
            rc = subprocess.run(["/bin/sh", script, device], env=env, check=False, stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL).returncode
            if time.monotonic() - began > 4:
                return "waited"
            if not os.path.exists(asked):
                return rc, None
            with open(asked) as f:
                return rc, f.read().strip()
        one, four, node = (os.path.join(d, n) for n in ("7-part1", "7-part4", "nvme0n1p1"))
        check("a partition's check: what is mounted at /efi is passed over, by either name", lambda: all(
            run(x, f"What={y}\n") == (0, None) for x in (one, node) for y in (one, node)))
        check("  whichever generator made its mount", lambda: all(
            run(one, f"What={one}\n", x) == (0, None) for x in ("generator.early", "generator", "generator.late")))
        check("  ours beside it is checked, and what the check says is the unit's end", lambda: run(four, f"What={one}\n") == (3, four))
        check("  the same where the other's name leads nowhere yet", lambda: run(four, f"What={d}/7-part9\n") == (3, four)
              and run(f"{d}/7-part9", f"What={d}/7-part9\n") == (0, None))
        check("  a name that cannot be followed: nothing is repaired", lambda: all(
            run(one, f"What={one}\n", fails=x) == (0, None) and run(four, f"What={one}\n", fails=x) == (0, None) for x in (1, 2)))
        check("  nothing is mounted at /efi: all are checked", lambda: run(one, None) == (3, one))
        check("  a mount that names nothing: nothing is repaired", lambda: all(run(x, y) == (0, None) for x in (one, four) for y in ("", "What=\n")))


def self_test_refusal(check):
    """An image the policy refuses (T1546). The words are those of bootc 1.17.6
    and skopeo 1.25.2; the update tests run the real ones."""
    opening = ("error: Switching: Composefs Switching: Checking if image r@sha256:ab is pulled: Getting container info: "
               "Opening image docker://r@sha256:ab: failed to invoke method OpenImage: ")
    reasons = ("A signature was required, but no signature exists",
               "cryptographic signature verification failed: invalid signature when validating ASN.1 encoded signature",
               "None of the signatures were accepted, reasons: cryptographic signature verification failed",
               'Signature for identity "10.0.2.2:5000/elsewhere:x" is not accepted',
               "Signature for digest sha256:ab does not match",
               "base64 decoding: illegal base64 data at input byte 0",
               "missing dev.cosignproject.cosign/signature annotation",
               f"parsing manifest r:sha256-{'a' * 64}.sig: invalid character 'o' in literal null",
               # A policy that asks for a certificate (T2294), as skopeo 1.25.2 gave them.
               "missing dev.sigstore.cosign/certificate annotation",
               "loading certificate chain: error during PEM decoding",
               "parsing leaf certificate: error during PEM decoding",
               "parsing leaf certificate: x509: malformed certificate",
               "no certificate found in signature certificate data",
               "unexpected multiple certificates present in signature certificate data",
               "veryfing leaf certificate failed: x509: certificate signed by unknown authority",
               "veryfing leaf certificate failed: x509: certificate has expired or is not yet valid: current time 2026",
               'Required email "gen-2@rouge-dev.invalid" not found (got ["gen-1@rouge-dev.invalid"])',
               "Unexpected subject hostname: x509: certificate is not valid for any names, but wanted to match a.invalid")

    def says(text):
        r, w = os.pipe()
        with os.fdopen(r, "rb") as pipe:
            said = Said(pipe)
            os.write(w, text.encode())
            os.close(w)
            said.drain()
            said.close()
        return refused(said)
    for reason in reasons:
        check(f"T1546: refused: {reason[:40]}", lambda r=reason: says(f"Pulling\n{opening}{r}\n"))
    words = reasons[0]
    check("T1546: any other error refuses nothing", lambda: not says("error: no space left on device\n"))
    check("T1546: the words outside an error line refuse nothing", lambda: not says(f"{words}\n"))
    registry = opening + "reading manifest x in r: manifest unknown: "
    check("T1546: a registry's words after the library's reason refuse nothing",
          lambda: not says(f"{registry}failed to invoke method OpenImage: {words}\n"))
    check("T1546: nor in an error line of their own", lambda: not says(f"{registry}x\n{opening}{words}\n"))
    check("T1546: nor after another call to the image proxy",
          lambda: not says(f"error: x: failed to invoke method GetBlob: Opening image docker://r: "
                           f"failed to invoke method OpenImage: {words}\n"))

    # The registry's TLS certificate and the network: said at the same place,
    # and no refusal.
    for other in ('pinging container registry r: Get "https://r/v2/": tls: failed to verify certificate: '
                  "x509: certificate signed by unknown authority",
                  'pinging container registry r: Get "https://r/v2/": tls: failed to verify certificate: '
                  "x509: certificate has expired or is not yet valid",
                  "reading manifest x in r: unauthorized: authentication required",
                  "loading registries configuration: open /etc/containers/x: permission denied",
                  "error loading PKI CA Roots certificates"):
        check(f"T2294: no refusal: {other[-45:]}", lambda r=other: not says(f"{opening}{r}\n"))
    def run(script, **more):
        got = []
        try:
            code = staged(["/bin/sh", "-c", script], checked=True, out=got.append, **more)
            return code, b"".join(got), None
        except Stop as e:
            return None, b"".join(got), (e.code, str(e))
    refusal = f"echo Pulling >&2; echo '{opening}{words}' >&2; exit 1"

    def with_journal(journal, script):
        global to_journal
        real, to_journal = to_journal, journal
        try:
            return run(script)
        finally:
            to_journal = real

    def refusal_run():
        kept = []
        _, got, stop = with_journal(kept.append, refusal)
        return stop == (NOT_OURS, NOT_OURS_TEXT) and got == b"" and words.encode() in kept[0]
    check("T1546: a refused pull is one sentence, exit 4, and the text for the journal", refusal_run)

    def broken(_):
        raise ValueError("embedded null character")
    check("T1546: a journal that cannot be written does not stop the refusal",
          lambda: with_journal(broken, refusal)[2] == (NOT_OURS, NOT_OURS_TEXT))
    check("T1546: a program ended by a signal refused nothing",
          lambda: run(f"echo '{opening}{words}' >&2; kill -KILL $$")[0] == -signal.SIGKILL)
    check("T1546: an error line longer than what is kept is still read",
          lambda: with_journal(lambda _: None, f"printf '%s' '{opening}None of the signatures were accepted' >&2; "
                               f"head -c {3 * SAID_MAX} /dev/zero >&2; exit 1")[2] == (NOT_OURS, NOT_OURS_TEXT))
    check("T1546: a pull that fails otherwise says what it said",
          lambda: run("echo 'error: disk' >&2; exit 1") == (1, b"error: disk\n", None))
    check("T1546: only the end of a long error output is kept",
          lambda: len(run(f"head -c {3 * SAID_MAX} /dev/zero >&2; exit 1")[1]) == SAID_MAX)
    check("T1546: nothing that a terminal acts on is shown",
          lambda: run("printf 'a\\033[31m\\000\\r\\302\\233\\342\\200\\256\\tb\\n' >&2; exit 1")[1]
          == b"a?[31m????\tb\n")

    def journal_lines():
        got = []

        def log(_, line):
            if "\0" in line:
                raise ValueError("embedded null character")
            got.append(line)
        real = syslog.openlog, syslog.syslog
        syslog.openlog, syslog.syslog = lambda *_: None, log
        try:
            to_journal(b"error: \0first\n" + b"x\n" * 1000 + b"last\n")
        finally:
            syslog.openlog, syslog.syslog = real
        return len(got) == JOURNAL_LINES and got[0] == "error: ?first" and got[-1] == "last"
    check("T1546: the journal gets a bounded number of clean lines, the error line among them", journal_lines)

    def held(script):
        t = time.monotonic()
        result = run(script)
        return result[0] == 1 and time.monotonic() - t < 60
    check("T1546: a program left behind that holds the pipe is not waited for",
          # It holds the pipe alone, not the output of whoever runs this test.
          lambda: held("sleep 120 >/dev/null & echo x >&2; exit 1"))
    check("T1546: nor one that goes on writing", lambda: held("yes >&2 & echo x >&2; exit 1"))

    def timed_out():
        _, got, stop = run("echo said >&2; exec sleep 30", limit=1)
        return stop[0] == 1 and "did not complete within" in stop[1] and got == b"said\n"
    check("T1546: at the time limit, what bootc had said is still written", timed_out)

    def timed_out_flood():
        t = time.monotonic()
        _, got, stop = run("exec yes >&2", limit=1)
        return "did not complete within" in stop[1] and len(got) <= SAID_MAX and time.monotonic() - t < 10
    check("T1546: the time limit holds against a program that writes without end", timed_out_flood)

    def stopped():
        _, got, stop = run("echo said >&2; kill -TERM $PPID; exec sleep 30")
        return stop[0] == 1 and "was stopped (SIGTERM)" in stop[1] and got == b"said\n"
    check("T1546: after a stop by signal, what bootc had said is still written", stopped)

    def late_stop(out):
        got = []
        before = signal.signal(signal.SIGTERM, lambda sig, _: got.append(sig))
        try:
            with contextlib.suppress(OSError):
                staged(["/bin/sh", "-c", "echo x >&2; exit 1"], checked=True, out=out)
            os.kill(os.getpid(), signal.SIGTERM)
        finally:
            after = signal.signal(signal.SIGTERM, before)
        return got, after

    check("T1546: a stop asked after the program ended reaches the caller",
          lambda: late_stop(lambda _: os.kill(os.getpid(), signal.SIGTERM))[0] == [signal.SIGTERM] * 2)

    def fails(_):
        raise OSError("closed")
    check("T1546: the caller's handlers are back when writing the text fails",
          lambda: late_stop(fails)[0] == [signal.SIGTERM])

    def refused_but_staged():
        """The real words of a refusal, from a program that left the version
        staged all the same: the exit is 4, and it is counted."""
        calls, names = [], ("record_staging", "stage_command", "to_journal", "bootc_status", "deployments",
                            "loader_counts", "count_entry", "remove_default")
        real = {n: globals()[n] for n in names}
        globals().update(record_staging=lambda *_: {}, stage_command=lambda *_: ["/bin/sh", "-c", refusal],
                         to_journal=lambda _: None, bootc_status=lambda: {},
                         deployments=lambda _: ({"staged": {"digest": "d", "files": "f"}}, None),
                         loader_counts=lambda: True, count_entry=lambda _, files: calls.append(files),
                         remove_default=lambda: None)

        class Records:
            def write(self, rec):
                pass
        c = {"record": {}, "dep": None, "digest": "d", "follow": "f", "form": "hand", "source": "s",
             "target": ["registry"], "records": Records(), "note": lambda _: None}
        code = None
        try:
            step_stage(c)
        except Stop as e:
            code = e.code
        finally:
            globals().update(real)
        return code, calls
    check("T1546: a refusal's words over a staged version: it is still counted",
          lambda: refused_but_staged() == (NOT_OURS, ["f"]))


def self_test_default_entry(check):
    """What starts by itself, on files: a bootctl that writes down what it is
    asked, and sets or removes the variable."""
    import tempfile
    import unittest.mock
    with tempfile.TemporaryDirectory() as d:
        asked, tool, entries = (os.path.join(d, n) for n in ("asked", "bootctl", "entries"))
        new, old = "bootc_rouge-2-1", "bootc_rouge-1-0"
        ours, before = f"{new}.conf", f"{old}.conf"
        short = {"P": PREFERRED, "D": DEFAULT, "O": ONESHOT, "S": SELECTED, "C": "LoaderBootCountPath",
                 "E": "LoaderEntries", "T": "LoaderConfigTimeout"}

        def after(step, marks, there=(), fails="none", back=None, stuck=False):
            """(what is set after step(), what bootctl was asked, how many
            warnings), with these variables and boot entries."""
            cut = "E" in marks and marks["E"] is None
            if cut:
                marks = {k: v for k, v in marks.items() if k != "E"}
            for n, name in short.items():
                path = os.path.join(d, f"{name}-{LOADER_GUID}")
                with contextlib.suppress(FileNotFoundError):
                    os.unlink(path)
                if n in marks:
                    with open(path, "wb") as f:
                        f.write(b"\x07\0\0\0" + (marks[n] + "\0").encode("utf-16-le"))
            if cut:
                with open(os.path.join(d, f"LoaderEntries-{LOADER_GUID}"), "wb") as f:
                    f.write(b"\x07\0\0\0" + ("ours\0" + WINDOWS).encode("utf-16-le"))
            shutil.rmtree(entries, ignore_errors=True)
            os.mkdir(entries)
            for name in there:
                version = name.split("-")[1]
                with open(os.path.join(entries, name), "w") as f:
                    f.write(f"title x\nversion {version}\nsort-key bootc-rouge-{int(name.split('-')[2][0]) ^ 1}\n"
                            f"uki /EFI/Linux/bootc/bootc_composefs-{version * 8}.efi\n")
            with contextlib.suppress(FileNotFoundError):
                os.unlink(os.path.join(d, "back"))
            if back:
                with open(os.path.join(d, "back"), "w") as f:
                    f.write(back * 8)
            open(asked, "w").close()
            with open(tool, "w") as f:
                f.write(f"""#!{sys.executable} -I
import os, sys
verb, entry = sys.argv[1:]
open({asked!r}, "a").write(f"{{verb}}={{entry}}\\n")
if verb in {fails!r}.split():
    sys.exit(1)
if "deaf-" + verb in {fails!r}.split():
    sys.exit(0)
path = os.path.join({d!r}, {{"set-oneshot": {ONESHOT!r}, "set-preferred": {PREFERRED!r}, "set-default": {DEFAULT!r},
                           "set-timeout": "LoaderConfigTimeout"}}[verb] + "-{LOADER_GUID}")
if entry:
    open(path, "wb").write(b"\\7\\0\\0\\0" + (entry + "\\0").encode("utf-16-le"))
else:
    os.unlink(path)
""")
            os.chmod(tool, 0o755)
            with open(os.path.join(d, "systemctl"), "w") as f:
                f.write(f'#!/bin/sh\necho "$1=$2" >>"{asked}"\n' + ("exit 1\n" if "systemctl" in fails else ""))
            os.chmod(os.path.join(d, "systemctl"), 0o755)
            was, path = {n: globals()[n] for n in ("EFIVARS", "GOING_BACK", "say", "ENTRIES", "make_writable", "VARIABLES_LOCK", "running_files")}, os.environ["PATH"]
            told = []

            def writable(path):
                if stuck:
                    raise OSError("it stays")
            globals().update(VARIABLES_LOCK=os.path.join(d, "lock"), EFIVARS=d, GOING_BACK=os.path.join(d, "back"), say=lambda level, text: told.append(text),
                             ENTRIES=entries, make_writable=writable, running_files=lambda: "1" * 8)
            os.environ["PATH"] = f"{d}:{path}"
            try:
                with contextlib.redirect_stdout(io.StringIO()) as said:
                    step()
                now = {n: x for n in ("O", "P", "D", "T") if (x := efivar(short[n])) is not None}
            finally:
                globals().update(was)
                os.environ["PATH"] = path
            with open(asked) as f:
                return now, f.read().split(), said.getvalue().count("warning") + len(told)

        def left(fails="none", **marks):
            return after(remove_default, marks, fails=fails)
        check("trial: nothing marked in the loader's list: nothing asked", lambda: left() == ({}, [], 0))
        check("trial: a version marked with d is no longer", lambda: left(P=ours) == ({}, ["set-preferred="], 0))
        check("trial: nor one marked with D", lambda: left(D=ours) == ({}, ["set-default="], 0))
        check("trial: nor both", lambda: left(P=ours, D=ours) == ({}, ["set-preferred=", "set-default="], 0))
        check("trial: a mark that cannot be removed is said, and the other goes",
              lambda: left(fails="set-preferred", P=ours, D=ours) == ({"P": ours}, ["set-preferred=", "set-default="], 1))
        check("trial: Windows chosen to start by itself stays", lambda: left(D=WINDOWS) == ({"D": WINDOWS}, [], 0)
              and left(D="Auto-Windows") == ({"D": "Auto-Windows"}, [], 0))
        check("  chosen with d: the same choice, where it leaves room for a trial",
              lambda: left(P=WINDOWS) == ({"D": WINDOWS}, ["set-default=auto-windows", "set-preferred="], 0))
        check("  that cannot be written: said, and the choice stays",
              lambda: left(fails="set-default", P=WINDOWS) == ({"P": WINDOWS}, ["set-default=auto-windows"], 1))
        check("  a name that goes before it stays: what is on trial is not overtaken",
              lambda: left(P=ours, D=WINDOWS) == ({"P": ours, "D": WINDOWS}, [], 0))
        check("  whether Windows stays cannot be told: nothing is taken away",
              lambda: after(lambda: (globals().update(ENTRIES=os.path.join(d, "none")), remove_default()),
                            {"P": ours, "D": WINDOWS}) == ({"P": ours, "D": WINDOWS}, [], 1))

        second = WINDOWS + "-0123abcd"
        check("  a second Windows stays too, and keeps its name where it is put back",
              lambda: left(D=second) == ({"D": second}, [], 0)
              and left(P=second) == ({"D": second}, [f"set-default={second}", "set-preferred="], 0)
              and left(D=WINDOWS + "-old") == ({}, ["set-default="], 0))

        def started(there, fails="none", counted=True, **marks):
            return after(lambda: boot_start(entries, lambda: "1" * 8), {"S": ours, **({"C": "x"} if counted else {}), **marks},
                         there, fails)
        check("start: on trial where Windows starts by itself: the next try is ours",
              lambda: started([f"{new}+2-1.conf", before], D=WINDOWS) == ({"P": ours, "D": WINDOWS}, [f"set-preferred={ours}"], 0))
        check("  already said: nothing asked",
              lambda: started([f"{new}+1-2.conf", before], D=WINDOWS, P=ours) == ({"P": ours, "D": WINDOWS}, [], 0))
        check("  Windows chosen with d", lambda: started([f"{new}+2-1.conf"], P=WINDOWS)[0] == {"P": ours, "D": WINDOWS})
        check("  the loader did not write this try down: Windows",
              lambda: started([f"{new}+3.conf", before], D=WINDOWS, P=ours)[0] == {"D": WINDOWS})
        check("  the entry of this start is not there: what is there stays",
              lambda: started([f"{old}+2-1.conf"], D=WINDOWS, P=ours) == ({"P": ours, "D": WINDOWS}, [], 1))

        def shut(name):
            """An entry that is there and cannot be read, for this check."""
            real = open

            def refusing(path, *a, **kw):
                if os.path.basename(str(path)) == name:
                    raise OSError("unreadable")
                return real(path, *a, **kw)
            return unittest.mock.patch("builtins.open", refusing)

        def with_shut(step, name, **marks):
            def both():
                with shut(name):
                    step()
            return after(both, marks, [f"{new}+2-1.conf", before])[:2]
        check("  an entry cannot be read, at a start: what is there stays", lambda: with_shut(
            lambda: boot_start(entries), f"{new}+2-1.conf", S=before, D=WINDOWS, P=ours) == ({"P": ours, "D": WINDOWS}, []))
        check("  a start of the version before, the new one still to be tried: it stays first",
              lambda: after(lambda: boot_start(entries, lambda: "1" * 8), {"S": before, "D": WINDOWS},
                            [f"{new}+3.conf", before])[0] == {"P": ours, "D": WINDOWS})
        check("  not on trial: Windows", lambda: started([ours, before], counted=False, D=WINDOWS) == ({"D": WINDOWS}, [], 0)
              and started([f"{new}+0-3.conf", before], counted=False, D=WINDOWS, P=ours)[0] == {"D": WINDOWS})
        check("  Windows is not chosen: nothing asked", lambda: started([f"{new}+2-1.conf"]) == ({}, [], 0)
              and started([f"{new}+2-1.conf"], P=before, D=ours) == ({"P": before, "D": ours}, [], 0))
        check("  it cannot be written: said", lambda: started([f"{new}+2-1.conf"], fails="set-preferred", D=WINDOWS) == (
            {"D": WINDOWS}, [f"set-preferred={ours}"], 1))
        check("  the last try: Windows", lambda: started([f"{new}+0-3.conf", before], D=WINDOWS, P=ours)[0] == {"D": WINDOWS})
        check("  the partition cannot be read: said, and what is there stays", lambda: after(
            lambda: boot_start(os.path.join(d, "none")), {"S": ours, "C": "x", "D": WINDOWS, "P": ours}) == ({"P": ours, "D": WINDOWS}, [], 1))
        check("  a version of ours chosen with d since: that is the choice, not Windows",
              lambda: started([ours, before], counted=False, D=WINDOWS, P=before) == ({"P": before}, ["set-default="], 0)
              and started([ours, before], counted=False, D=WINDOWS, P=ours)[0] == {"P": ours})
        check("  that cannot be written: said, nothing changed", lambda: started(
            [ours, before], fails="set-default", counted=False, D=WINDOWS, P=before) == ({"P": before, "D": WINDOWS}, ["set-default="], 1))
        check("  the next update goes first all the same", lambda: after(remove_default, {"D": WINDOWS, "P": before}, [ours, before])[0] == {})

        def good(fails="none", stuck=False, **marks):
            """The same after a start that is marked good, and the entries then."""
            def step():
                was = globals()["boot_path"]
                globals()["boot_path"] = lambda: d
                try:
                    boot_good(sync=lambda fd: None)
                except Stop:
                    print("warning: stopped")
                finally:
                    globals()["boot_path"] = was
            return (*after(step, {"C": f"\\entries\\{new}+2-1.conf", **marks}, [f"{new}+2-1.conf"], fails, stuck=stuck), os.listdir(entries))
        check("good: the name goes, then the counter", lambda: good(D=WINDOWS, P=ours) == ({"D": WINDOWS}, ["set-preferred="], 0, [ours]))
        check("  bootctl cannot remove it: its file goes", lambda: good("set-preferred", D=WINDOWS, P=ours) == (
            {"D": WINDOWS}, ["set-preferred="], 1, [ours]))
        check("  nor that: said, and the version stays on trial", lambda: good("set-preferred", True, D=WINDOWS, P=ours) == (
            {"P": ours, "D": WINDOWS}, ["set-preferred="], 2, [f"{new}+2-1.conf"]))
        check("  Windows chosen with d, and that cannot be moved: it stays, and the version is good", lambda: good(
            "set-default", True, P=WINDOWS) == ({"P": WINDOWS}, ["set-default=auto-windows"], 1, [ours]))

        def ended(there, again=True, back=None, runs="1", **marks):
            return after(lambda: boot_restart(entries, lambda: again, lambda: runs * 8), marks, there, back=back)[:2]
        waits = [f"{new}+3.conf", before]
        check("restart: for an update, where Windows starts by itself: the new version first",
              lambda: ended(waits, D=WINDOWS) == ({"P": ours, "D": WINDOWS}, [f"set-preferred={ours}"]))
        check("  switched off: Windows, also after an earlier try", lambda: ended(waits, again=False, D=WINDOWS) == ({"D": WINDOWS}, [])
              and ended([f"{new}+2-1.conf", before], again=False, D=WINDOWS, P=ours)[0] == {"D": WINDOWS})
        check("  one that runs and was not good yet: again", lambda: ended(
            [f"{new}+2-1.conf", before], runs="2", C="x", D=WINDOWS)[0] == {"P": ours, "D": WINDOWS})
        check("  the same, and the loader did not count this start: Windows", lambda: ended(
            [f"{new}+3.conf", before], runs="2", D=WINDOWS, P=ours)[0] == {"D": WINDOWS})
        check("  nothing waits: Windows", lambda: ended([ours, before], D=WINDOWS) == ({"D": WINDOWS}, []))
        check("  given up after three tries: Windows", lambda: ended([f"{new}+0-3.conf", before], D=WINDOWS) == ({"D": WINDOWS}, []))
        check("  something asked for once stands", lambda: ended(waits, D=WINDOWS, O=WINDOWS)[0] == {"D": WINDOWS, "O": WINDOWS}
              and ended([f"{new}+2-1.conf", before], D=WINDOWS, P=ours, O=WINDOWS)[0] == {"D": WINDOWS, "O": WINDOWS})
        check("  switched off, and an entry cannot be read: what is there stays", lambda: with_shut(
            lambda: boot_restart(entries, lambda: False, lambda: "1" * 8), f"{new}+2-1.conf", D=WINDOWS, P=ours)
            == ({"P": ours, "D": WINDOWS}, []))
        check("  an entry cannot be read, at the end: what is there stays", lambda: with_shut(
            lambda: boot_restart(entries, lambda: True, lambda: "1" * 8), f"{new}+2-1.conf", D=WINDOWS, P=ours)
            == ({"P": ours, "D": WINDOWS}, []))
        check("  Windows is not chosen: nothing asked", lambda: ended(waits) == ({}, []) and ended([before, ours], back="1") == ({}, []))
        # After bootc's rollback the version gone back to has the first name.
        turned = ["bootc_rouge-1-1.conf", "bootc_rouge-2-0.conf"]
        check("  to go back: once", lambda: ended(turned, back="1", D=WINDOWS) == (
            {"D": WINDOWS, "O": "bootc_rouge-1-1.conf"}, ["set-oneshot=bootc_rouge-1-1.conf"]))
        check("  the same switched off, or called off since: Windows",
              lambda: ended(turned, again=False, back="1", D=WINDOWS)[0] == {"D": WINDOWS}
              and ended([ours, before], back="1", D=WINDOWS)[0] == {"D": WINDOWS})
        check("  no entry can be read: what is there stays",
              lambda: ended([], D=WINDOWS, P=ours)[0] == {"P": ours, "D": WINDOWS})

        # What a person chooses in Settings (rouge-start-choice@.service).
        other = WINDOWS + "-0123abcd"
        listed = "\0".join((ours, WINDOWS.title(), other, "auto-reboot-to-firmware-setup"))
        out, disks = os.path.join(d, "out"), os.path.join(d, "disks")
        os.mkdir(out)
        os.mkdir(disks)
        open(os.path.join(disks, "0123abcd-1111-2222-3333-444444444444"), "w").close()
        got = {}

        def unreadable(step):
            real = globals()["chosen_windows"]

            def refusing(folder=None):
                raise OSError("unreadable")
            globals()["chosen_windows"] = refusing
            try:
                step()
            except OSError:
                return True
            finally:
                globals()["chosen_windows"] = real
            return False

        def choose(word, there=(), fails="none", disk=True, **marks):
            def step():
                real = globals()["disk_there"]
                globals()["disk_there"] = lambda e: real(e, disks if disk else os.path.join(d, "none"))
                try:
                    got["code"] = start_choice(word, out)
                finally:
                    globals()["disk_there"] = real
                with open(os.path.join(out, "state.json")) as f:
                    got["state"] = json.load(f)
            got.clear()
            now, was_asked, _ = after(step, {"E": listed, "S": ours, **marks}, there, fails)
            return got["code"], now, was_asked
        unit = "rouge-boot-restart.service"
        armed = ["start=" + unit, "is-active=--quiet"]
        trying = [f"{new}+3.conf", before]
        check("choose: Windows", lambda: choose("default-auto-windows", [ours, before]) == (
            0, {"D": WINDOWS}, ["set-default=auto-windows", *armed])
            and got["state"] == {"windows": [WINDOWS, other], "default": WINDOWS, "seconds": 5, "partition": ""})
        check("  a version waits for its trial: it is named first, then Windows", lambda: choose(
            "default-auto-windows", trying) == (0, {"P": ours, "D": WINDOWS},
                                                [f"set-preferred={ours}", "set-default=auto-windows", *armed]))
        check("  a name of ours left from before is taken off first", lambda: choose(
            "default-auto-windows", [ours, before], P=before) == (
            0, {"D": WINDOWS}, ["set-preferred=", "set-default=auto-windows", *armed]))
        check("  no boot entry can be read: nothing is written", lambda: choose("default-auto-windows") == (1, {}, []))
        check("  the unit that puts an update first does not start: Windows is not left chosen", lambda: choose(
            "default-auto-windows", trying, fails="systemctl")[:2] == (1, {}))
        check("  nor where the trial's name cannot be written", lambda: choose(
            "default-auto-windows", trying, fails="set-preferred")[:2] == (1, {}))
        check("  it cannot be written: failed, and what holds is left there", lambda: choose(
            "default-auto-windows", [ours, before], fails="set-default")[:2] == (1, {}) and got["state"]["default"] is None)
        check("  the other Windows stays chosen where the new one fails", lambda: choose(
            "default-auto-windows", trying, fails="systemctl", D=other)[:2] == (1, {"P": ours, "D": other}))
        check("  a Windows on another disk", lambda: choose(f"default-{other}", [ours])[:2] == (0, {"D": other}))
        check("  that disk has gone: nothing is asked", lambda: choose(f"default-{other}", disk=False) == (DISK_GONE, {}, []))
        check("  an id the loader does not list: nothing is asked", lambda: choose("default-auto-windows-ffffffff") == (
            NOT_LISTED, {}, []) and choose("default-auto-windows", E=ours) == (NOT_LISTED, {}, []))
        check("  a list cut in an entry: that entry is not one", lambda: choose(
            f"default-{WINDOWS}", E=None) == (NOT_LISTED, {}, []) and got["state"]["windows"] == [])
        check("  a write that is taken and not kept: failed", lambda: choose(
            "default-auto-windows", [ours, before], fails="deaf-set-default")[:2] == (1, {})
            and choose("default-ours", fails="deaf-set-default", D=other)[:2] == (1, {"D": other}))
        check("  ours: the choice goes first, then the name", lambda: choose("default-ours", P=WINDOWS, D=other) == (
            0, {}, ["set-default=", "set-preferred="]))
        check("  ours, a name that stays: failed", lambda: choose("default-ours", fails="set-preferred", P=before, D=ours)[:2] == (
            1, {"P": before}))
        check("  ours, a choice that stays: failed, and the name is left too", lambda: choose(
            "default-ours", fails="set-default", P=ours, D=before)[:2] == (1, {"P": ours, "D": before}))
        check("  ours, also where the chosen Windows is not there", lambda: choose("default-ours", D=other, E=ours)[:2] == (0, {}))
        check("seconds", lambda: choose("seconds-3") == (0, {"T": "3"}, ["set-timeout=3"]) and got["state"]["seconds"] == 3)
        check("  that cannot be written: failed", lambda: choose("seconds-3", fails="set-timeout", T="7")[:2] == (1, {"T": "7"})
              and got["state"]["seconds"] == 7)
        check("  no Windows: nothing is asked", lambda: choose("seconds-3", E=ours) == (NOT_LISTED, {}, []))
        check("  nor one whose disk is there", lambda: choose("seconds-3", E=other, disk=False) == (NOT_LISTED, {}, []))
        check("look: writes nothing", lambda: choose("look", D=WINDOWS, P=before) == (0, {"P": before, "D": WINDOWS}, []))
        check("  what cannot be read is not left to be read", lambda: (
            choose("look"), unreadable(lambda: choose("look", D=WINDOWS, P=before)))[1]
            and not os.path.exists(os.path.join(out, "state.json")))
        check("  the list's own times", lambda: [(choose("look", T=t), got["state"]["seconds"])[1] for t in
                                              ("menu-force", "menu-hidden", "0", "90")] == [0, 5, 5, 90])
        check("  only the fixed words are taken", lambda: all(parse_args(["start-choice", w]) is None for w in (
            "seconds-0", "seconds-61", "default-bootc_rouge-1-0.conf", "default-auto-windows-zz", "look ", "default-"))
            and parse_args(["start-choice", f"default-{other}"]) == ("start-choice", f"default-{other}"))

        def locked(step):
            """Whether `step` holds the variables' lock when it reads one."""
            seen = []

            def reading(name, efivars=None):
                fd = os.open(os.path.join(d, "lock"), os.O_RDWR | os.O_CREAT, 0o600)
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    seen.append(False)
                except BlockingIOError:
                    seen.append(True)
                finally:
                    os.close(fd)
                return None

            def both():
                real = globals()["efivar"]
                globals()["efivar"] = reading
                try:
                    with contextlib.suppress(Stop):
                        step()
                finally:
                    globals()["efivar"] = real
            after(both, {}, [ours])
            return bool(seen) and all(seen)
        check("lock: every caller that writes holds it", lambda: all(locked(f) for f in (
            lambda: boot_start(entries), lambda: boot_restart(entries, lambda: True), remove_default, boot_good)))

        # The order of writes: the power goes after each write, and each
        # reading fails once. A small model of the loader says who starts then.
        def starts(marks, there):
            """"Windows", or the version that the loader starts."""
            left = {n.split("+")[0].removesuffix(".conf"): None if "+" not in n else int(n.split("+")[1].split("-")[0].split(".")[0])
                    for n in there}

            def holds(name):
                return name.startswith(WINDOWS) or name.removesuffix(".conf") in left
            if "P" in marks and holds(marks["P"]) and left.get(marks["P"].removesuffix(".conf")) != 0:
                return marks["P"]
            if "D" in marks and holds(marks["D"]):
                return marks["D"]
            return max(left, key=lambda n: (left[n] != 0, n)) + ".conf"

        def cuts(step_, there, **marks):
            """Whether after every write, and with every reading failing once,
            a version that waits for its trial starts, or did not before."""
            trial = next((n.split("+")[0] + ".conf" for n in there if "+" in n), None)
            states, reads = [], [0]
            real_mark, real_read = globals()["mark"], globals()["efivar"]

            def now():
                return {k: x for k, v in (("P", PREFERRED), ("D", DEFAULT)) if (x := real_read(v)) is not None}

            def run(fail):
                reads[0] = 0

                def marking(name, entry):
                    real_mark(name, entry)
                    states.append(now())

                def reading(name, efivars=None):
                    reads[0] += 1
                    if reads[0] == fail:
                        raise OSError("unreadable")
                    return real_read(name, efivars)

                def step():
                    nonlocal real_read
                    real_read = globals()["efivar"]
                    globals().update(mark=marking, efivar=reading)
                    try:
                        with contextlib.suppress(OSError):
                            step_()
                    finally:
                        globals().update(mark=real_mark, efivar=real_read)
                    states.append(now())
                after(step, {"E": listed, "S": before, **marks}, there)
            run(0)
            total = reads[0]
            for n in range(1, total + 1):
                run(n)
            # From a state where the trial goes first, or through a choice.
            return total > 0 and (trial is None or all(starts(m, there) == trial for m in states))
        stories = [(w, t, m) for w in ("default-auto-windows", f"default-{other}", "default-ours")
                   for t in (trying, [ours, before], [f"{new}+1-2.conf", before])
                   for m in ({}, {"D": WINDOWS}, {"D": WINDOWS, "P": ours}, {"D": other, "P": ours})
                   # Not from a state where Windows already goes before the trial.
                   if not (t != [ours, before] and m == {"D": WINDOWS})]
        check(f"cuts: {len(stories)} stories, after every write and every failed reading the trial still goes first",
              lambda: all(cuts(lambda: start_choice(w, out), t, **m) for w, t, m in stories))
        # The same for what runs at a start, at a restart and after staging,
        # from a state where the trial goes first. A switch-off and a start
        # asked for once are not among them: there the person's choice starts.
        steps = [lambda: boot_start(entries), lambda: boot_restart(entries, lambda: True), remove_default]
        check("cuts: a start, a restart of ours and a staging keep the trial first too", lambda: all(
            cuts(f, trying, D=WINDOWS, P=ours) for f in steps))


def self_test_signals(check):
    got = []
    old = signal.signal(signal.SIGTERM, lambda sig, _: got.append("given"))
    try:
        with signals_put_off():
            os.kill(os.getpid(), signal.SIGTERM)
            time.sleep(0.05)
            got.append("still in the block")
        time.sleep(0.05)
    finally:
        signal.signal(signal.SIGTERM, old)
    check("trial: a stop waits until the block has ended", lambda: got == ["still in the block", "given"])


def self_test_deadline(check):
    """The deadline's shell script, with a made-up mount table and a stand-in
    for systemctl."""
    import tempfile
    script = os.path.join(os.path.dirname(os.path.realpath(__file__)), "rouge-boot-deadline")
    if not os.path.exists(script):
        script = "/usr/libexec/rouge/boot-deadline"
    with tempfile.TemporaryDirectory() as d:
        fake, log, mounts, kmsg = (os.path.join(d, n) for n in ("systemctl", "log", "mountinfo", "kmsg"))
        with open(fake, "w") as f:
            f.write('#!/bin/sh\necho "$*" >> "$FAKE_LOG"\ncase "$1" in\n'
                    'is-active) [ "$FAKE_ACTIVE" = hang ] && exec sleep 120; exit "$FAKE_ACTIVE" ;;\n*) [ "$3" = --force ] && exit 0; exit "$FAKE_REBOOT" ;;\nesac\n')
        os.chmod(fake, 0o755)

        def run(counted=True, points=("/", "/home"), active=3, reboot=0, limit=20):
            var = os.path.join(d, f"LoaderBootCountPath-{LOADER_GUID}")
            if counted:
                open(var, "w").close()
            elif os.path.exists(var):
                os.unlink(var)
            with open(mounts, "w") as f:
                f.writelines(f"20 1 0:1 / {p} rw - btrfs /dev/x rw\n" for p in points)
            if os.path.exists(log):
                os.unlink(log)
            env = dict(os.environ, ROUGE_TEST_EFIVARS=d, ROUGE_TEST_MOUNTINFO=mounts, ROUGE_TEST_SYSTEMCTL=fake,
                       ROUGE_TEST_KMSG=kmsg, ROUGE_TEST_LIMIT=str(limit), FAKE_LOG=log, FAKE_ACTIVE=str(active), FAKE_REBOOT=str(reboot))
            subprocess.run(["/bin/sh", script], env=env, stdout=subprocess.DEVNULL, check=False)
            if not os.path.exists(log):
                return []
            with open(log) as f:
                return [x for x in f.read().splitlines() if x.startswith("reboot")]
        check("deadline: a start that is not counted is left alone", lambda: run(counted=False) == [])
        check("deadline: a counted start that is not good is restarted", lambda: run() == ["reboot --force"])
        check("deadline: with a person signed in it is not",
              lambda: run(points=("/", "/home", "/home/someone")) == [])
        check("deadline: a mount deeper in a folder, or elsewhere, is no sign-in",
              lambda: run(points=("/home/a/b", "/homes/a", "/var/home")) == ["reboot --force"])
        check("deadline: after the check has passed it is not", lambda: run(active=0) == [])
        t0 = time.monotonic()
        check("deadline: systemctl not answering does not hold the restart",
              # In one second a loaded machine may not answer the restart either: then it is forced harder.
              lambda: run(active="hang", limit=1) != [] and time.monotonic() - t0 < 60)
        check("deadline: a restart that fails is forced harder",
              lambda: run(reboot=1) == ["reboot --force", "reboot --force --force"])


def self_test_t325(check, stops):
    """Versions (D194, task T325): what a person reads, the labels read from
    the update's config, and a later version with the same files."""
    A, B, C = ("sha256:" + ch * 64 for ch in "abc")
    FA, FB = "a" * 128, "b" * 128
    check("T325: the version helper is the one beside this command", lambda: rouge_version.parse("1.20261222.5") == (20261222, 5))
    check("T325 label: a version and the start of its digest",
          lambda: label({"digest": A, "version": "1.20261222.2787"}) == f"1.20261222.2787 ({A[:19]}…)")
    check("T325 label: the 0.1 of the images before versions reads as unversioned",
          lambda: label({"digest": A, "version": "0.1"}) == f"unversioned ({A[:19]}…)")
    check("T325 label: no label at all reads as unversioned", lambda: label({"digest": A, "version": None}).startswith("unversioned ("))
    check("T325 label: nothing known", lambda: label(None) == "an unknown version")
    check("T325 label: a digest given beside", lambda: label(None, B) == f"unversioned ({B[:19]}…)")

    def cfg(labels):
        return json.dumps({"architecture": "arm64", "config": {"Labels": labels}}).encode()
    raw = cfg({"containers.bootc": "1", "org.opencontainers.image.version": "1.20261222.2787", FILES_LABEL: FA})
    check("T325 labels: the version and the files from the config",
          lambda: image_labels(raw, sha256(raw)) == ("1.20261222.2787", FA))
    check("T325 labels: a config that is not the one the manifest names is refused",
          lambda: raises_any(lambda: image_labels(raw, A)))
    check("T325 labels: files of another form are not used",
          lambda: image_labels(cfg({FILES_LABEL: "z" * 128}), sha256(cfg({FILES_LABEL: "z" * 128})))[1] is None)
    check("T325 labels: no labels", lambda: image_labels(cfg(None), sha256(cfg(None))) == (None, None))
    check("T325 labels: a version with control characters is cleaned",
          lambda: image_labels(cfg({"org.opencontainers.image.version": "1.2\x1b[2J"}),
                               sha256(cfg({"org.opencontainers.image.version": "1.2\x1b[2J"})))[0] == "1.2[2J")
    st = {"status": {"booted": {"image": {"imageDigest": A, "version": "1.20261222.1", "image": {"image": "r/x:y"}},
                                "composefs": {"verity": FA}},
                     "rollback": {"image": {"imageDigest": B}, "composefs": {"verity": "x"}}}}
    check("T325 deployments: the files of each (bootc's verity)", lambda: deployments(st)[0]["running"]["files"] == FA)
    check("T325 deployments: a verity of another form is none", lambda: deployments(st)[0]["kept"]["files"] is None)
    check("T325 deployments: status --json is unchanged by it",
          lambda: "files" not in status_view(deployments(st)[0], False, None, None, "r/x:y", False)["running"])

    def v(d, files=None, version=None):
        return None if d is None else {"digest": d, "image": "r/x:y", "version": version, "timestamp": None, "files": files}
    new = {"digest": C, "version": "1.20261222.9", "files": FA}
    on = {"running": v(A, FA, "1.20261222.1"), "staged": None, "kept": v(B, FB, "1.20261221.1")}
    for form in ("hand", "auto"):
        check(f"T325 same files ({form}): a later version with the files of the one that runs: nothing to do, exit 0",
              lambda form=form: (decide(form, {C}, on, None, True, new) or (None,))[0] == 0)
        check(f"T325 same files ({form}): ... by another name too (bootc would refuse it)",
              lambda form=form: (decide(form, {C}, on, None, False, new) or (None,))[0] == 0)
    check("T325 same files: ... said with both numbers",
          lambda: "1.20261222.9" in decide("hand", {C}, on, None, True, new)[1]
          and "1.20261222.1" in decide("hand", {C}, on, None, True, new)[1]
          and "nothing to update" in decide("hand", {C}, on, None, True, new)[1])
    check("T325 same files: ... --auto in one line", lambda: "\n" not in decide("auto", {C}, on, None, True, new)[1])
    staged = dict(on, staged=v(B, FB, "1.20261222.5"), kept=None)
    check("T325 same files: the files of the version staged: nothing to do",
          lambda: "has staged" in decide("hand", {C}, staged, None, True, dict(new, files=FB))[1])
    check("T325 same files: the files of the version kept: not staged, back starts it",
          lambda: "rouge-update back" in decide("hand", {C}, on, None, True, dict(new, files=FB))[1]
          and decide("auto", {C}, on, None, True, dict(new, files=FB))[0] == 0)
    aside = {"digest": B, "image": "r/x:y", "version": "1.20261221.1", "since": "2026-12-21T03:46:00Z", "went_back_to": A,
             "how": "back", "reason": None, "login_uid": None}
    check("T325 same files: the files of the version set aside: said as set aside (D185 rule 1)",
          lambda: "went back from this version" in decide("hand", {C}, on, aside, True, dict(new, files=FB))[1])
    check("T325 same files: other files: staged", lambda: decide("hand", {C}, on, None, True, dict(new, files="c" * 128)) is None)
    check("T325 same files: no files label (an image from before): staged as before",
          lambda: decide("hand", {C}, on, None, True, dict(new, files=None)) is None)
    check("T325 same files: a deployment with no verity matches nothing",
          lambda: decide("hand", {C}, dict(on, running=v(A)), None, True, dict(new, files=None)) is None)
    check("T325: nothing new says the number", lambda: "1.20261222.1" in decide("hand", {A}, on, None, True)[1])

    # step 1 reads the labels; when they cannot be read the update goes on.
    man = json.dumps({"config": {"digest": sha256(raw), "size": len(raw)}, "layers": [{"size": 10}]}).encode()
    reads = {"docker://r.example/os:latest": man}
    asked = []

    def rc(ref):
        asked.append(ref)
        return raw
    c = {"target": ("registry", "r.example/os:latest"), "arch": "arm64", "read": reads.__getitem__, "read_config": rc}
    step_target(c)
    check("T325 target: its version and files", lambda: c["new"] == {"digest": sha256(man), "version": "1.20261222.2787", "files": FA,
                                                                  "read": True, "steps": None, "variant": None,
                                                                  "signer": None, "architecture": "arm64"})
    check("T325 target: the config read by the manifest's digest", lambda: asked == [f"docker://r.example/os@{sha256(man)}"])

    def failing(ref):
        raise Stop(1, "unreachable")
    c2 = dict(c, read_config=failing)
    step_target(c2)
    # Stage B of T265: "read" false, so that decide does not take an unread
    # label for an image from before versions (by_order).
    check("T325 target: labels that cannot be read: the update goes on to decide, its version not read",
          lambda: c2["new"] == {"digest": sha256(man), "version": None, "files": None, "read": False} and c2["layers"] == 10)
    c3 = dict(c, read_config=lambda ref: b"not json")
    step_target(c3)
    check("T325 target: a config that is not the one named: goes on, unversioned", lambda: c3["new"]["files"] is None)


def raises_any(f):
    try:
        f()
    except Exception:  # noqa: BLE001
        return True
    return False


def self_test_t265(check, stops):
    """After going back (T265, D185): the record, the notice, and what each
    form does in each state; then the paths a person can take, against a
    model of bootc's deployments as its source has them (1.17.6: staging
    writes the new entry and the booted one; finalize drops the other;
    rollback drops a staged update and swaps the two entries, twice
    reverts). Each check here was first seen failing (T265's log)."""
    import tempfile
    A, B, C, D = ("sha256:" + ch * 64 for ch in "abcd")
    T0 = "2026-12-21T03:46:00Z"

    def v(d, version=None):
        return None if d is None else {"digest": d, "image": "r.example/os:latest", "version": version, "timestamp": None}

    def dep(r, s=None, k=None):
        return {"running": v(r), "staged": v(s), "kept": v(k)}

    def aside(d, to=A, how="back"):
        return {"digest": d, "image": "r.example/os:latest", "version": None, "since": T0, "went_back_to": to,
                "how": how, "reason": None, "login_uid": None}

    def rec(x=None, lu=None, history=()):
        return {"schema": SCHEMA, "set_aside": x, "last_update": lu, "history": list(history)}

    def lu(d, over):
        return {"digest": d, "over": over, "image": "r.example/os:latest", "at": T0, "by": "update"}
    def raises_value(f, kinds=(ValueError,)):
        try:
            f()
        except kinds:
            return True
        return False

    # -- what each form does, state by state (D185) --
    # running / staged / kept / set aside / what the name gives.
    hand = lambda names, d, x: decide("hand", names, d, x, True)  # noqa: E731
    auto = lambda names, d, x: decide("auto", names, d, x, True)  # noqa: E731
    gone_back = dep(A, k=B)
    check("T265 table: after going back, the name gives the version set aside: by hand nothing is staged",
          lambda: hand({B}, gone_back, aside(B)) is not None and hand({B}, gone_back, aside(B))[0] == 0)
    check("T265 table: ... it says when this computer went back from it, and how to install it anyway",
          lambda: "went back from this version" in hand({B}, gone_back, aside(B))[1]
          and "on 2026-12-21 at 03:46 UTC" in hand({B}, gone_back, aside(B))[1]
          and "rouge-update --again" in hand({B}, gone_back, aside(B))[1])
    check("T265 table: ... and asks nothing and names no updater command",
          lambda: "?" not in hand({B}, gone_back, aside(B))[1] and "bootc" not in hand({B}, gone_back, aside(B))[1])
    check("T265 table: ... --auto skips it with one line, exit 0",
          lambda: auto({B}, gone_back, aside(B))[0] == 0 and "\n" not in auto({B}, gone_back, aside(B))[1]
          and "set aside" in auto({B}, gone_back, aside(B))[1])
    check("T265 table: a version set aside is skipped by its index's digest too",
          lambda: auto({D, B}, gone_back, aside(B)) is not None)
    check("T265 table: set aside and no longer on the disk: still not taken by --auto",
          lambda: auto({B}, dep(C, k=A), aside(B)) is not None and hand({B}, dep(C, k=A), aside(B))[0] == 0)
    check("T265 table: a later version is staged, by hand and by --auto",
          lambda: hand({C}, gone_back, aside(B)) is None and auto({C}, gone_back, aside(B)) is None)
    check("T265 table: the version it runs: nothing to do", lambda: "already runs" in auto({A}, gone_back, aside(B))[1])
    check("T265 table: the version staged: nothing to do",
          lambda: "already staged" in auto({C}, dep(A, s=C, k=B), aside(B))[1])
    check("T265 table: the version kept to go back to, nothing set aside: not staged by --auto",
          lambda: auto({B}, gone_back, None) is not None and auto({B}, gone_back, None)[0] == 0)
    check("T265 table: ... by hand, it says that `back` starts it",
          lambda: "rouge-update back" in hand({B}, gone_back, None)[1] and "bootc" not in hand({B}, gone_back, None)[1])
    check("T265 table: nothing set aside, a new version: staged", lambda: auto({C}, dep(A, k=B), None) is None)
    check("T265 table: a change waits for the restart: no form stages (step 0)",
          lambda: stops(lambda: step_queued({"queued": True, "dep": dep(B, k=A)}), 0)
          and step_queued({"queued": False, "dep": dep(B, k=A)}) is None)
    check("T265 table: step 0 comes before the network", lambda: STEPS.index(step_queued) < STEPS.index(step_target))
    # back
    check("T265 back: no previous version: refused", lambda: decide_back(dep(A), False)[0] == 1)
    check("T265 back: ... said plainly", lambda: "no previous version" in decide_back(dep(A), False)[1])
    check("T265 back: the version that runs cannot be read: refused", lambda: decide_back(dep(None, k=A), False)[0] == 1)
    check("T265 back: already queued: nothing more (a second rollback would cancel it)",
          lambda: decide_back(dep(B, k=A), True)[0] == 0 and "next restart" in decide_back(dep(B, k=A), True)[1])
    check("T265 back: goes back", lambda: decide_back(dep(B, k=A), False) is None)
    check("T265 back: with an update staged, goes back too (bootc drops the staged one, and says so)",
          lambda: decide_back(dep(B, s=C, k=A), False) is None)
    # --again
    check("T265 again: nothing set aside: refused", lambda: decide_again(dep(A, k=B), False, None)[0] == 1)
    check("T265 again: set aside and kept: bootc's rollback (instant)", lambda: decide_again(gone_back, False, aside(B)) == "rollback")
    check("T265 again: set aside, kept, an update staged: rollback (the staged one dropped)",
          lambda: decide_again(dep(A, s=C, k=B), False, aside(B)) == "rollback")
    check("T265 again: set aside, a going back from it queued: rollback cancels it",
          lambda: decide_again(dep(B, k=A), True, aside(B)) == "rollback")
    check("T265 again: already queued to start it", lambda: decide_again(dep(A, k=B), True, aside(B))[0] == 0)
    check("T265 again: another change queued: refused", lambda: decide_again(dep(A, k=C), True, aside(B))[0] == 1)
    check("T265 again: no longer on the disk: by its digest", lambda: decide_again(dep(C, k=A), False, aside(B)) == "fetch")
    # notice
    n = lambda r, d, q: notice(r, d, q, "2026-12-22T00:00:00Z")[0]  # noqa: E731
    check("T265 notice: the updater's own rollback, restarted: the version left is set aside, how unknown",
          lambda: (n(rec(lu=lu(B, A)), dep(A, k=B), False)["set_aside"] or {}).get("digest") == B
          and n(rec(lu=lu(B, A)), dep(A, k=B), False)["set_aside"]["how"] == "noticed"
          and n(rec(lu=lu(B, A)), dep(A, k=B), False)["last_update"] is None)
    check("T265 notice: the updater's own rollback, not yet restarted: set aside too",
          lambda: (n(rec(lu=lu(B, A)), dep(B, k=A), True)["set_aside"] or {}).get("digest") == B)
    check("T265 notice: the old version runs with the new one first (a boot-menu choice, or a queued --again): nothing",
          lambda: n(rec(lu=lu(B, A)), dep(A, k=B), True) == rec(lu=lu(B, A)))
    check("T265 notice: the update applied: nothing changes", lambda: n(rec(lu=lu(B, A)), dep(B, k=A), False) == rec(lu=lu(B, A)))
    check("T265 notice: a staging that did not happen is forgotten", lambda: n(rec(lu=lu(C, A)), dep(A, k=B), False)["last_update"] is None)
    check("T265 notice: the version set aside runs again, nothing queued: closed",
          lambda: n(rec(aside(B)), dep(B, k=A), False)["set_aside"] is None
          and n(rec(aside(B)), dep(B, k=A), False)["history"][0]["closed_by"] == "runs")
    check("T265 notice: ... while the going back from it waits for the restart: kept",
          lambda: n(rec(aside(B)), dep(B, k=A), True)["set_aside"] is not None)
    check("T265 notice: the version set aside is staged: closed (installed again)",
          lambda: n(rec(aside(B)), dep(A, s=B), False)["history"][0]["closed_by"] == "again")
    check("T265 notice: a later version staged by this command: still set aside until it runs (R2c)",
          lambda: n(rec(aside(B), lu(C, A)), dep(A, s=C, k=B), False)["set_aside"]["digest"] == B)
    check("T265 notice: ... and after its restart", lambda: n(rec(aside(B), lu(C, A)), dep(C, k=A), False)["set_aside"] is None)
    check("T265 notice: what it noticed is said", lambda: notice(rec(lu=lu(B, A)), dep(A, k=B), False, T0)[1] != [])

    # -- the record --
    check("T265 record: an empty record is valid", lambda: check_record(empty_record()) == empty_record())
    full = rec(aside(B), lu(C, A), [dict(aside(D), closed=T0, closed_by="later")])
    check("T265 record: a full record is kept as it is", lambda: check_record(json.loads(json.dumps(full))) == full)
    check("T265 record: fields of a later schema are left out", lambda: check_record(dict(full, more=1)) == full)
    for what, bad in (("an older schema", dict(full, schema=0)), ("a digest that is not one", rec(aside("sha256:x"))),
                      ("a digest of another kind", rec(aside("sha512:" + "a" * 128))),
                      ("a time that is not one", rec(dict(aside(B), since="yesterday"))),
                      ("an unknown way of going back", rec(dict(aside(B), how="magic"))),
                      ("a control character in a name", rec(dict(aside(B), image="r\x1b[2J"))),
                      ("a name too long", rec(dict(aside(B), version="v" * 129))),
                      ("a history too long", rec(history=[dict(aside(D), closed=T0, closed_by="later")] * (HISTORY_MAX + 1))),
                      ("a user number that is not one", rec(dict(aside(B), login_uid=True))),
                      ("a set_aside that is a list", rec([B])), ("a record that is a list", [full])):
        check(f"T265 record: refused: {what}", lambda bad=bad: raises_value(lambda: check_record(bad)))
    with tempfile.TemporaryDirectory() as d:
        folder = os.path.join(d, "update")
        r = Records(folder, owner=os.getuid(), mounted=lambda: True)
        check("T265 record: no folder is an empty record (a new machine, a factory reset)", lambda: r.read() == (empty_record(), None))
        r.write(full)
        check("T265 record: written and read back", lambda: r.read() == (full, None))
        check("T265 record: its folder is root's alone (0700)", lambda: os.stat(folder).st_mode & 0o777 == 0o700)
        check("T265 record: the file is root's alone (0600)", lambda: os.stat(os.path.join(folder, RECORD_NAME)).st_mode & 0o777 == 0o600)
        # A cut after the new file is written, before the rename: the old
        # record stays whole, and the next write goes through.
        with open(os.path.join(folder, RECORD_NAME + ".new"), "w") as f:
            f.write('{"schema": 1, "set_aside": {"dig')
        check("T265 record: a cut before the rename leaves the old record", lambda: r.read() == (full, None))
        r.write(rec(aside(C)))
        check("T265 record: ... and the next write replaces it whole", lambda: r.read() == (rec(aside(C)), None))
        path = os.path.join(folder, RECORD_NAME)

        def unreadable(content=None, setup=None):
            os.unlink(path)
            if setup:
                setup()
            else:
                with open(path, "wb") as f:
                    f.write(content)
                os.chmod(path, 0o600)
            got = r.read()
            return got[0] is None and isinstance(got[1], str) and got[1]
        check("T265 record: half a file cannot be read (never 'nothing set aside')", lambda: unreadable(b'{"schema": 1, "set'))
        check("T265 record: too large cannot be read", lambda: unreadable(b" " * (RECORD_MAX + 1) + b"{}"))
        check("T265 record: a link cannot be read", lambda: unreadable(setup=lambda: os.symlink("/etc/hostname", path)))
        check("T265 record: a pipe cannot be read, and is not waited on", lambda: unreadable(setup=lambda: os.mkfifo(path, 0o600)))

        def writable_by_others():
            os.unlink(path)
            r.write(full)
            os.chmod(path, 0o622)
            return r.read()[0] is None
        check("T265 record: a file others may write cannot be read", writable_by_others)
        os.chmod(path, 0o600)
        os.chmod(folder, 0o755)
        check("T265 record: a folder others may open cannot be read", lambda: r.read()[0] is None)
        os.chmod(folder, 0o700)
        check("T265 record: an unreadable record is kept aside for a person",
              lambda: (r.set_unreadable_aside(), os.path.exists(path + ".unreadable") and not os.path.exists(path))[1])
        r2 = Records(os.path.join(d, "m"), owner=os.getuid(), mounted=lambda: False)
        check("T265 record: @machine not mounted: not read as empty", lambda: r2.read()[0] is None)
        check("T265 record: ... and not written into memory", lambda: raises_value(lambda: r2.write(empty_record()), OSError))
        mi = os.path.join(d, "mountinfo")
        with open(mi, "w") as f:
            f.write("29 1 0:26 /@os / rw - btrfs /dev/vda2 rw\n"
                    "40 29 0:26 /@machine /var/lib/rouge/machine rw,nosuid - btrfs /dev/vda2 rw\n")
        check("T265 record: @machine is found in the mount table", lambda: machine_mounted(MACHINE, mi))
        with open(mi, "a") as f:
            f.write("41 40 0:30 / /var/lib/rouge/machine rw - tmpfs tmpfs rw\n")
        check("T265 record: ... and something mounted over it is not @machine", lambda: not machine_mounted(MACHINE, mi))

    # -- the paths a person can take, against a model of bootc's deployments --
    class Bootc:
        """bootc 1.17.6's composefs deployments, as its source has them."""
        def __init__(self, installed):
            self.entries, self.running, self.staged = [installed], installed, None

        def status(self):
            other = [e for e in self.entries if e != self.running]
            return dep(self.running, self.staged, other[0] if other else None), self.entries[0] != self.running

        def stage(self, d):
            self.staged = d

        def rollback(self):
            assert len(self.entries) == 2
            self.staged = None
            self.entries.reverse()

        def restart(self):
            if self.staged is not None:
                self.entries = [self.staged, self.running]
                self.staged = None
            self.running = self.entries[0]

    class Person:
        """This command's forms, as run() and the others do them, on the model."""
        def __init__(self, m):
            self.m, self.rec, self.said = m, empty_record(), []

        def _state(self):
            d, q = self.m.status()
            self.rec = notice(self.rec, d, q, T0)[0]
            return d, q

        def update(self, form, name):
            d, q = self._state()
            if q:
                return "queued"
            said = decide(form, {name}, d, self.rec["set_aside"], True)
            if said:
                self.said.append(said[1])
                return "nothing"
            self.rec = record_staging(self.rec, d, name, "r.example/os:latest", form, T0)
            self.m.stage(name)
            self.rec = record_staged(self.rec, form, T0)
            return "staged"

        def back(self):
            d, q = self._state()
            if decide_back(d, q, self.rec["set_aside"]):
                return "nothing"
            self.m.rollback()
            self.rec = record_back(self.rec, d, T0, None)
            return "back"

        def again(self):
            d, q = self._state()
            what = decide_again(d, q, self.rec["set_aside"])
            if what == "rollback":
                self.m.rollback()
                self.rec = record_again(self.rec, d, q, T0)
            elif what == "fetch":
                self.rec = record_staging(self.rec, d, self.rec["set_aside"]["digest"], "r.example/os:latest", "again", T0)
                self.m.stage(self.rec["last_update"]["digest"])
                self.rec = record_staged(self.rec, "again", T0)
            return what

    def path():
        m = Bootc(A)
        p = Person(m)
        steps = []
        only_ours = [True]

        def invariant(st):
            """R4: while a version is set aside, it is the one kept, or it runs
            with a going back queued (with this command's changes only), in
            the record as the next run brings it up to date."""
            d, q = st
            x = (notice(p.rec, d, q, T0)[0]["set_aside"] or {}).get("digest")
            return x is None or d["kept"]["digest"] == x or (d["running"]["digest"] == x and q)

        def step(what, got, want, check_state=None):
            st = m.status()
            ok = got == want and (check_state is None or check_state(st)) and (not only_ours[0] or invariant(st))
            steps.append(f"{what}: {got}{'' if ok else f' (want {want}; state {st}; invariant {invariant(st)})'}")
            return ok
        ok = step("update to B", p.update("hand", B), "staged")
        m.restart()
        ok &= step("restart", m.running, B)
        ok &= step("back", p.back(), "back", lambda st: st[1])
        m.restart()
        ok &= step("restart: A runs, B kept", (m.running, m.status()[0]["kept"]["digest"]), (A, B))
        ok &= step("set aside B", (p.rec["set_aside"] or {}).get("digest"), B)
        ok &= step("by hand, the name gives B", p.update("hand", B), "nothing", lambda st: st[0]["staged"] is None)
        ok &= step("... it said so", "went back from this version" in p.said[-1], True)
        ok &= step("--auto, the name gives B", p.update("auto", B), "nothing", lambda st: st[0]["staged"] is None)
        ok &= step("--again", p.again(), "rollback")
        m.restart()
        ok &= step("restart: B runs again, nothing set aside", (m.running, p.rec["set_aside"]), (B, None))
        ok &= step("--auto: B runs", p.update("auto", B), "nothing")
        ok &= step("back again", p.back(), "back")
        m.restart()
        ok &= step("restart: A runs, B set aside", (m.running, (p.rec["set_aside"] or {}).get("digest")), (A, B))
        ok &= step("C published: --auto takes it", p.update("auto", C), "staged")
        ok &= step("... B stays set aside until C runs (it is still the one kept)", (p.rec["set_aside"] or {}).get("digest"), B)
        ok &= step("... and `back` refuses to start it", p.back(), "nothing", lambda st: st[0]["staged"]["digest"] == C)
        m.restart()
        ok &= step("restart: C runs, A (the one that worked) is kept, B is gone",
                   (m.running, m.status()[0]["kept"]["digest"], B in m.entries), (C, A, False))
        ok &= step("--auto: the record is closed, as later", (p.update("auto", C), p.rec["set_aside"], p.rec["history"][-1]["closed_by"]),
                   ("nothing", None, "later"))
        # The updater's own rollback, typed on a dev image.
        m.rollback()
        m.restart()
        ok &= step("the updater's own rollback: --auto with the name giving C", p.update("auto", C), "nothing")
        ok &= step("... C is set aside, how unknown", ((p.rec["set_aside"] or {}).get("digest"), (p.rec["set_aside"] or {}).get("how")),
                   (C, "noticed"))
        # A developer stages D with the updater's own command: C, set aside,
        # leaves the disk and stays set aside (the invariant no longer holds).
        only_ours[0] = False
        m.stage(D)
        m.restart()
        ok &= step("the updater's own update to D: D runs, A kept, C gone",
                   (m.running, m.status()[0]["kept"]["digest"], C in m.entries), (D, A, False))
        ok &= step("--auto, the name giving C: not taken", p.update("auto", C), "nothing")
        ok &= step("--again for C, gone from the disk: by its digest", p.again(), "fetch")
        m.restart()
        ok &= step("restart: C runs, D kept, nothing set aside", (m.running, m.status()[0]["kept"]["digest"], p.rec["set_aside"]),
                   (C, D, None))
        ok &= step("the history holds every version set aside", [(h["digest"], h["closed_by"]) for h in p.rec["history"]],
                   [(B, "again"), (B, "later"), (C, "again")])
        ok &= step("the record is valid all along", check_record(p.rec) == p.rec, True)
        if not ok:
            print("\n".join(steps))
        return ok
    check("T265 paths: update, back, plain, --auto, --again, back, a later version, the updater's own rollback, "
          "and --again by digest; the invariant of R4 at every step until a developer's own update", path)

    def no_bounce():
        """--again cancels a queued going back; the next run does not set it aside again."""
        m = Bootc(A)
        p = Person(m)
        p.update("hand", B)
        m.restart()
        p.back()
        r1 = p.again()
        d, q = m.status()
        x = notice(p.rec, d, q, T0)[0]["set_aside"]
        m.restart()
        return r1 == "rollback" and x is None and m.running == B and p.update("auto", B) == "nothing" and p.rec["set_aside"] is None
    check("T265 paths: back, then --again before the restart: B stays and is not set aside", no_bounce)

    def again_queued_not_noticed():
        """--again by rollback queues the version set aside: the run before
        the restart must not set it aside again."""
        m = Bootc(A)
        p = Person(m)
        p.update("hand", B)
        m.restart()
        p.back()
        m.restart()
        p.again()
        d, q = m.status()
        return q and notice(p.rec, d, q, T0)[0]["set_aside"] is None
    check("T265 paths: --again queued, a run before the restart does not set it aside again", again_queued_not_noticed)

    # -- the updater's start, against a stop asked just before it (T265) --
    with tempfile.TemporaryDirectory() as d:
        marker = os.path.join(d, "started")
        global die_with_parent
        saved = die_with_parent

        def stop_now(parent):
            signal.raise_signal(signal.SIGTERM)
            return saved(parent)
        die_with_parent = stop_now
        try:
            got = stops(lambda: staged(["/bin/sh", "-c", f"touch {marker}"], limit=5), 1)
        finally:
            die_with_parent = saved
        time.sleep(0.3)
        check("T265: a stop asked just before the updater starts: it is not started", lambda: got and not os.path.exists(marker))

    # -- staging by digest (the decisions are made on one digest; bootc gets that digest) --
    cmd = stage_command("registry", "r.example/os:latest", "r.example/os:latest", C)
    check("T265: staged by the digest decided, the machine still following its name",
          lambda: cmd == [BOOTC, "switch", "--target-imgref", "docker://r.example/os:latest", "--", "r.example/os@" + C])
    check("T265: the usage names every form", lambda: all(w in __doc__.split("\n\n")[1] for w in ("--auto", "back", "--again", "status")))
    check("T265: parse: --auto, back, --again, status, status --json",
          lambda: [parse_args(a) for a in (["--auto"], ["back"], ["--again"], ["status"], ["status", "--json"])]
          == [("auto", None), ("back", None), ("again", None), ("status", False), ("status", True)])
    check("T265: parse: no mixing", lambda: all(parse_args(a) is None for a in (["--auto", "--to", "x"], ["back", "x"], ["--again", "--auto"],
                                                                                   ["status", "--yaml"])))
    # The status for Settings: every field always there.
    sv = status_view(dep(A, k=B), False, rec(aside(B)), None, "r.example/os:latest", False)
    check("T265 status: its fields", lambda: sorted(sv) == sorted(STATUS_FIELDS))
    check("T265 status: set aside, on the disk, can be installed again; `back` would start it, so not offered (R3)",
          lambda: sv["set_aside"]["digest"] == B and sv["set_aside"]["on_disk"] and sv["can_install_again"] and not sv["can_go_back"])
    check("T265 status: another version set aside: can go back",
          lambda: status_view(dep(A, k=C), False, rec(aside(B)), None, "r", False)["can_go_back"])
    check("T265 status: JSON", lambda: json.loads(json.dumps(sv)) == sv)
    u = status_view(dep(A, k=B), False, None, "half a file", None, True)
    check("T265 status: a record that cannot be read is said, and nothing can be installed again",
          lambda: u["record"] == "unreadable" and u["record_error"] == "half a file" and not u["can_install_again"])
    check("T265 status: next start", lambda: status_view(dep(B, k=A), True, rec(), None, None, False)["next_start"] == "kept")
    check("T265 status: the text names no updater command", lambda: "bootc" not in status_text(sv))
    with tempfile.TemporaryDirectory() as d:
        path = os.path.join(d, "record.json")
        check("T261 status: no boot bundle record: null", lambda: boot_bundle(path) is None and sv["boot_bundle"] is None)
        with open(path, "w") as f:
            json.dump({"problem": {"of": "update", "text": "the update was held back: no room"}, "bundles":
                       {"a" * 16: {"skipped": [2, 3], "given_up": True}, "b" * 16: {"skipped": [4], "given_up": False}}}, f)
        boot = boot_bundle(path)
        check("T261 status: the problem and what was given up",
              lambda: boot == {"problem": "the update was held back: no room", "given_up": ["a" * 16]})
        said = status_text(status_view(dep(A), False, rec(), None, None, False, boot=boot))
        check("T261 status: both in the text", lambda: "held back: no room" in said and "did not start twice" in said)
        with open(path, "w") as f:
            f.write('{"bundles": 3')
        check("T261 status: a record that cannot be read never fails status", lambda: boot_bundle(path) is None)
    return 0

def self_test_review(check, stops):
    """The review of T265's stage A (rulings R1 to R10): each check written
    first and seen failing on the stage as it was (f64dc8b8)."""
    import contextlib
    import io
    import tempfile
    A, B, C, D, L = ("sha256:" + ch * 64 for ch in "abcde")
    T0, T1 = "2026-12-21T03:46:00Z", "2026-12-22T00:00:00Z"

    def v(d):
        return None if d is None else {"digest": d, "image": "r.example/os:latest", "version": None, "timestamp": None}

    def dep(r, s=None, k=None):
        return {"running": v(r), "staged": v(s), "kept": v(k)}

    def aside(d, to=A):
        return {"digest": d, "image": "r.example/os:latest", "version": None, "since": T0, "went_back_to": to,
                "how": "back", "reason": None, "login_uid": 1000}

    def rec(x=None, lu=None, history=()):
        return {"schema": SCHEMA, "set_aside": x, "last_update": lu, "history": list(history)}

    def lu(d, over, before=None):
        out = {"digest": d, "over": over, "image": "r.example/os:latest", "at": T0, "by": "update"}
        if before is not None:
            out["before"] = before
        return out

    def n(r, d, q=False):
        return notice(r, d, q, T1)[0]

    def x_of(r):
        return (r["set_aside"] or {}).get("digest")

    # R1: a record of a newer schema is read, and written back with ours.
    newer = dict(rec(aside(B)), schema=SCHEMA + 1, more={"a": 1})
    check("R1: a record of a newer schema is read: the version set aside is kept",
          lambda: x_of(check_record(newer)) == B and check_record(newer)["schema"] == SCHEMA)
    for what, bad in (("a schema that is text", "1"), ("a schema that is true", True), ("a schema that is a float", 1.0),
                      ("an older schema", SCHEMA - 1), ("no schema", None)):
        check(f"R1: refused: {what}", lambda bad=bad: not _ok(lambda: check_record(dict(rec(), schema=bad))))
    check("R1: the docstring states the rule for a later schema",
          lambda: "added, never changed" in __doc__ and "missing" in __doc__)

    # R2: only a real change of version is recorded or closes anything.
    window = dep(A, s=L, k=B)
    staged_later = rec(aside(B), lu(L, A))
    check("R2a: a change of name only (the version that runs) writes no last_update",
          lambda: record_staging(rec(aside(B), lu(B, D)), dep(A, k=B), A, "r.example/other", "hand", T1)
          == rec(aside(B), lu(B, D)))
    check("R2a: ... nor for the version staged", lambda: record_staging(rec(), dep(A, s=L, k=B), L, "x", "hand", T1) == rec())
    check("R2a: ... and record_staged closes nothing after an update", lambda: record_staged(rec(aside(B)), "hand", T1) == rec(aside(B))
          and record_staged(rec(aside(B)), "auto", T1) == rec(aside(B)))
    check("R2b: a last_update of a version over itself (a change of name only) closes nothing",
          lambda: x_of(n(rec(aside(B), lu(A, A)), dep(A, k=B))) == B and x_of(n(rec(aside(B), lu(A, A)), dep(A, s=C, k=B))) == B)
    check("R2c: a later version staged: the version set aside stays set aside until the later one runs",
          lambda: x_of(n(staged_later, window)) == B)
    check("R2c: ... --auto with the name giving it still does not take it",
          lambda: decide("auto", {B}, window, n(staged_later, window)["set_aside"], True) is not None)
    check("R2c: ... status still shows it set aside, and not that `back` can go back",
          lambda: x_of({"set_aside": status_view(window, False, n(staged_later, window), None, "r", False)["set_aside"]}) == B
          and status_view(window, False, n(staged_later, window), None, "r", False)["can_go_back"] is False)
    check("R2c: after the restart (L runs, A kept) it is closed, as later",
          lambda: n(staged_later, dep(L, k=A))["set_aside"] is None
          and n(staged_later, dep(L, k=A))["history"][-1]["closed_by"] == "later")

    # R3: `back` never leads onto the version set aside.
    check("R3: back when the kept version is the one set aside: refused", lambda: decide_back(window, False, aside(B))[0] == 1)
    check("R3: ... saying when this computer went back from it and that --again installs it",
          lambda: "went back from" in decide_back(window, False, aside(B))[1] and "--again" in decide_back(window, False, aside(B))[1])
    check("R3: back with another version set aside (not the kept one): goes back", lambda: decide_back(dep(A, k=C), False, aside(B)) is None)

    # R4: an unreadable record does not stop the automatic updates.
    with tempfile.TemporaryDirectory() as d:
        r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
        r.write(rec())
        with open(os.path.join(d, "update", RECORD_NAME), "w") as f:
            f.write('{"schema": 1, "set')
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            got = _ok(lambda: load(r, "auto"))
        check("R4: --auto with a record that cannot be read: a new record, one line, and it goes on",
              lambda: got and os.path.exists(os.path.join(d, "update", RECORD_NAME + ".unreadable"))
              and out.getvalue().count("\n") == 1)
    # The invariant that makes it safe: while a version is set aside, it is the
    # one kept, or it runs with a change queued; --auto takes neither, record or not.
    for name, state, q in (("kept", dep(A, k=B), False), ("kept, a later one staged", window, False),
                           ("runs, a going back queued", dep(B, k=A), True)):
        check(f"R4: invariant: the version set aside ({name}) is not taken by --auto without its record",
              lambda state=state, q=q: q or decide("auto", {B}, state, None, True) is not None)
    check("R4: the docstring states the invariant", lambda: "record or not" in __doc__)

    # R5: an attempt does not erase the last change that happened.
    done = rec(lu=lu(B, A))
    tried = record_staging(done, dep(B, k=A), C, "r.example/os:latest", "hand", T1)
    check("R5: an attempt keeps the change it replaces", lambda: (tried["last_update"] or {}).get("before", {}).get("digest") == B)
    check("R5: ... one level only", lambda: "before" not in tried["last_update"]["before"])
    check("R5: A to B done, an attempt at C that failed, a going back to A without the command: B is set aside",
          lambda: x_of(n(check_record(tried), dep(A, k=B))) == B)

    # R6: the record is written before the updater's rollback.
    class Cut(BaseException):
        pass
    saved = {k: globals()[k] for k in ("bootc_status", "rollback", "login_uid")}
    status_ab = {"status": {"booted": {"image": {"imageDigest": B, "image": {"image": "r.example/os:latest"}}},
                            "rollback": {"image": {"imageDigest": A, "image": {"image": "r.example/os:latest"}}},
                            "rollbackQueued": False}}

    def cut_after_rollback():
        with tempfile.TemporaryDirectory() as d:
            r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
            globals().update(bootc_status=lambda: status_ab, login_uid=lambda: 1000)

            def rb():
                raise Cut()
            globals()["rollback"] = rb
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    run_back(r)
            except Cut:
                pass
            finally:
                globals().update(saved)
            x = r.read()[0]["set_aside"] or {}
            return x.get("digest") == B and x.get("how") == "back" and x.get("login_uid") == 1000
    check("R6: a cut after the rollback leaves the version set aside, how back and who", cut_after_rollback)

    def rollback_fails():
        with tempfile.TemporaryDirectory() as d:
            r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
            r.write(rec(lu=lu(B, A)))
            globals().update(bootc_status=lambda: status_ab, login_uid=lambda: 1000)

            def rb():
                raise Stop(1, "Going back did not complete.")
            globals()["rollback"] = rb
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    code = stops(lambda: run_back(r), 1)
            finally:
                globals().update(saved)
            return code and r.read()[0] == rec(lu=lu(B, A))
    check("R6: the rollback fails: the earlier record is written back", rollback_fails)

    # T261: the boot bundle of the version gone to, before bootc's rollback.
    def back_with_tool(tool, files):
        with tempfile.TemporaryDirectory() as d:
            r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
            r.write(rec(lu=lu(B, A)))
            st, ran = json.loads(json.dumps(status_ab)), []
            if files:
                st["status"]["rollback"]["composefs"] = {"verity": "a" * 128}
            was = globals()["ESP_PIECES"]
            globals().update(bootc_status=lambda: st, login_uid=lambda: 1000, rollback=lambda: ran.append(1),
                             ESP_PIECES=tool)
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    run_back(r)
                code = 0
            except Stop as e:
                code = e.code
            finally:
                globals().update(saved, ESP_PIECES=was)
            return code, ran, r.read()[0] == rec(lu=lu(B, A))
    check("T261 back: the bundle made ready, then the rollback", lambda: back_with_tool("/usr/bin/true", True)[:2] == (0, [1]))
    check("T261 back: the bundle not made ready: nothing switched, nothing recorded",
          lambda: back_with_tool("/usr/bin/false", True) == (1, [], True))
    check("T261 back: the version's files not known: nothing switched",
          lambda: back_with_tool("/usr/bin/true", False) == (1, [], True))
    check("T261 back: an image without the tool: as before",
          lambda: back_with_tool("/nonexistent", False)[:2] == (0, [1]))

    def again_fails_and_status_cannot_be_read():
        with tempfile.TemporaryDirectory() as d:
            r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
            held = rec()
            held["set_aside"] = {"digest": B, "image": "r.example/os:latest", "version": None, "since": T1,
                                 "went_back_to": A, "how": "back", "reason": None, "login_uid": None}
            r.write(held)
            left = {"status": {"booted": status_ab["status"]["rollback"], "rollback": status_ab["status"]["booted"],
                               "rollbackQueued": False}}
            went = []

            def status():
                if went:
                    raise Stop(1, "no status")
                return left

            def rb():
                went.append(True)
                raise Stop(1, "the first failure")
            globals().update(bootc_status=status, login_uid=lambda: 1000, rollback=rb)
            said = None
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    run_again(r)
            except Stop as e:
                said = str(e)
            finally:
                globals().update(saved)
            return went and "the first failure" in said and r.read()[0] == held
    check("trial: --again's rollback fails and the status cannot be read: the record goes back, and the first "
          "failure is said", again_fails_and_status_cannot_be_read)

    # R7: status reads and does nothing else.
    def status_writes_nothing():
        with tempfile.TemporaryDirectory() as d:
            r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
            r.write(rec(lu=lu(B, A)))
            path = os.path.join(d, "update", RECORD_NAME)
            before = open(path, "rb").read()
            globals()["bootc_status"] = lambda: {"status": {"booted": {"image": {"imageDigest": A}},
                                                            "rollback": {"image": {"imageDigest": B}}}}
            out = io.StringIO()
            try:
                with contextlib.redirect_stdout(out):
                    run_status(as_json=False, busy=False, records=r)
            finally:
                globals().update(saved)
            return (open(path, "rb").read() == before and "without rouge-update back" not in out.getvalue()
                    and "Set aside:" in out.getvalue() and B[:19] in out.getvalue())
    check("R7: status writes no record and prints no notice, and shows what notice would see", status_writes_nothing)
    with tempfile.TemporaryDirectory() as d:
        lockp = os.path.join(d, "update.lock")
        check("R7: the lock is probed, and not made when it is absent", lambda: lock_busy(lockp) is False and not os.path.exists(lockp))
        fd = os.open(lockp, os.O_RDWR | os.O_CREAT, 0o600)
        fcntl.flock(fd, fcntl.LOCK_EX)
        check("R7: ... and seen held while another run holds it", lambda: lock_busy(lockp) is True)
        os.close(fd)
        check("R7: ... and free once released", lambda: lock_busy(lockp) is False)
    busy = status_view(dep(A, k=B), False, rec(aside(C)), None, "r", True)
    check("R7: while another run holds the lock, nothing is offered", lambda: busy["can_go_back"] is False
          and busy["can_install_again"] is False and busy["update_running"] is True)
    un = status_view(dep(A, k=B), False, None, "half a file", "r", False)
    check("R7: a record that cannot be read: the text says set aside is not known, and why",
          lambda: "Set aside:            not known" in status_text(un) and "half a file" in status_text(un))

    # R8: --auto while another run holds the lock: exit 0, one line.
    check("R8: --auto while another run holds the lock: exit 0, one line",
          lambda: when_busy("auto")[0] == 0 and "\n" not in when_busy("auto")[1] and when_busy("update")[0] == 1)

    # R9: digests.
    check("R9a: --again by fetching: the digest set aside is one of the names the registry gave",
          lambda: again_digest_ok(B, {D, B}) and not again_digest_ok(B, {D, C}))
    check("R9c: not on the disk and the name followed not in a registry: cannot be installed again",
          lambda: status_view(dep(C, k=A), False, rec(aside(B)), None, "localhost/os", False, registry=False)["can_install_again"] is False
          and status_view(dep(C, k=A), False, rec(aside(B)), None, "r", False, registry=True)["can_install_again"] is True)

    # R10 (a few lines each).
    with tempfile.TemporaryDirectory() as d:
        r = Records(os.path.join(d, "update"), owner=os.getuid(), mounted=lambda: True)
        r.write(rec(aside(B)))
        raw = open(os.path.join(d, "update", RECORD_NAME), "rb").read()
        check("R10: the record is written compact", lambda: b"\n " not in raw and b'", "' not in raw)
        wide = "\U0001F600"
        big = rec(history=[dict(aside(D), image=wide * 512, version=wide * 128, reason=wide * TEXT_MAX, closed=T0,
                                closed_by="later")] * HISTORY_MAX)
        check("R10: a record that would be too large drops its oldest history",
              lambda: _ok(lambda: r.write(big)) and 0 < len(r.read()[0]["history"]) < HISTORY_MAX)
    check("R10: --to refuses format characters and line separators",
          lambda: all(parse_args(["--to", f"r.example/os{ch}:latest"]) is None for ch in ("\u202e", "\u2028", "\u2029")))
    check("R10: a layer's error does not carry its raw value",
          lambda: not _ok(lambda: layers_total({"layers": [{"size": "\x1b[2Jsecret"}]}))
          and "secret" not in _err(lambda: layers_total({"layers": [{"size": "\x1b[2Jsecret"}]})))
    check("R10: an error's tail is cut at a word and shown plainly",
          lambda: tail("word" * 50 + " the end\x1b[2J\nof it", 14) == "end[2J of it")
    return 0


def self_test_order(check, stops):
    """Stage B of T265: versions put in order where a rule needs one (D185,
    D194). The state table first, then the paths against a model of bootc's
    deployments with versions. Grafted onto stage A's code, the checks of
    what changes failed (48 of the first 58, T265's log); the others keep
    stage A's behaviour where versions give no order, and pass on both."""
    A, B, C, D, E, W = ("sha256:" + ch * 64 for ch in "abcdef")
    V5, V6, V7, V9, V10 = "1.20261222.5", "1.20261222.6", "1.20261222.7", "1.20261222.9", "1.20261223.10"
    T0, T1 = "2026-12-21T03:46:00Z", "2026-12-22T00:00:00Z"
    FA, FB = "a" * 128, "b" * 128

    def v(d, version=None, files=None):
        return None if d is None else {"digest": d, "image": "r.example/os:latest", "version": version, "timestamp": None,
                                       "files": files}

    def dep(r, s=None, k=None):
        return {"running": r, "staged": s, "kept": k}

    def new(d, version, files=None, read=True):
        return {"digest": d, "version": version, "files": files, "read": read}

    def aside(d, version, to=A):
        return {"digest": d, "image": "r.example/os:latest", "version": version, "since": T0, "went_back_to": to,
                "how": "back", "reason": None, "login_uid": None}

    def rec(x=None, lu=None, history=(), also=None):
        out = {"schema": SCHEMA, "set_aside": x, "last_update": lu, "history": list(history)}
        if also:
            out["also_set_aside"] = list(also)
        return out

    def lu(d, over, by="update"):
        return {"digest": d, "over": over, "image": "r.example/os:latest", "at": T0, "by": by}

    def got(form, n, d, x=None, also=(), same_name=True):
        return decide(form, {n["digest"]}, d, x, same_name, n, also)

    def taken(n, d, x=None, also=()):
        return got("hand", n, d, x, also) is None and got("auto", n, d, x, also) is None

    def refused(n, d, x=None, also=(), code=0):
        h, a = got("hand", n, d, x, also), got("auto", n, d, x, also)
        return h is not None and a is not None and h[0] == code and a[0] == code and "\n" not in a[1] \
            and "bootc" not in h[1] and "?" not in h[1]

    def x_of(r):
        return (r["set_aside"] or {}).get("digest")

    def n_(r, d, q=False):
        return notice(r, d, q, T1)[0]

    # -- the table: what the name gives, against the version that runs --
    runs5 = dep(v(A, V5), k=v(B, V5))
    runs9 = dep(v(A, V9), k=v(B, V5))
    check("T265B order: a later version, not on the disk: taken by hand and by --auto", lambda: taken(new(C, V9), runs5))
    check("T265B order: an older version, not on the disk: taken by neither form", lambda: refused(new(C, V7), runs9))
    check("T265B order: ... by hand it says plainly that it is older than what this computer runs, with both numbers",
          lambda: "older than the version this computer runs" in got("hand", new(C, V7), runs9)[1]
          and V7 in got("hand", new(C, V7), runs9)[1] and V9 in got("hand", new(C, V7), runs9)[1]
          and "Nothing was installed" in got("hand", new(C, V7), runs9)[1])
    check("T265B order: ... --auto says it in one line, exit 0", lambda: "older" in got("auto", new(C, V7), runs9)[1])
    check("T265B order: the version that runs is unversioned (an image from before versions): a version is later",
          lambda: taken(new(C, V5), dep(v(A, "0.1"), k=v(B))) and taken(new(C, V5), dep(v(A, None), k=v(B))))
    check("T265B order: what the name gives is unversioned, the version that runs is one: older, not taken",
          lambda: refused(new(C, "0.1"), runs5) and refused(new(C, None), runs5))
    check("T265B order: both unversioned: not ordered, taken as before (stage A: 'later' is 'not one of these')",
          lambda: taken(new(C, "0.1"), dep(v(A, "0.1"), k=v(B, "0.1"))) and taken(new(C, None), dep(v(A, None))))
    check("T265B order: the update's labels cannot be read and a version runs: not taken, exit 1 (cannot tell)",
          lambda: refused(new(C, None, read=False), runs5, code=1)
          and "cannot be read" in got("hand", new(C, None, read=False), runs5)[1])
    check("T265B order: ... and an unversioned image runs: taken (anything is at least as late)",
          lambda: taken(new(C, None, read=False), dep(v(A, "0.1"))))
    check("T265B order: the version that runs cannot be read: going on, as stage A",
          lambda: taken(new(C, V5), dep(None, k=v(B, V9))))
    check("T265B order: the same version under another digest, files not known: not taken (a rebuild of one commit)",
          lambda: refused(new(C, V5), runs5) and refused(new(C, V5, FB), dep(v(A, V5), k=v(B, V5))))
    check("T265B order: ... said as another build of the version that runs",
          lambda: "another build" in got("hand", new(C, V5), runs5)[1] and "another build" in got("auto", new(C, V5), runs5)[1])
    check("T265B order: the same version under another digest, both files known and different: taken",
          lambda: taken(new(C, V5, FB), dep(v(A, V5, FA), k=v(D, V5, "c" * 128))))
    check("T265B order: the same version with the same files: nothing to update (T325's rule)",
          lambda: "nothing to update" in got("hand", new(C, V5, FA), dep(v(A, V5, FA)))[1])
    check("T265B order: older, and it is the version kept: the kept version's answer (back starts it)",
          lambda: "rouge-update back" in got("hand", new(B, V5), runs9)[1])
    check("T265B order: older, and it is staged: already staged",
          lambda: "already staged" in got("hand", new(C, V7), dep(v(A, V9), s=v(C, V7), k=v(B, V5)))[1])
    check("T265B order: later than what runs, older than what is staged: taken (compared with what runs)",
          lambda: taken(new(C, V7), dep(v(A, V5), s=v(D, V9), k=v(B, V5))))
    check("T265B order: another name for the version that runs: still goes to bootc (a change of name only)",
          lambda: decide("hand", {A}, runs5, None, False, new(A, V5)) is None)

    # -- --to a name other than the one followed (the coordinator's ruling):
    # not ordered by number; everything by digest still applies --
    def to(n, d, x=None, also=()):
        return decide("hand", {n["digest"]}, d, x, False, n, also)
    check("T265B --to: another name giving an older version: staged (not refused by number)",
          lambda: to(new(C, V7), runs9) is None)
    check("T265B --to: ... said in one sentence before staging, with both numbers, that it is taken because it was named",
          lambda: named_older(new(C, V7), runs9) is not None and V7 in named_older(new(C, V7), runs9)
          and V9 in named_older(new(C, V7), runs9) and "taken because it was named" in named_older(new(C, V7), runs9)
          and "\n" not in named_older(new(C, V7), runs9) and "?" not in named_older(new(C, V7), runs9))
    check("T265B --to: a later version, or both unversioned, or labels unread: nothing said",
          lambda: named_older(new(C, V10), runs9) is None and named_older(new(C, "0.1"), dep(v(A, "0.1"))) is None
          and named_older(new(C, None, read=False), runs9) is None)
    check("T265B --to: an unversioned image while a version runs: staged, said older",
          lambda: to(new(C, "0.1"), runs5) is None and "older" in named_older(new(C, "0.1"), runs5))
    check("T265B --to: another build of the version that runs (its number): staged",
          lambda: to(new(C, V5), runs5) is None)
    check("T265B --to: another build of a version set aside, by number only: staged",
          lambda: to(new(C, V9), dep(v(A, V5), k=v(B, V9)), aside(B, V9)) is None)
    check("T265B --to: labels unreadable while a version runs: staged",
          lambda: to(new(C, None, read=False), runs5) is None)
    check("T265B --to: the version set aside, by digest: refused with its message",
          lambda: "went back from this version" in to(new(B, V9), dep(v(A, V5), k=v(B, V9)), aside(B, V9))[1])
    check("T265B --to: a version set aside before, by digest: refused",
          lambda: (to(new(B, V9), dep(v(D, V7), k=v(A, V5)), aside(D, V7), (aside(B, V9),)) or (None,))[0] == 0)
    check("T265B --to: the version kept: back starts it; the same files as the one that runs: nothing to update",
          lambda: "rouge-update back" in to(new(B, V5), runs9)[1]
          and "nothing to update" in to(new(C, V5, FA), dep(v(A, V9, FA)))[1])
    check("T265B --to: the name already followed is ordered as a plain update (older refused)",
          lambda: refused(new(C, V7), runs9))

    def step_says():
        import contextlib
        import io
        out = io.StringIO()
        c = {"form": "hand", "names": {C}, "dep": runs9, "record": rec(), "same_name": False, "new": new(C, V7)}
        with contextlib.redirect_stdout(out):
            step_new(c)
        c2 = dict(c, same_name=True)
        return "taken because it was named" in out.getvalue() and stops(lambda: step_new(c2), 0)
    check("T265B --to: step 2 says it and goes on; under the name followed it stops", step_says)

    # -- the version set aside: by digest first, then a rebuild of it --
    gone_back = dep(v(A, V5), k=v(B, V9))
    xb = aside(B, V9)
    check("T265B aside: the version set aside, whatever its order: set aside's answer first",
          lambda: "went back from this version" in got("hand", new(B, V9), gone_back, xb)[1]
          and "went back from this version" in got("hand", new(B, V5), dep(v(A, V9), k=v(B, V5)), aside(B, V5))[1])
    check("T265B aside: another build of the version set aside (its number, another digest): not taken by either form",
          lambda: refused(new(C, V9), gone_back, xb) and "another build of" in got("hand", new(C, V9), gone_back, xb)[1])
    check("T265B aside: ... and an unversioned version set aside matches no other build",
          lambda: taken(new(C, "0.1"), dep(v(A, "0.1"), k=v(B, "0.1")), aside(B, "0.1")))
    check("T265B aside: a version set aside before, still in force: not taken, by hand nor by --auto",
          lambda: refused(new(B, V9), dep(v(D, V7), k=v(A, V5)), aside(D, V7), (xb,)))

    # -- closing a version set aside: a version later than it runs --
    later = rec(xb, lu(C, A))
    check("T265B close: a later version (by number) staged: still set aside until it runs",
          lambda: x_of(n_(later, dep(v(A, V5), s=v(C, V10), k=v(B, V9)))) == B)
    check("T265B close: ... it runs: closed, as later",
          lambda: n_(later, dep(v(C, V10), k=v(A, V5)))["set_aside"] is None
          and n_(later, dep(v(C, V10), k=v(A, V5)))["history"][-1]["closed_by"] == "later")
    between = rec(xb, lu(D, A))
    check("T265B close: a version between the one gone back to and the one set aside runs: still set aside",
          lambda: x_of(n_(between, dep(v(D, V7), k=v(A, V5)))) == B)
    check("T265B close: ... and the name giving the version set aside then: not taken",
          lambda: refused(new(B, V9), dep(v(D, V7), k=v(A, V5)), n_(between, dep(v(D, V7), k=v(A, V5)))["set_aside"]))
    check("T265B close: ... then a version later than it runs: closed",
          lambda: n_(rec(xb, lu(E, D)), dep(v(E, V10), k=v(D, V7)))["set_aside"] is None)
    check("T265B close: the same number under another digest runs: not later, still set aside",
          lambda: x_of(n_(rec(xb, lu(C, A)), dep(v(C, V9), k=v(A, V5)))) == B)
    check("T265B close: unversioned set aside, unversioned later one runs: closed (stage A's rule)",
          lambda: n_(rec(aside(B, "0.1"), lu(C, A)), dep(v(C, "0.1"), k=v(A, "0.1")))["set_aside"] is None)
    check("T265B close: unversioned set aside, a version runs: closed (unversioned is older)",
          lambda: n_(rec(aside(B, None), lu(C, A)), dep(v(C, V5), k=v(A, None)))["set_aside"] is None)

    # -- back while a version set aside is still in force --
    mid = dep(v(D, V7), k=v(A, V5))
    after = record_back(rec(xb), mid, T1, None)
    check("T265B back: going back from a version between: it is set aside, and the earlier one stays in force",
          lambda: x_of(after) == D and [x["digest"] for x in after.get("also_set_aside", [])] == [B])
    check("T265B back: ... the record is valid, and written whole", lambda: check_record(json.loads(json.dumps(after))) == after)
    check("T265B back: ... both are not taken",
          lambda: refused(new(B, V9), dep(v(A, V5), k=v(D, V7)), after["set_aside"], after["also_set_aside"])
          and refused(new(D, V7), dep(v(A, V5), k=v(D, V7)), after["set_aside"], after["also_set_aside"]))
    check("T265B back: ... a later version than both runs: both closed, as later",
          lambda: (lambda r: r["set_aside"] is None and not r.get("also_set_aside")
                   and [(h["digest"], h["closed_by"]) for h in r["history"]] == [(D, "later"), (B, "later")])(
              n_(dict(after, last_update=lu(E, A)), dep(v(E, V10), k=v(A, V5)))))
    check("T265B back: ... one later than the newer only: the earlier stays in force",
          lambda: (lambda r: r["set_aside"] is None and [x["digest"] for x in r["also_set_aside"]] == [B])(
              n_(dict(after, last_update=lu(C, A)), dep(v(C, "1.20261222.8"), k=v(A, V5)))))
    check("T265B back: unversioned versions: the earlier one is closed as before (stage A)",
          lambda: (lambda r: x_of(r) == D and not r.get("also_set_aside") and r["history"][-1]["closed_by"] == "later")(
              record_back(rec(aside(B, None)), dep(v(D, None), k=v(A, None)), T1, None)))
    check("T265B back: refused when the version kept is one set aside before",
          lambda: (decide_back(dep(v(A, V5), k=v(B, V9)), False, None, (xb,)) or (None,))[0] == 1)
    check("T265B notice: the updater's own rollback from a version between: the earlier one stays in force too",
          lambda: (lambda r: x_of(r) == D and [x["digest"] for x in r.get("also_set_aside", [])] == [B])(
              n_(rec(xb, lu(D, A)), dep(v(A, V5), k=v(D, V7)))))
    check("T265B record: a record without also_set_aside reads as before",
          lambda: "also_set_aside" not in check_record(rec(xb)))
    check("T265B record: also_set_aside of a bad shape is refused",
          lambda: not _ok(lambda: check_record(dict(rec(), also_set_aside=[{"digest": "x"}])))
          and not _ok(lambda: check_record(dict(rec(), also_set_aside="x"))))

    # -- status: every line true in each state --
    def text_of(d, q, r):
        return status_text(status_view(d, q, r, None, "r.example/os:latest", False))

    def line(t, start):
        return [x for x in t.splitlines() if x.startswith(start)][0]
    plain = status_view(dep(v(A, V5), k=v(B, V9)), False, rec(), None, "r", False)
    check("T265B status: every field of stage A is still there, and the new ones",
          lambda: {"schema", "follows", "running", "staged", "kept", "next_start", "set_aside", "can_go_back", "can_install_again",
                   "record", "record_error", "update_running", "history"} <= set(plain)
          and {"after_restart", "next_change", "also_set_aside"} <= set(plain))
    check("T265B status: nothing waits: next_change null, after the restart as now",
          lambda: plain["next_change"] is None and plain["after_restart"]["running"]["digest"] == A
          and plain["after_restart"]["kept"]["digest"] == B)
    check("T265B status: ... the text says nothing changes at the next restart",
          lambda: "nothing changes" in line(text_of(dep(v(A, V5), k=v(B, V9)), False, rec()), "At the next restart"))
    st = dep(v(A, V5), s=v(C, V10), k=v(B, V9))
    sv = status_view(st, False, rec(lu=lu(C, A)), None, "r", False)
    check("T265B status: an update staged: next_change update; after the restart C runs and A is kept",
          lambda: sv["next_change"] == "update" and sv["after_restart"]["running"]["digest"] == C
          and sv["after_restart"]["kept"]["digest"] == A)
    check("T265B status: ... the text: the kept version until the restart, then the one that runs now",
          lambda: B[:19] in line(text_of(st, False, rec(lu=lu(C, A))), "Kept to go back to")
          and A[:19] in line(text_of(st, False, rec(lu=lu(C, A))), "Kept to go back to")
          and "until the restart" in line(text_of(st, False, rec(lu=lu(C, A))), "Kept to go back to")
          and C[:19] in line(text_of(st, False, rec(lu=lu(C, A))), "At the next restart"))
    # After back: B runs, set aside, A starts at the next restart.
    bq = dep(v(B, V9), k=v(A, V5))
    rb = rec(aside(B, V9))
    svb = status_view(bq, True, rb, None, "r", False)
    check("T265B status: back queued: next_change back; after the restart A runs and B is kept",
          lambda: svb["next_change"] == "back" and svb["after_restart"]["running"]["digest"] == A
          and svb["after_restart"]["kept"]["digest"] == B and svb["next_start"] == "kept")
    check("T265B status: ... the text never calls A kept to go back to; it says A starts at the restart, going back",
          lambda: A[:19] not in line(text_of(bq, True, rb), "Kept to go back to")
          and B[:19] in line(text_of(bq, True, rb), "Kept to go back to")
          and A[:19] in line(text_of(bq, True, rb), "At the next restart")
          and "going back" in line(text_of(bq, True, rb), "At the next restart"))
    check("T265B status: ... the version set aside runs until the restart",
          lambda: "runs until the restart" in line(text_of(bq, True, rb), "Set aside"))
    # After --again by rollback (the lab PC's case): A runs, B (set aside, now
    # closed) starts at the next restart.
    ga = record_again(rec(aside(B, V9)), dep(v(A, V5), k=v(B, V9)), False, T1)
    gq = dep(v(A, V5), k=v(B, V9))
    sva = status_view(gq, True, ga, None, "r", False)
    check("T265B status: --again queued: next_change again; after the restart B runs and A is kept",
          lambda: sva["next_change"] == "again" and sva["after_restart"]["running"]["digest"] == B
          and sva["after_restart"]["kept"]["digest"] == A)
    check("T265B status: ... the text does not call B, which one goes forward to, the version kept to go back to",
          lambda: B[:19] not in line(text_of(gq, True, ga), "Kept to go back to")
          and "kept to go back to" not in line(text_of(gq, True, ga), "At the next restart")
          and B[:19] in line(text_of(gq, True, ga), "At the next restart")
          and "installed again" in line(text_of(gq, True, ga), "At the next restart"))
    check("T265B status: a change queued another way: next_change other",
          lambda: status_view(dep(v(A, V5), k=v(B, V9)), True, rec(), None, "r", False)["next_change"] == "other")
    fetched = status_view(dep(v(A, V5), s=v(B, V9), k=v(C, V5)), False, rec(lu=lu(B, A, "again")), None, "r", False)
    check("T265B status: --again by fetching (staged): next_change again", lambda: fetched["next_change"] == "again")
    check("T265B status: set aside and kept: on this computer as the previous version",
          lambda: "as the previous version" in line(text_of(gone_back, False, rec(xb)), "Set aside"))
    check("T265B status: set aside and kept, nothing waits: the kept line says that back does not start it",
          lambda: "back does not start it" in line(text_of(gone_back, False, rec(xb)), "Kept to go back to")
          and "back does not start it" not in line(text_of(dep(v(A, V5), k=v(C, V9)), False, rec(xb)), "Kept to go back to"))
    check("T265B status: set aside and gone from the disk: said so",
          lambda: "no longer on this computer" in line(text_of(mid, False, rec(xb)), "Set aside"))
    sa = status_view(dep(v(A, V5), k=v(D, V7)), False, after, None, "r", False)
    check("T265B status: a version set aside before, in force: in also_set_aside, with on_disk",
          lambda: [x["digest"] for x in sa["also_set_aside"]] == [B] and sa["also_set_aside"][0]["on_disk"] is False)
    check("T265B status: ... and a line of the text", lambda: B[:19] in line(text_of(dep(v(A, V5), k=v(D, V7)), False, after),
                                                                          "Also set aside"))
    check("T265B status: no state's text names the updater's commands",
          lambda: all("bootc" not in text_of(d, q, r) for d, q, r in ((bq, True, rb), (gq, True, ga), (st, False, rec()))))

    # -- the paths, against a model of bootc's deployments with versions --
    class Bootc:
        def __init__(self, installed):
            self.entries, self.running, self.staged = [installed], installed, None

        def status(self):
            other = [e for e in self.entries if e != self.running]
            return dep(self.running, self.staged, other[0] if other else None), self.entries[0] != self.running

        def stage(self, x):
            self.staged = x

        def rollback(self):
            self.staged = None
            self.entries.reverse()

        def restart(self):
            if self.staged is not None:
                self.entries = [self.staged, self.running]
                self.staged = None
            self.running = self.entries[0]

    class Person:
        def __init__(self, m):
            self.m, self.rec, self.said = m, empty_record(), []

        def _state(self):
            d, q = self.m.status()
            self.rec = notice(self.rec, d, q, T0)[0]
            return d, q

        def update(self, form, image):
            d, q = self._state()
            if q:
                return "queued"
            said = decide(form, {image["digest"]}, d, self.rec["set_aside"], True, new(image["digest"], image["version"]),
                          self.rec.get("also_set_aside", ()))
            if said:
                self.said.append(said[1])
                return "nothing"
            self.rec = record_staging(self.rec, d, image["digest"], "r.example/os:latest", form, T0)
            self.m.stage(image)
            return "staged"

        def back(self):
            d, q = self._state()
            if decide_back(d, q, self.rec["set_aside"], self.rec.get("also_set_aside", ())):
                return "nothing"
            self.m.rollback()
            self.rec = record_back(self.rec, d, T0, None)
            return "back"

    def path():
        a, b, dd, w, e = v(A, V5), v(B, V9), v(D, V7), v(W, V6), v(E, V10)
        m = Bootc(a)
        p = Person(m)
        steps, ok = [], True

        def step(what, got_, want):
            nonlocal ok
            good = got_ == want
            ok &= good
            steps.append(f"{what}: {got_}{'' if good else f' (want {want})'}")
        step("--auto: B (9) over A (5)", p.update("auto", b), "staged")
        m.restart()
        step("back from B", p.back(), "back")
        m.restart()
        step("A runs, B set aside", (m.running["digest"], x_of(p.rec)), (A, B))
        step("the publisher moves the name back to D (7): --auto takes it (later than A)", p.update("auto", dd), "staged")
        m.restart()
        step("D runs; B still set aside, gone from the disk", (m.running["digest"], x_of(p._state() and p.rec),
                                                               B in [x["digest"] for x in m.entries]), (D, B, False))
        step("the name gives B again: --auto skips it", p.update("auto", b), "nothing")
        step("the name gives W (6), older than D: --auto stays", p.update("auto", w), "nothing")
        step("... by hand too", p.update("hand", w), "nothing")
        step("... said as older", "older" in p.said[-1], True)
        step("back from D", p.back(), "back")
        m.restart()
        step("A runs; D set aside, B still in force", (m.running["digest"], x_of(p.rec),
                                                       [x["digest"] for x in p.rec.get("also_set_aside", [])]), (A, D, [B]))
        step("the name gives B: --auto skips it", p.update("auto", b), "nothing")
        step("E (10) published: --auto takes it", p.update("auto", e), "staged")
        m.restart()
        p._state()
        step("E runs, A kept; both closed as later", (m.running["digest"], m.status()[0]["kept"]["digest"], p.rec["set_aside"],
                                                     p.rec.get("also_set_aside", []),
                                                     [(h["digest"], h["closed_by"]) for h in p.rec["history"]]),
             (E, A, None, [], [(D, "later"), (B, "later")]))
        step("the name gives B (9) now: older than E, not taken", p.update("auto", b), "nothing")
        step("the record is valid all along", check_record(p.rec) == p.rec, True)
        if not ok:
            print("\n".join(steps))
        return ok
    check("T265B paths: update, back, a name moved back to a version between, older ones refused, back again, a later "
          "version closes both", path)
    check("T265B: the docstring of decide no longer says versions are not ordered", lambda: "does not yet order" not in decide.__doc__)
    return 0


def self_test_between(check):
    """A version that may not be skipped (T1489): which one is taken for which
    version that runs, what stops it, and what the record keeps."""
    import tempfile
    A, F, G = ("sha256:" + ch * 64 for ch in "aef")
    V = {n: f"1.20261201.{n}" for n in (5, 10, 20, 30, 40)}
    FA, FB = "a" * 128, "b" * 128

    def image(version, steps=None, files=None, variant="test", arch="arm64"):
        """(manifest bytes, config bytes) of an image."""
        labels = {rouge_version.LABEL: version, "org.opencontainers.image.variant": variant}
        if steps is not None:
            labels[rouge_version.STEPS_LABEL] = steps
        if files:
            labels[FILES_LABEL] = files
        cfg = json.dumps({"architecture": arch, "config": {"Labels": labels}}).encode()
        return json.dumps({"config": {"digest": sha256(cfg)}, "layers": [{"size": 10}]}).encode(), cfg

    def run_it(running, newest, tags=(), aside=None, form="hand", same=True, transport="registry", kept=None,
               unread=False, has_staged=None, variant_id="test"):
        """step_target, step_new and step_between over a registry that holds
        `newest` as :latest and `tags` ({version: image}); (context, Stop or None)."""
        base = "r.example:5000/os"
        at = TRANSPORTS[transport]
        held = {f"{at}{base}:latest": newest, **{f"{at}{base}:{k}": x for k, x in dict(tags).items()}}
        configs = {f"docker://{base}@{sha256(m)}": c for m, c in held.values()}
        configs[f"{at}{base}:latest"] = newest[1]
        asked, written = [], []

        def read_config(ref):
            if unread and ref.endswith(sha256(newest[0])):
                raise Stop(1, "Cannot read the update's labels: unreachable")
            return configs[ref]

        def read(ref):
            asked.append(ref)
            if ref not in held:
                raise Stop(1, f"Cannot reach the update ({ref}): manifest unknown")
            return held[ref][0]

        def v(d, version, files=None):
            return None if d is None else {"digest": d, "image": base + ":latest", "version": version,
                                           "timestamp": None, "files": files}

        class Records_:
            def write(self, rec):
                written.append(check_record(rec))
        rec = empty_record()
        rec["set_aside"] = aside
        c = {"form": form, "arch": "arm64", "target": (transport, base + ":latest"), "same_name": same,
             "dep": {"running": None if running is None else v(A, running, FA), "staged": v(has_staged, V[20]), "kept": v(kept and kept[0], kept and kept[1])},
             "record": rec, "records": Records_(), "variant": variant_id, "read": read,
             "read_config": read_config, "asked": asked, "written": written}
        with contextlib.redirect_stdout(io.StringIO()) as out:
            try:
                for step in (step_target, step_new, step_between):
                    step(c)
                stop = None
            except Stop as e:
                stop = e
        c["said"] = out.getvalue()
        return c, stop

    newest = image(V[30], V[20])
    stone = image(V[20])
    tag = {V[20]: stone}
    taken = lambda c: c["new"]["version"]  # noqa: E731
    c, s = run_it(V[10], newest, tag)
    check("T1489: a version older than the listed one takes it first, by its digest",
          lambda: s is None and taken(c) == V[20] and c["digest"] == sha256(stone[0])
          and c["then"] == {"version": V[30], "digest": sha256(newest[0])})
    check("T1489: it is found as REPOSITORY:VERSION, a registry's port kept",
          lambda: f"docker://r.example:5000/os:{V[20]}" in c["asked"])
    check("T1489: it says two restarts, with no word for the version in between",
          lambda: "takes 2 restarts" in c["said"] and "step" not in c["said"] and "stone" not in c["said"])
    check("T1489: an unversioned version that runs takes it too", lambda: taken(run_it("0.1", newest, tag)[0]) == V[20])
    for n in (20, 25):
        c, s = run_it(f"1.20261201.{n}", newest, {})
        check(f"T1489: a computer at {n} goes straight, and nothing else is looked for",
              lambda: s is None and taken(c) == V[30] and "then" not in c and len(c["asked"]) == 1)
    two = image(V[40], f"{V[10]},{V[20]}")
    c, s = run_it(V[5], two, {V[10]: image(V[10]), V[20]: stone})
    check("T1489: of two listed, the older one first, and three restarts",
          lambda: s is None and taken(c) == V[10] and "takes 3 restarts" in c["said"])
    check("T1489: then the next", lambda: taken(run_it(V[10], two, {V[20]: stone})[0]) == V[20])
    hidden = {V[20]: image(V[20], V[10])}
    c, s = run_it(V[5], image(V[30], V[20]), hidden)
    check("T1489: the one in between lists one that is not behind this computer: nothing is taken",
          lambda: s is not None and s.code == 1 and "cannot be read" in str(s) and "then" not in c)
    c, s = run_it(V[5], image(V[30], V[20]), {V[20]: image(V[20], "x")})
    check("T1489: the one in between has a list that is not one: nothing is taken",
          lambda: s is not None and s.code == 1 and "cannot be read" in str(s))
    check("T1489: ... what it lists is behind this computer: it is taken",
          lambda: taken(run_it(V[10], image(V[30], V[20]), hidden)[0]) == V[20])
    c, s = run_it(V[5], two, {V[10]: image(V[10], files=FA), V[20]: image(V[20], V[10])})
    check("T1489: ... or was passed for its files", lambda: s is None and taken(c) == V[20])
    c, s = run_it(V[10], two, {V[20]: image(V[20], files=FA)})
    check("T1489: one with the files of the version that runs is passed",
          lambda: s is None and taken(c) == V[40] and "then" not in c)
    said = f"This update needs version {V[20]} first, and {V[20]} cannot be found. Nothing was changed."
    for what, kw in (("no such tag", {"tags": {}}), ("another version under the tag", {"tags": {V[20]: image(V[10])}}),
                     ("another variant", {"tags": {V[20]: image(V[20], variant="apple")}}),
                     ("another architecture", {"tags": {V[20]: image(V[20], arch="amd64")}}),
                     ("no variant said", {"tags": {V[20]: image(V[20], variant=None)}}),
                     ("not a registry", {"tags": tag, "transport": "oci"})):
        for form in ("hand", "auto"):
            c, s = run_it(V[10], newest, form=form, **kw)
            check(f"T1489: {what} ({form}): nothing is taken, said plainly",
                  lambda: s is not None and s.code == 1 and str(s) == said and "then" not in c)
    check("T1489: what was read says why another variant is refused",
          lambda: "'apple'" in run_it(V[10], newest, {V[20]: image(V[20], variant="apple")})[0]["said"])
    mac = {V[20]: image(V[20], variant="test-apple")}
    c, s = run_it(V[10], image(V[30], V[20], variant="test-apple"), mac, variant_id="test-apple")
    check("T1877: a variant's computer finds the listed version beside the name it follows",
          lambda: s is None and taken(c) == V[20] and f"docker://r.example:5000/os:{V[20]}" in c["asked"])
    for bad in ("x", f"{V[20]},{V[10]}", V[30], V[40], ""):
        c, s = run_it(V[10], image(V[30], bad), tag)
        if bad:
            check(f"T1489: a list that is not one ({bad}): nothing is taken",
                  lambda: s is not None and s.code == 1 and "cannot be read" in str(s))
        else:
            check("T1489: an empty list is none", lambda: s is None and taken(c) == V[30])

    def aside(m, version):
        return {"digest": sha256(m[0]), "image": "r.example:5000/os:latest", "version": version,
                "since": "2026-12-01T00:00:00Z", "went_back_to": A, "how": "back", "reason": None, "login_uid": None}
    c, s = run_it(V[10], newest, tag, aside=aside(stone, V[20]), form="auto")
    check("T1489: the one in between set aside: --auto takes neither, in one line",
          lambda: s is not None and s.code == 0 and "\n" not in str(s) and "set aside" in str(s) and "then" not in c)
    c, s = run_it(V[10], newest, tag, aside=aside(stone, V[20]))
    check("T1489: ... by hand it says what is needed and names --again",
          lambda: s is not None and s.code == 0 and f"needs version {V[20]} first" in str(s) and "--again" in str(s)
          and "stone" not in str(s) and "step" not in str(s))
    c, s = run_it(V[20], newest, tag, aside=aside(newest, V[30]), form="auto")
    check("T1489: the newest set aside: as before, nothing else is looked for",
          lambda: s is not None and s.code == 0 and "set aside" in str(s) and len(c["asked"]) == 1)
    c, s = run_it(V[10], newest, tag, has_staged=sha256(stone[0]))
    check("T1489: the one in between already staged: what is to come is written down again",
          lambda: s is not None and s.code == 0 and c["written"][-1]["then"]
          == {"version": V[30], "digest": sha256(newest[0]), "after": sha256(stone[0])})
    c, s = run_it("0.1", newest, tag, unread=True)
    check("T1489: the labels cannot be read, no number runs: nothing is taken",
          lambda: s is not None and s.code == 1 and str(s) == "What this update needs cannot be read. Nothing was changed.")
    c, s = run_it(V[10], newest, tag, unread=True)
    check("T1489: the labels cannot be read, a number runs: nothing is taken", lambda: s is not None and s.code == 1)
    c, s = run_it("0.1", newest, tag, unread=True, same=False)
    check("T1489: the labels cannot be read, --to: nothing is taken", lambda: s is not None and s.code == 1)
    c, s = run_it(None, newest, tag)
    check("T1489: the version that runs cannot be read and a list is there: nothing is taken",
          lambda: s is not None and s.code == 1 and str(s) == "What this update needs cannot be read. Nothing was changed.")
    c, s = run_it(None, image(V[30]), {})
    check("T1489: ... with no list: goes on", lambda: s is None and taken(c) == V[30])
    c, s = run_it(None, newest, tag, same=False)
    check("T1489: ... --to: nothing is taken either", lambda: s is not None and s.code == 1)
    c, s = run_it(V[5], two, {V[10]: image(V[10], files=FA), V[20]: stone})
    check("T1489: one passed is not counted in the restarts",
          lambda: s is None and taken(c) == V[20] and "takes 2 restarts" in c["said"])
    check("T1489: only ASCII digits make a version", lambda: rouge_version.parse("1.\u0662\u0660\u0662\u0666\u0661\u0662\u0660\u0661.5") is None
          and not TIME.fullmatch("\u0662026-12-01T00:00:00Z") and not ENTRY.fullmatch("x+\u0663.conf"))
    with tempfile.TemporaryDirectory() as d:
        with open(os.path.join(d, "bootc_x-0+0-3.conf"), "w") as f:
            f.write(f"title x\nsort-key x\nuki /EFI/Linux/bootc/bootc_composefs-{FB}.efi\n")
        with contextlib.redirect_stdout(io.StringIO()):
            count_entry(d, FB)
        check("T1489: an entry with no tries left gets them again", lambda: os.listdir(d) == ["bootc_x-0+3.conf"])

    c, s = run_it(V[10], newest, tag, same=False)
    check("T1489 --to: the one in between first, as without it",
          lambda: s is None and taken(c) == V[20] and c["then"]["version"] == V[30])
    check("T1489 --to: not published: nothing is taken",
          lambda: run_it(V[10], newest, {}, same=False)[1].code == 1)

    # -- what the record keeps --
    then = {"version": V[30], "digest": G}
    dep = lambda r, rv, s=None, k=None: {  # noqa: E731
        n: d and {"digest": d, "image": "i", "version": x, "timestamp": None}
        for n, d, x in (("running", r, rv), ("staged", s, V[20]), ("kept", k, V[10]))}
    when = "2026-12-01T00:00:00Z"
    rec = record_staging(empty_record(), dep(A, V[10]), F, "r.example/os:latest", "hand", when, then)
    check("T1489 record: written when the one in between is staged, with its digest",
          lambda: rec["then"] == dict(then, after=F))
    check("T1489 record: kept while it is staged, and while it runs",
          lambda: notice(rec, dep(A, V[10], s=F), False, when)[0]["then"]["digest"] == G
          and notice(rec, dep(F, V[20], k=A), False, when)[0]["then"]["digest"] == G)
    for what, d, q in (("its staging failed", dep(A, V[10]), False),
                       ("a going back was not recorded", dep(A, V[10], k=F), False),
                       ("a going back is queued", dep(F, V[20], k=A), True),
                       ("another version is staged over it", dep(A, V[10], s=G), False)):
        check(f"T1489 record: forgotten when {what}", lambda d=d, q=q: "then" not in notice(rec, d, q, when)[0])
    for what, d in (("the newest staged", dep(F, V[20], s=G)), ("the newest running", dep(G, V[30], k=F)),
                    ("a later one running", dep(A, V[40]))):
        check(f"T1489 record: forgotten with {what}", lambda d=d: "then" not in notice(rec, d, False, when)[0])
    check("T1489 record: back forgets it", lambda: "then" not in record_back(rec, dep(F, V[20], k=A), when, None))
    check("T1489 record: a version that did not start forgets it",
          lambda: "then" not in record_failed(rec, dep(A, V[10], k=F), when))
    check("T1489 record: another update forgets it",
          lambda: "then" not in record_staging(rec, dep(A, V[10]), G, "r.example/os:latest", "hand", when))
    check("T1489 record: read and written", lambda: check_record(json.loads(json.dumps(rec))) == rec)
    check("T1489 record: a then that is not one cannot be read",
          lambda: not _ok(lambda: check_record(dict(rec, then=dict(then, after=F, digest="x"))))
          and not _ok(lambda: check_record(dict(rec, then=then))))
    # A version from before T1489 reads this record: the schema is the same,
    # it leaves out what it does not know, and the rest is a record of its own.
    check("T1489 record: what a version from before reads is a whole record of the same schema",
          lambda: rec["schema"] == 1 and check_record({k: x for k, x in rec.items() if k != "then"})
          == {k: x for k, x in rec.items() if k != "then"}
          and check_record(dict(rec, unknown_later_field=then)) == rec)
    v = status_view(dep(F, V[20], k=A), False, rec, None, "r.example/os:latest", False)
    check("T1489 status: one update, with what is still to come",
          lambda: v["then"]["digest"] == G and f"Then:                 {V[30]}" in status_text(v))

    # -- --then --
    check("T1489: --then is a form of its own", lambda: parse_args(["--then"]) == ("then", None))

    class Held:
        def __init__(self, rec):
            self.rec = rec

        def read(self):
            return self.rec, None

    def then_run(rec, codes=(), now=None):
        ran, slept = [], []

        def update(form, to, records):
            ran.append(form)
            if len(ran) <= len(codes):
                raise Stop(codes[len(ran) - 1], "no")
        with contextlib.redirect_stdout(io.StringIO()):
            code = run_then(Held(rec), slept.append, contextlib.nullcontext, update,
                            (lambda records: now) if now is not None else (lambda records: rec), lambda records: True)
        return code, ran, slept
    check("T1489 --then: nothing still to come: nothing is run", lambda: then_run(empty_record()) == (0, [], []))
    check("T1489 --then: a record that cannot be read: nothing is run", lambda: then_run(None) == (0, [], []))
    check("T1489 --then: stages as --auto does", lambda: then_run(rec) == (0, ["auto"], []))
    check("T1489 --then: the record brought up to date no longer holds it: nothing is run",
          lambda: then_run(rec, now=empty_record()) == (0, [], []))
    unit = os.path.join(os.path.dirname(os.path.realpath(__file__)), "rouge-update-then.service")
    if os.path.exists(unit):
        with open(unit) as f:
            after = [x for x in f.read().splitlines() if x.startswith("After=")]
        check("T1489 --then: after the start is marked good, where it is counted",
              lambda: "systemd-bless-boot.service" in " ".join(after).split())
    check("T1489 --then: tries again when the registry is not reached", lambda: then_run(rec, (1, 1)) == (0, ["auto"] * 3, [60, 120]))
    check("T1489 --then: ends, and not as failed", lambda: then_run(rec, (1,) * 9)[:2] == (0, ["auto"] * THEN_TRIES))
    check("T1489 --then: no room is not tried again, and not a failure", lambda: then_run(rec, (3,)) == (0, ["auto"], []))
    check("T1489 --then: another end is its own", lambda: then_run(rec, (2,))[0] == 2)

    def broken(form, to, records):
        raise OSError("broken")

    def fault():
        with contextlib.redirect_stdout(io.StringIO()):
            run_then(Held(rec), lambda s: None, contextlib.nullcontext, broken, lambda records: rec, lambda records: True)
    check("T1489 --then: a fault of its own is not passed over", lambda: _err(fault) == "broken")
    # --again that only cancels a queued going back, on a first start.
    left = {"digest": F, "image": "i", "version": V[20], "since": when, "went_back_to": A, "how": "back",
            "reason": None, "login_uid": None}
    queued = dep(F, V[20], k=A)
    calls, was = [], {n: globals()[n] for n in ("state", "on_trial", "ready_bundle", "rollback", "note_displays")}

    class Writes:
        def write(self, rec):
            calls.append("record")
    try:
        globals().update(state=lambda records, form: (None, queued, True, dict(empty_record(), set_aside=left)),
                         on_trial=lambda: True, ready_bundle=lambda x: None, rollback=lambda: calls.append("rollback"),
                         note_displays=lambda records: None)
        with contextlib.redirect_stdout(io.StringIO()):
            try:
                run_again(Writes())
                ended = None
            except Stop as e:
                ended = str(e)
        check("T1489: --again cancels a queued going back during a trial",
              lambda: ended is None and calls == ["record", "rollback"])
    finally:
        globals().update(was)
    check("T1489: --again does not wait for the check to cancel one", lambda: not waits_for_check("again", lambda: True)
          and waits_for_check("again", lambda: False) and waits_for_check("update", lambda: True))
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "os-release")
        with open(p, "w") as f:
            f.write('NAME=Rouge\nVARIANT_ID="test-apple"\n')
        check("T1489: this machine's variant", lambda: variant(p) == "test-apple" and variant(p + "x") is None)


def self_test_points(check):
    """The review points of the trial and the version in between."""
    import tempfile
    A, F, G, H = ("sha256:" + ch * 64 for ch in "aefd")
    V = {n: f"1.20261201.{n}" for n in (10, 20, 30, 40)}
    when = "2026-12-01T00:00:00Z"
    files = "b" * 128

    def entry(path, text):
        with open(path, "w") as f:
            f.write(text)
    whole = f"title x\nversion 1\nsort-key x\nuki /EFI/Linux/bootc/bootc_composefs-{files}.efi\n"

    # -- the folder is written back after the rename --
    with tempfile.TemporaryDirectory() as d:
        entry(os.path.join(d, "bootc_x-0.conf"), whole)
        calls, was = [], (globals().get("sync_folder"), os.open, os.rename)

        def opened(path, *a, **k):
            if path == d:
                calls.append("open")
            return was[1](path, *a, **k)

        def renamed(*a):
            calls.append("rename")
            was[2](*a)
        try:
            os.open, os.rename = opened, renamed
            globals()["sync_folder"] = lambda fd: calls.append("sync")
            count_entry(d, files)
        finally:
            os.open, os.rename = was[1], was[2]
            globals().pop("sync_folder") if was[0] is None else globals().update(sync_folder=was[0])
        check("points: an entry is counted with the folder opened before the rename, then synced",
              lambda: calls == ["open", "rename", "sync"])
    calls = []
    was = os.fsync
    try:
        os.fsync = lambda fd: calls.append("fsync")
        check("points: the whole file system first, then the folder", lambda: sync_folder(7, lambda fd: calls.append("syncfs"))
              or calls == ["syncfs", "fsync"])
    finally:
        os.fsync = was

    # -- marked good (boot good) --
    with tempfile.TemporaryDirectory() as d:
        vars_, entries = os.path.join(d, "vars"), os.path.join(d, "loader", "entries")
        os.mkdir(vars_)
        os.makedirs(entries)

        def marked(counted_as, there, synced=None):
            """(the names left, what was synced or the refusal)."""
            for n in os.listdir(entries):
                os.unlink(os.path.join(entries, n))
            for n in there:
                with open(os.path.join(entries, n), "w") as f:
                    f.write(n)
            with open(os.path.join(vars_, f"LoaderBootCountPath-{LOADER_GUID}"), "wb") as f:
                f.write(b"\x07\0\0\0" + (f"\\loader\\entries\\{counted_as}\0").encode("utf-16-le"))
            seen = []
            # The entries are beside our boot images, which a shared EFI partition has not.
            was = {n: globals()[n] for n in ("boot_path", "esp_path")}
            globals().update(boot_path=lambda: d, esp_path=lambda: os.path.join(d, "shared"))
            try:
                boot_good(vars_, sync=lambda fd: seen.append(sorted(os.listdir(entries))))
            except Stop as e:
                return sorted(os.listdir(entries)), e.code
            finally:
                globals().update(was)
            return sorted(os.listdir(entries)), seen

        for what, counted_as, there, want in (
                ("the counter goes, and the sync comes after the rename", "a-1+2-1.conf", ["a-0.conf", "a-1+2-1.conf"],
                 (["a-0.conf", "a-1.conf"], [["a-0.conf", "a-1.conf"]])),
                ("one that was marked bad meanwhile", "a+2-1.conf", ["a+0-1.conf"], (["a.conf"], [["a.conf"]])),
                ("one marked good before", "a+2-1.conf", ["a.conf"], (["a.conf"], [["a.conf"]])),
                ("a good one is never written over", "a+2-1.conf", ["a+2-1.conf", "a.conf"],
                 (["a+2-1.conf", "a.conf"], [["a+2-1.conf", "a.conf"]])),
                ("no entry: refused", "a+2-1.conf", ["b.conf"], (["b.conf"], 1)),
                ("a name with no counter: refused", "a.conf", ["a.conf"], (["a.conf"], 1))):
            check(f"good: {what}", lambda c=counted_as, t=there, w=want: marked(c, t) == w)

    # -- a staged entry that cannot be read --
    for what, text, marked, gone in (("an empty one", "", False, True), ("half of one", "title x\nversion 1\n", False, True),
                                     ("a whole one", whole, False, False), ("an empty one, a version staged", "", True, False)):
        with tempfile.TemporaryDirectory() as d:
            folder, mark = os.path.join(d, "entries.staged"), os.path.join(d, "staged-deployment")
            os.mkdir(folder)
            entry(os.path.join(folder, "bootc_x-0.conf"), text)
            entry(os.path.join(folder, "bootc_x-1.conf"), whole)
            if marked:
                entry(mark, "")
            with contextlib.redirect_stdout(io.StringIO()):
                _ok(lambda: drop_broken_staged(folder, mark))
            check(f"points: at a start, staged entries with {what}: {'removed' if gone else 'left'}",
                  lambda: os.path.isdir(folder) != gone)

    # -- what is still to come stays until it is reached or left --
    def dep(r, rv, s=None, sv=None, k=None):
        return {n: d and {"digest": d, "image": "i", "version": x, "timestamp": None, "files": None}
                for n, d, x in (("running", r, rv), ("staged", s, sv), ("kept", k, V[10]))}
    then = {"version": V[30], "digest": G}
    b = dep(F, V[20], k=A)
    rec = record_staging(empty_record(), dep(A, V[10]), F, "r/os:latest", "hand", when, then)
    going = record_staging(rec, b, G, "r/os:latest", "auto", when)
    check("points: staging the newest keeps what is still to come", lambda: going["then"] == dict(then, after=F))
    check("points: ... a failed staging too", lambda: notice(going, b, False, when)[0]["then"]["digest"] == G)
    check("points: ... until it is staged", lambda: "then" not in notice(going, dep(F, V[20], G, V[30]), False, when)[0])
    check("points: ... or a later one is", lambda: "then" not in notice(going, dep(F, V[20], H, V[40]), False, when)[0])
    check("points: the older version chosen once in the boot menu leaves it",
          lambda: notice(rec, dep(A, V[10], k=F), True, when)[0]["then"]["digest"] == G)

    class Kept:
        def __init__(self, rec):
            self.rec = rec

        def read(self):
            return self.rec, None

        def write(self, rec):
            self.rec = check_record(json.loads(json.dumps(rec)))

    def then_run(records, failures, good=True, stopped=False):
        ran, slept = [], []

        def current(records):
            new = notice(records.read()[0], b, False, when)[0]
            records.write(new)
            return new

        def update(form, to, records):
            ran.append(form)
            records.write(record_staging(records.read()[0], b, G, "r/os:latest", form, when))
            if stopped:
                raise Stopped("stopped")
            if len(ran) <= failures:
                raise Stop(1, "cut")
        with contextlib.redirect_stdout(io.StringIO()):
            code = run_then(records, slept.append, contextlib.nullcontext, update, current, lambda records: good)
        return code, len(ran), slept
    records = Kept(rec)
    check("points: --then tries again after a staging that began and failed",
          lambda: then_run(records, 2) == (0, 3, [60, 120]))
    records = Kept(rec)
    then_run(records, 99)
    check("points: ... and the next start still knows", lambda: records.rec["then"]["digest"] == G)
    check("points: --then ends at once when asked to stop", lambda: then_run(Kept(rec), 0, stopped=True) == (0, 1, []))
    check("points: --then stages nothing while the version in between is not known good",
          lambda: then_run(Kept(rec), 0, good=False) == (0, 0, []))

    # -- a stop while the updater runs is not a failure like another --
    def stop_of(cmd):
        try:
            staged(cmd, quiet=True)
        except Stop as e:
            return type(e).__name__
        return "none"
    check("points: a stop while the updater runs", lambda: stop_of(["sh", "-c", "kill -TERM $PPID; sleep 30"]) == "Stopped")
    check("points: ... seen even when the updater has ended first",
          lambda: stop_of(["sh", "-c", "kill -TERM $PPID; exit 1"]) == "Stopped")

    # -- the step before a staging over the one in between --
    def good_step(form, counted=False, good=False, r=F):
        c = {"form": form, "record": rec, "records": None, "dep": dep(r, V[20]), "counted": lambda: counted,
             "good": lambda records: good}
        try:
            step_good(c)
        except Stop as e:
            return e.code
        return "on"
    check("points: over a version in between that is not known good: nothing", lambda: (good_step("auto"), good_step("hand")) == (0, 1))
    check("points: ... a good one, or a counted start (step_trial's): goes on",
          lambda: good_step("auto", good=True) == "on" and good_step("auto", counted=True) == "on"
          and good_step("auto", r=A) == "on" and step_good in STEPS)
    seen = []
    was = {n: globals()[n] for n in ("not_good_yet", "signed_in")}
    try:
        globals().update(not_good_yet=lambda records: ["the account service does not answer"], signed_in=lambda: False)

        class NoDisplays:
            def read_displays(self):
                return {}
        with contextlib.redirect_stdout(io.StringIO()):
            proved = boot_check(NoDisplays(), 0, seen.append)
        check("points: a start that never proves good is given up on, after the limit", lambda: proved is False)
    finally:
        globals().update(was)

    # -- back while --then downloads --
    for active, got in ((True, True), (False, False)):
        calls = []
        with tempfile.TemporaryDirectory() as d:
            lock = open_lock(os.path.join(d, "lock"))
            with contextlib.redirect_stdout(io.StringIO()):
                ended = end_then(lock, lambda u: active, calls.append)
            check(f"points: back with --then {'running: stops it and takes the lock' if active else 'not running: busy'}",
                  lambda: ended is got and calls == [THEN_UNIT] * active)
            os.close(lock)

    # -- --again with a download does not pass the one in between --
    left = {"digest": G, "image": "r.example/os:latest", "version": V[30], "since": when, "went_back_to": A,
            "how": "back", "reason": None, "login_uid": None}
    images = {}
    for n, steps in ((20, None), (30, V[20])):
        labels = {rouge_version.LABEL: V[n], "org.opencontainers.image.variant": "test"}
        if steps:
            labels[rouge_version.STEPS_LABEL] = steps
        cfg = json.dumps({"architecture": "arm64", "config": {"Labels": labels}}).encode()
        images[n] = (json.dumps({"config": {"digest": sha256(cfg)}, "layers": [{"size": 10}]}).encode(), cfg)
    left["digest"] = sha256(images[30][0])

    def again(running):
        repo = "r.example/os"
        held = {f"docker://{repo}@{left['digest']}": images[30][0], f"docker://{repo}:{V[20]}": images[20][0]}
        configs = {f"docker://{repo}@{sha256(m)}": c for m, c in images.values()}
        out_, wrote = {}, Kept(empty_record())

        def stage(c):
            out_.update(digest=c["digest"], then=c.get("then"), form=c["form"])

        def room(c):
            c["room"] = None
        was = {n: globals()[n] for n in ("state", "on_trial", "AGAIN_STEPS", "followed", "variant")}
        d_ = {"running": {"digest": A, "image": "i", "version": running, "files": None}, "staged": None, "kept": None}

        def read(c):
            c["read"], c["read_config"], c["arch"] = held.__getitem__, configs.__getitem__, "arm64"
        steps = [read if s is step_room else s for s in was["AGAIN_STEPS"]]
        steps.insert(0, read)
        steps[steps.index(step_stage)] = stage
        try:
            globals().update(state=lambda records, form: (None, d_, False, dict(empty_record(), set_aside=left)),
                             on_trial=lambda: False, followed=lambda status: ("registry", repo + ":latest"),
                             variant=lambda path=None: "test", AGAIN_STEPS=steps)
            with contextlib.redirect_stdout(io.StringIO()) as said:
                run_again(wrote)
        finally:
            globals().update(was)
        return out_, wrote.rec, said.getvalue()
    got, wrote, said = again(V[10])
    check("points: --again with a download installs the one in between first, and the version stays set aside",
          lambda: got["digest"] == sha256(images[20][0]) and got["then"] is None and wrote["set_aside"] == left
          and "rouge-update --again" in said)
    got, wrote, said = again(V[20])
    check("points: ... and on it, --again installs the version set aside",
          lambda: got["digest"] == left["digest"] and wrote["set_aside"] is None)


    # -- back during a trial closes nothing as later --
    aside_x = dict(left, digest=H, version=V[20])
    held = dict(empty_record(), set_aside=aside_x)
    on_b = dep(F, V[30], k=A)
    for trial, kept, gone in ((True, [H], []), (False, [], [H])):
        calls, wrote = [], Kept(held)
        was = {n: globals()[n] for n in ("bootc_status", "deployments", "on_trial", "ready_bundle", "rollback")}
        try:
            globals().update(bootc_status=dict, deployments=lambda status: (on_b, False), on_trial=lambda: trial,
                             ready_bundle=lambda x: None, rollback=lambda: calls.append("rollback"))
            with contextlib.redirect_stdout(io.StringIO()):
                run_back(wrote)
        finally:
            globals().update(was)
        check(f"points: back {'during a trial keeps' if trial else 'from a good version closes'} an earlier one set aside",
              lambda: [x["digest"] for x in wrote.rec.get("also_set_aside", [])] == kept
              and [x["digest"] for x in wrote.rec["history"]] == gone and calls == ["rollback"])

    # -- the fallback keeps the reason, whatever bootc says is queued --
    for queued in (True, False):
        start = record_staging(empty_record(), dep(A, V[10]), F, "r/os:latest", "hand", when)
        wrote, calls = Kept(start), []
        ran = dep(A, V[10], k=F)
        ran["running"]["files"], ran["kept"]["files"] = "c" * 128, files
        was = {n: globals()[n] for n in ("bootc_status", "deployments", "on_trial", "ready_bundle", "rollback", "say")}
        with tempfile.TemporaryDirectory() as d:
            entry(os.path.join(d, "bootc_x-0+0-3.conf"), whole)
            try:
                globals().update(bootc_status=dict, deployments=lambda status: (ran, queued), on_trial=lambda: False,
                                 ready_bundle=lambda x: None, rollback=lambda: calls.append("rollback"),
                                 say=lambda level, message: None)
                with contextlib.redirect_stdout(io.StringIO()):
                    boot_fallback(wrote, d)
            finally:
                globals().update(was)
        check(f"points: the fallback says why, with a rollback {'queued' if queued else 'not queued'}",
              lambda: wrote.rec["set_aside"]["digest"] == F and wrote.rec["set_aside"]["reason"] == "did not start"
              and calls == ["rollback"] * queued)
        # Until that is done, the version given up waits to be set aside, and
        # nothing is installed.
        with tempfile.TemporaryDirectory() as d:
            entry(os.path.join(d, "bootc_x-0+0-3.conf"), whole)
            was = deployments
            try:
                globals().update(deployments=lambda status: (ran, queued))

                class Holds:
                    def __init__(self, rec):
                        self.rec = rec

                    def read(self):
                        return self.rec, None
                before, after = (fallback_pending(Holds(r), d, dict) for r in (start, record_failed(start, ran, when)))
            finally:
                globals().update(deployments=was)
        check(f"points: pending until recorded, and while a rollback is queued ({queued})",
              lambda: before and after is queued)

    # -- systemctl and bootctl are not waited for without an end --
    asked = []

    def hangs(cmd, **k):
        asked.append(k.get("timeout"))
        raise subprocess.TimeoutExpired(cmd, k.get("timeout"))
    was_run, was_var = subprocess.run, globals()["efivar"]
    try:
        subprocess.run = hangs
        globals()["efivar"] = lambda name, efivars=None: "x"
        check("points: systemctl not answering is not known", lambda: unit_active("x.service") is None and asked[-1] > 0)
        check("points: ... then a counted start is on trial", lambda: on_trial() is True)
        with contextlib.redirect_stdout(io.StringIO()) as said:
            ended = _ok(remove_default)
        check("points: bootctl not answering: said, and no wait without end",
              lambda: ended and "could not be removed" in said.getvalue() and asked[-1] > 0)
    finally:
        subprocess.run = was_run
        globals()["efivar"] = was_var
    calls = []
    with tempfile.TemporaryDirectory() as d:
        lock = open_lock(os.path.join(d, "lock"))
        with contextlib.redirect_stdout(io.StringIO()):
            ended = end_then(lock, lambda u: None, calls.append)
        os.close(lock)
    check("points: back, not known whether --then runs: it is stopped", lambda: ended is True and calls == [THEN_UNIT])

    # -- the note of the displays is read once the storage is there --
    mounted = [False]

    class Later:
        def read_displays(self):
            return {"0": {"id": "1", "driver": "d"}} if mounted[0] else {}

    def later(seconds):
        mounted[0] = True
        waited_.append(seconds)
        if len(waited_) > 5:
            raise StopIteration
    waited_ = []
    was = {n: globals()[n] for n in ("machine_mounted", "MACHINE", "signed_in", "unit_active", "bounded", "displays", "say")}
    with tempfile.TemporaryDirectory() as d:
        try:
            globals().update(machine_mounted=lambda: mounted[0], MACHINE=d, signed_in=lambda: False,
                             unit_active=lambda u: True, bounded=lambda *a, **k: (0, b"", ""),
                             displays=lambda: {"0": {"id": "1", "driver": None}}, say=lambda level, message: None)
            with contextlib.redirect_stdout(io.StringIO()):
                try:
                    good = boot_check(Later(), 10 ** 6, later)
                except StopIteration:
                    good = False
        finally:
            globals().update(was)
    check("points: a driver noted is asked for, when the storage comes late", lambda: good is False)


def self_test_strangers(check):
    """An entry that is not ours, or ours and damaged, when bootc cannot say
    anything."""
    import tempfile
    ours = "title x\nversion 1\nsort-key bootc-x-0\nuki /EFI/Linux/bootc/bootc_composefs-" + "a" * 128 + ".efi\n"

    def put(path, content):
        with open(path, "w") as f:
            f.write(content)

    def got(path):
        with open(path) as f:
            return f.read()

    with tempfile.TemporaryDirectory() as d:
        entries, staged_ = os.path.join(d, "entries"), os.path.join(d, "entries.staged")
        aside = os.path.join(d, "entries.aside")
        os.mkdir(entries)
        os.mkdir(staged_)
        os.mkdir(aside)
        put(os.path.join(entries, "bootc_x-1.conf"), ours)
        put(os.path.join(entries, "bootc_x-0.conf"), ours.replace("version 1\n", ""))
        put(os.path.join(entries, "renamed-by-hand.conf"), ours.replace("version 1", "version\t1"))
        put(os.path.join(entries, "other.conf"), "title other\nefi /EFI/other.efi\n")
        put(os.path.join(entries, "other-whole.conf"), "title w\nversion 2\nlinux /vmlinuz\n")
        put(os.path.join(entries, "empty.conf"), "")
        put(os.path.join(staged_, "empty.conf"), "staged")
        put(os.path.join(entries, "notes.txt"), "")
        put(os.path.join(aside, "other.conf"), "from before")
        before = sorted(os.listdir(entries))
        asked = []

        def bootc(cmd, *a, **k):
            asked.append(cmd)
            bad = [n for n in os.listdir(entries) if n in ("other.conf", "empty.conf", "other-whole.conf")]
            return (1, b"", b"Parsing bls config") if bad else (0, b"{}", b"")

        was = {n: globals()[n] for n in ("bounded", "ENTRIES", "STAGED_ENTRIES", "MAY_MOVE")}
        globals().update(bounded=bootc, ENTRIES=entries, STAGED_ENTRIES=staged_, MAY_MOVE=False)
        try:
            said = _err(bootc_status)
            check("strangers: a run that may not move them leaves all", lambda: sorted(os.listdir(entries)) == before)
            check("strangers: ... and names them", lambda: "other.conf is not one of this system's" in said.replace(
                entries + os.sep, "") and "Parsing bls config" in said)
            check("strangers: ... a damaged one of ours is told from them",
                  lambda: f"{os.path.join(entries, 'bootc_x-0.conf')} is damaged" in said
                  and f"{os.path.join(entries, 'renamed-by-hand.conf')} is damaged" in said
                  and "bootc_x-1.conf" not in said)
            globals()["MAY_MOVE"] = True
            out = io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
                answered = _ok(bootc_status)
            check("strangers: a run that may, gets bootc's answer", lambda: answered)
            check("strangers: ... ours stay where and as they are, the damaged ones too",
                  lambda: sorted(os.listdir(entries)) == ["bootc_x-0.conf", "bootc_x-1.conf", "notes.txt",
                                                          "renamed-by-hand.conf"]
                  and got(os.path.join(entries, "bootc_x-0.conf")) == ours.replace("version 1\n", ""))
            check("strangers: ... the others are kept aside, none written over",
                  lambda: sorted(os.listdir(aside)) == ["empty.conf", "empty.conf.1", "other-whole.conf", "other.conf",
                                                        "other.conf.1"]
                  and got(os.path.join(aside, "other.conf")) == "from before"
                  and got(os.path.join(aside, "empty.conf.1")) == "staged")
        finally:
            globals().update(was)

    with tempfile.TemporaryDirectory() as d:
        entries = os.path.join(d, "entries")
        os.mkdir(entries)
        put(os.path.join(entries, "other.conf"), "")
        was = {n: globals()[n] for n in ("bounded", "ENTRIES", "STAGED_ENTRIES", "MAY_MOVE")}
        globals().update(bounded=lambda *a, **k: (0, b"{}", b""), ENTRIES=entries,
                         STAGED_ENTRIES=entries + ".staged", MAY_MOVE=True)
        try:
            _ok(bootc_status)
            check("strangers: where bootc answers, nothing is moved", lambda: os.listdir(entries) == ["other.conf"])
        finally:
            globals().update(was)


def self_test_empty_entries(check):
    """An empty entry of ours: moved once another names the version that runs;
    what status says of those moved, and `back` where no second version is
    left."""
    import contextlib
    import tempfile
    run, kept = "a" * 128, "b" * 128

    def entry(files):
        return f"title x\nversion 1\nuki /EFI/Linux/bootc/bootc_composefs-{files}.efi\n"

    for what, there, odd, answers, gone, noted in (
            ("beside the running and the kept one", [run, kept], "", False, True, False),
            ("beside the running one only", [run], "", False, True, True),
            ("beside the kept one only (it may be the running one's)", [kept], "", False, False, False),
            ("with one byte in it", [run, kept], "x", False, False, False),
            ("where bootc answers", [run, kept], "", True, False, False)):
        with tempfile.TemporaryDirectory() as d:
            entries = os.path.join(d, "entries")
            os.mkdir(entries)
            for i, files in enumerate(there):
                with open(os.path.join(entries, f"bootc_x-{i}.conf"), "w") as f:
                    f.write(entry(files))
            empty = os.path.join(entries, "bootc_x-9.conf")
            with open(empty, "w") as f:
                f.write(odd)

            def bootc(*a, **k):
                return (0, b"{}", b"") if answers or not os.path.exists(empty) else (1, b"", b"Parsing bls config")

            was = {n: globals()[n] for n in ("bounded", "ENTRIES", "STAGED_ENTRIES", "MAY_MOVE", "running_files")}
            globals().update(bounded=bootc, ENTRIES=entries, STAGED_ENTRIES=entries + ".staged", MAY_MOVE=True,
                             running_files=lambda: run)
            try:
                with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                    _ok(bootc_status)
                    line, note = aside_line(), no_kept_note()
                check(f"empty entry {what}: {'moved' if gone else 'left'}",
                      lambda: os.path.exists(empty) != gone)
                check(f"empty entry {what}: status {'names it' if gone else 'says nothing'}",
                      lambda: (line is not None and line.endswith(": bootc_x-9.conf")
                               and os.path.join(d, "entries.aside") in line) if gone else line is None)
                check(f"empty entry {what}: {'says no going back until an update' if noted else 'no such word'}",
                      lambda: note == (NO_KEPT if noted else None))
                if noted:
                    status = {"status": {"booted": {"image": {"imageDigest": "sha256:" + "c" * 64},
                                                    "composefs": {"verity": run}}}}
                    globals()["bounded"] = lambda *a, **k: (0, json.dumps(status).encode(), b"")

                    class Records_:
                        def write(self, rec):
                            pass

                    Records_.read = lambda self: (empty_record(), None)
                    with contextlib.redirect_stdout(io.StringIO()):
                        said = _err(lambda: run_back(Records_()))
                    check("empty entry: back with one entry left answers in our words",
                          lambda: said == "There is no previous version on this computer to go back to.\n" + NO_KEPT)
            finally:
                globals().update(was)


def _ok(f):
    """True when f() returns, False when it raises (the self-test's checks)."""
    try:
        f()
    except Exception:  # noqa: BLE001
        return False
    return True


def _err(f):
    try:
        f()
    except Exception as e:  # noqa: BLE001
        return str(e)
    return ""


if RUN_AS == "__main__":
    sys.exit(self_test(sys.argv[1:] == ["keep-screen"]))
