#!/usr/bin/env python3
"""The guest side of the trial (T1954): a small app with a 32-bit program in it, installed and started
as a person does it, in the sandbox of the image's own Flatpak. Run as root in the test machine:

    guest.py USER

Prints one JSON object, [name, held, what was seen] for each step."""
import glob
import json
import os
import subprocess
import sys
import time
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402
import fg  # noqa: E402

guest_lib.test_machine_only()
USER = sys.argv[1]
# /var is a small memory disk in the test machine, so the work lies on the trial's own disk.
DISK, TRANSLATOR = "/run/t32/disk", "/run/t32/translator"
WORK = f"{DISK}/work"
ONE, ASKS, WINE = "org.rouge.Test.Old32", "org.rouge.Test.Old32Asks", "org.rouge.Test.Wine32"
REGISTER = "/proc/sys/fs/binfmt_misc"
OUT = []


def note(name, held, saw):
    OUT.append([name, bool(held), saw])


def refused(out):
    """The program did not run, and the output says why: ended by the filter's signal, or the shell found no
    loader for it. Nothing else counts: an app that never started says nothing about its programs."""
    return "hello from" not in out and ("rc=159" in out or "cannot execute" in out or "required file not found" in out)


def app(app_id, files, command, context="", script=""):
    """One app of the test repository, with these files below /app. With a script, that is its command, and it has an entry."""
    arch = fg.sh("flatpak --default-arch")[1]
    d = f"{WORK}/{app_id}"
    fg.sh(f"mkdir -p {d}/export/share/applications && cp -a {files} {d}/files")
    with open(f"{d}/metadata", "w") as f:
        f.write(f"[Application]\nname={app_id}\nruntime={fg.RUNTIME}/{arch}/1\nsdk={fg.RUNTIME}/{arch}/1\ncommand={command}\n\n"
                f"[Environment]\nX32ROOT=/app/root32\nLD_LIBRARY_PATH=/app/root32/lib\n\n{context}")
    if script:
        with open(f"{d}/files/bin/{command}", "w") as f:
            f.write(script)
        os.chmod(f"{d}/files/bin/{command}", 0o755)
        with open(f"{d}/export/share/applications/{app_id}.desktop", "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nName=Old program\nExec={command}\n")
    key = next(l.split(":")[9] for l in fg.sh(f"gpg --homedir {WORK}/repo/gnupg --batch --with-colons --list-secret-keys")[1].splitlines() if l.startswith("fpr:"))
    return fg.sh(f"flatpak build-export --gpg-sign={key} --gpg-homedir={WORK}/repo/gnupg {WORK}/repo/repo {d} stable && "
                 f"flatpak build-update-repo --gpg-sign={key} --gpg-homedir={WORK}/repo/gnupg {WORK}/repo/repo && chmod -R a+rX {WORK}/repo/repo", timeout=900)


def run(app_id, command, timeout=120, options=""):
    """A command in the app's sandbox, started from the person's session."""
    return fg.as_user(USER, f"timeout {timeout - 20} flatpak run {options} --command=sh {app_id} -c '{command}'", timeout=timeout)


def install(app_id):
    return fg.as_user(USER, f"flatpak install --user -y --noninteractive rouge-trial {app_id}", timeout=900)


def cases(name, prefix):
    """The small programs, each in a sandbox of its own."""
    rc, out = run(ONE, f"{prefix}/app/bin/t32d hello; echo rc=$?")
    note(f"{name}: a 32-bit program with a C library of its own runs", "hello from a 32-bit program (i686)" in out and "rc=0" in out, [rc, out])
    rc, out = run(ONE, f"{prefix}/app/bin/t32s hello; echo rc=$?")
    note(f"{name}: a static one runs", "hello from a 32-bit program (i686)" in out and "rc=0" in out, [rc, out])
    rc, out = run(ONE, f"{prefix}/app/bin/t32d raw; echo rc=$?")
    note(f"{name}: a request by the old instruction is answered", "the right number" in out and "rc=0" in out, [rc, out])
    for m in ("signals", "threads", "storm"):
        rc, out = run(ONE, f"{prefix}/app/bin/t32d {m}; echo rc=$?")
        note(f"{name}: {m}", f"{m}: 0 faults" in out and "rc=0" in out, [rc, out])
    rc, out = run(ONE, f"{prefix}/app/bin/t32d starter /app/bin/game64 exit 5; echo rc=$?")
    note(f"{name}: a 32-bit starter starts a 64-bit game and passes its result on", "game: 64-bit" in out and "ended with 5" in out and "rc=5" in out, [rc, out])
    rc, out = run(ONE, f"{prefix}/app/bin/t32d starter /app/bin/game64 leave /tmp/late; echo rc=$?; read x < /tmp/late; echo $x")
    note(f"{name}: it waits for the game's own children", "ended with 42" in out and "rc=42" in out and out.rstrip().endswith("late"), [rc, out])


def wine(prefix):
    w = "/app/root32/usr/lib/wine"
    lead = (f"export LD_LIBRARY_PATH=/app/root32/usr/lib/i386-linux-gnu WINEARCH=win32 WINEDEBUG=-all WINEDLLOVERRIDES=mscoree,mshtml= WINEPATH=\"Z:\\app\" WINEPREFIX=$XDG_DATA_HOME/w "
            f"WINESERVER={w}/wineserver; ")
    rc, out = run(WINE, lead + f"{prefix}{w}/wine wineboot -i; echo boot=$?; {prefix}{w}/wine /app/w.exe; echo rc=$?", timeout=400)
    return "32-bit Windows program: 8 threads counted 8000" in out and "rc=9" in out, [rc, out[-1500:]]


def main():
    fg.sh(f"mkdir -p {DISK} && chmod 755 /run/t32; modprobe -q ext4")
    note("the trial's disk is there", fg.sh(f"mount /dev/disk/by-id/virtio-t32 {DISK} && mkdir -p {WORK} && chmod 755 {DISK} {WORK}")[0] == 0, os.listdir(DISK))
    session = fg.manager(USER)
    note("the person is signed in, with a session of their own", session["state"] == "active" and session["env_rc"] == 0, [session["start"], session["state"], session["env_rc"]])
    rel = os.uname().release
    note("the kernel has what it takes", True, fg.sh(f"grep -E 'IA32_EMULATION|BINFMT_MISC|X86_X32_ABI|MODIFY_LDT|GENERIC_ENTRY|EXT4_FS=' /usr/lib/modules/{rel}/config; "
                                                    f"uname -r; flatpak --version; df -h /var/tmp /run {DISK} /home/{USER} | cut -c1-100; grep -c multiarch /usr/share/rouge/flatpak/ceiling; mount | grep binfmt")[1])
    note("outside a sandbox, nothing of ours", True, fg.sh(f"{DISK}/app/bin/t32s hello; echo rc=$?")[1])
    note("the repository", fg.sh(f"bash {os.path.dirname(os.path.abspath(__file__))}/flatpak-repo.sh {WORK}/repo", timeout=600)[0] == 0, "")
    small = f"{DISK}/app"
    # Its command is a script of its own, which names the translator, a file of the app.
    r = app(ONE, small, "hello32", script="#!/bin/sh\n/app/bin/xlat /app/bin/t32d hello > $XDG_DATA_HOME/said 2>&1\necho rc=$? >> $XDG_DATA_HOME/said\n")
    note("the app", r[0] == 0, r[1][-300:])
    note("an app that asks for the old door", app(ASKS, small, "sh", "[Context]\nfeatures=multiarch;\n")[0] == 0, "")
    note("the person adds the source", fg.as_user(USER, f"flatpak remote-add --user --gpg-import={WORK}/repo/key.gpg rouge-trial file://{WORK}/repo/repo")[0] == 0, "")
    for i in (ONE, ASKS):
        rc, out = install(i)
        note(f"installed: {i}", rc == 0, out[-400:])

    # 1. Without the translator.
    for i in (ONE, ASKS):
        for p in ("t32s", "t32d"):
            rc, out = run(i, f"/app/bin/{p} hello; echo rc=$?")
            note(f"without the translator, {i}: {p} does not run", refused(out), [rc, out])
    # The loader's own path is not in the runtime, so the dynamic one is also started through its loader.
    rc, out = run(ONE, "/app/root32/lib/ld-linux.so.2 --library-path /app/root32/lib /app/bin/t32d hello; echo rc=$?")
    note("without the translator: the dynamic one, through its loader, is killed", "hello from" not in out and "rc=159" in out, [rc, out])

    # 2. The app's own script names the translator, which is one of its files.
    cases("named by the app", "/app/bin/xlat ")
    entry = glob.glob(f"/home/{USER}/config/flatpak/exports/share/applications/{ONE}.desktop")
    line = next((l[5:].strip() for l in open(entry[0]) if l.startswith("Exec=")), "") if entry else ""
    said = f"/home/{USER}/apps/{ONE}"
    rc, out = fg.as_user(USER, line or "false")
    saw = fg.sh(f"find {said} /home/{USER}/.var/app/{ONE} -name said -exec cat {{}} +")[1]
    note("started by its entry in the person's list of apps", "hello from a 32-bit program (i686)" in saw and "rc=0" in saw, [line, rc, out[-300:], saw])

    # 3. Registered with the kernel, once for the computer; the translator lies outside every sandbox.
    fg.sh(f"cp {DISK}/app/bin/xlat {TRANSLATOR} && chmod 755 {TRANSLATOR}")
    fg.sh(f"mountpoint -q {REGISTER} || mount -t binfmt_misc binfmt_misc {REGISTER}")
    before = run(ONE, "for f in /proc/sys/fs/binfmt_misc/*; do echo $f; done")
    magic = ":t32:M::\\x7fELF\\x01\\x01\\x01\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x00\\x02\\x00\\x03\\x00:" \
            "\\xff\\xff\\xff\\xff\\xff\\xff\\xff\\x00\\xff\\xff\\xff\\xff\\xff\\xff\\xff\\xff\\xfe\\xff\\xff\\xff:" + TRANSLATOR + ":PF"
    with open(f"{REGISTER}/register", "w") as f:
        f.write(magic)
    note("registered for 32-bit programs", os.path.exists(f"{REGISTER}/t32"), fg.sh(f"cat {REGISTER}/t32")[1])
    note("what the app sees of the registration", True, {"before": before, "after": run(ONE, "for f in /proc/sys/fs/binfmt_misc/*; do echo $f; done; [ -e /run/t32/translator ] && echo sees the translator || echo no translator in here")})
    cases("registered", "")
    rc, out = run(ASKS, "/app/bin/t32d hello; echo rc=$?")
    note("registered: the app that asks for the old door gets the translator too", "(i686)" in out and "rc=0" in out, [rc, out])
    rc, out = fg.sh(f"X32ROOT={DISK}/app/root32 LD_LIBRARY_PATH={DISK}/app/root32/lib {DISK}/app/bin/t32d hello; echo rc=$?")
    note("registered: outside a sandbox too", "(i686)" in out, [rc, out])

    # 4. Wine's old kind, with a 32-bit Linux side.
    if os.path.isdir(f"{DISK}/wine/root32"):
        t0 = time.time()
        made = app(WINE, f"{DISK}/wine", "sh")
        rc, out = install(WINE)
        note("installed: Wine", made[0] == 0 and rc == 0, [made[1][-300:], out[-300:], round(time.time() - t0)])
        for name, prefix in (("registered", ""), ("named by the app", "/app/bin/xlat ")):
            t0 = time.time()
            held, saw = wine(prefix)
            note(f"{name}: a 32-bit Windows program in Wine", held, saw + [round(time.time() - t0)])
            fg.as_user(USER, f"flatpak kill {WINE}")
            fg.sh(f"rm -rf /home/{USER}/apps/{WINE}/*")

    # 5. Taken back: as before.
    with open(f"{REGISTER}/t32", "w") as f:
        f.write("-1")
    rc, out = run(ONE, "/app/bin/t32s hello; echo rc=$?")
    note("taken back: the program is killed again", "hello from" not in out and "rc=159" in out, [rc, out])
    note("what the journal says of a killed one", True, fg.sh("journalctl -b -k --no-pager -o cat | grep -a 'type=1326' | tail -3; journalctl -b --no-pager -o cat _TRANSPORT=audit | grep -a -i seccomp | tail -3")[1][-900:])


try:
    main()
except Exception:  # noqa: BLE001 - reported to the host
    note("the trial's own script", False, traceback.format_exc()[-2500:])
print(json.dumps({"steps": OUT}))
