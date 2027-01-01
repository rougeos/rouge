"""integrity_session.py: a person's session: graphics, the setup, two people, external disks. Part of
integrity.py, which lists its files."""
import base64
import contextlib
import importlib.util
import json
import lzma
import os
import re
import secrets
import shlex
import shutil
import socket
import tempfile
import threading
import time
import traceback

from integrity_lib import *  # noqa: E402,F401,F403
from integrity_play import cover_parts, press_key  # noqa: E402
import vmtest  # noqa: E402
import person_times  # noqa: E402


# A session of G26's that is ready and never says a frame is on the screen: the
# unit's own lines around it, a stand-in in the compositor's place. The main
# process says READY=1 itself: a child of it is in the login session's scope,
# not the unit's, and systemd does not hear it.
NO_FRAME = ("[Service]\nExecStart=\n"
            "ExecStart=/usr/bin/python3 -I -c \"import os,socket,signal; "
            "socket.socket(socket.AF_UNIX,socket.SOCK_DGRAM).sendto(b'READY=1',os.environ['NOTIFY_SOCKET']); "
            "signal.pause()\"\n")


def setup_starts(shell, name):
    """QEMU arguments that have the first setup's unit start `shell` where it
    starts the setup's program: the unit's own ExecStart line with only that
    changed, given to the machine as a drop-in (`name`), so that the two cannot
    drift apart."""
    unit = "rouge-setup-first.service"
    with open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "services/setup/units", unit)) as f:
        start = re.search(r"^ExecStart=.*$", f.read(), re.M).group()
    real = "--shell /usr/libexec/rouge-setup/program"
    if real not in start:
        raise RuntimeError(f"{unit} starts another program: {start}")
    start = start.replace(real, f"--shell {shell}")
    return smbios_cred(f"systemd.unit-dropin.{unit}~90-{name}", f"[Service]\nExecStart=\n{start}\n")


def t_setup():
    """G26 (task T1757): a new computer starts into the setup by itself. No
    developer's key, so the image's own screen rules decide; a drop-in has the
    setup's unit start the stand-in for its program
    (os/files/test-setup-standin), which enters what a credential tells it."""
    import base64
    title = "A new computer starts into its setup, and only then (TEST image)"
    crit = ("With the sign-in screen asked for and no account: the setup runs in its place with the stick's "
            "suggestions checked (a hostile file is {\"version\":1}), its user may set the language, keyboard, time "
            "zone and name and nothing else, and the lock screen's password check never answers it. A power cut with "
            "the recovery key on the screen brings the setup again, as do the program's death, the compositor's and a "
            "restart of the account service. Once confirmed it signs the person in, and ends only once their session "
            "runs; nothing of it is left (no progress, no stick's file, no process or session of its user) and the "
            "next start shows the sign-in screen. The word `shown` that the sign-in waits for is said by the desktop's "
            "compositor itself (T1934). Where a stand-in session does not say it, the try ends as failed at `frame`, "
            "the account stays and the person signs in at the sign-in screen, again on the compositor's own word. "
            "A sign-in that fails ends on the sign-in screen.")
    unit = "rouge-setup-first.service"
    progress = "/var/lib/rouge/area/services/rouge-setup"
    esp_file = "loader/rouge/setup.json"
    said = {"language": "fr_FR.UTF-8", "layout": "fr", "variant": "oss", "timeZone": "Europe/Paris",
            "hostname": "ada-computer", "user": "ada", "name": "Ada Test", "password": "correct-horse-battery-9"}
    stick = {"version": 1, "language": "fr_FR.UTF-8", "keyboard": {"layout": "fr", "variant": "oss"},
             "timeZone": "Europe/Paris", "accessibility": {"largerText": True, "lessMotion": False}}
    qsock = os.path.join(tempfile.mkdtemp(prefix="g26-"), "qmp.sock")
    base = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    base += smbios_cred("rouge.test.greeter", "1")
    base += setup_starts("/usr/libexec/rouge-test/setup-standin", "g26")
    ev, checks = [], {}
    t0 = time.time()

    def wait(v, test, seconds):
        return v.run(f"(for i in $(seq {seconds * 2}); do {test} && exit 0; sleep 0.5; done; exit 1)",
                     timeout=seconds + 60)[0] == 0

    def says(v, command):
        return v.run(command, timeout=120)[1].replace("\r", "").strip()

    # The setup's processes are in its login session's scope: their lines are
    # read by the name the unit gives its log, not by the unit.
    journal = "journalctl -b -t rouge-setup -o cat --no-pager"

    def log(v):
        out = says(v, f"journalctl -b -u {unit} -u rouge-setup-suggestions -u rouge-setup-over -u rouge-screen "
                      "-u rouge-accounts -u rouge-computer -o short-monotonic --no-pager | tail -50")
        ev.append(f"--- the journal\n{out}")
        out = says(v, f"{journal} | grep -a -e setup-standin -e Traceback -e Error -e shell | tail -30; "
                      f"echo \"progress: $(ls -A {progress} | tr '\\n' ' ')\"; systemctl --failed --no-legend --plain")
        ev.append(f"--- the setup's program\n{out}")

    d = overlay("G26")
    with os_root(d) as (_, _, esp):
        os.makedirs(os.path.join(esp, "loader", "rouge"), exist_ok=True)
        with open(os.path.join(esp, esp_file), "w") as f:
            f.write('{"version":1,"timeZone":"Europe/Paris","a":' + "[" * 2000)
    v = vm(d, "G26", extra_args=base + smbios_cred("rouge.test.setup", json.dumps({**said, "stop": "key"})))
    try:
        v.start()
        v.login(300)
        if v.run(f"test -e /usr/lib/systemd/system/{unit}")[0] != 0:
            v.poweroff()
            record("G26", title, crit, "recorded", "this image has no first start's setup")
            return
        checks["the setup comes by itself and gets as far as the key"] = \
            wait(v, f"{journal} | grep -qF 'the recovery key is on the screen'", 180)
        log(v)
        checks["in the sign-in screen's place"] = says(v, f"systemctl is-active {unit} rouge-greeter.service").split() == ["active", "inactive"]
        told = says(v, journal)
        checks["it is told where it runs and where its progress goes"] = \
            "ROUGE_SETUP=computer" in told and f"ROUGE_SETUP_PROGRESS={progress}" in told
        checks["a hostile file suggests nothing"] = says(v, "cat /run/rouge/setup/suggestions.json") == '{"version":1}'
        checks["the suggestions are the setup's to read"] = says(
            v, "stat -c %a:%U:%G /run/rouge/setup /run/rouge/setup/suggestions.json").split() == \
            ["750:rouge-setup:rouge-setup", "640:rouge-setup:rouge-setup"]
        checks["its progress is its own"] = says(v, f"stat -c %a:%U {progress}; ls {progress}").split() == \
            ["700:rouge-setup", "progress.json"]
        wait(v, f"grep -qF {said['hostname']} {CA_LIST}", 30)
        kept = says(v, f"cat {CA_LIST}")
        try:
            got = json.loads(kept)["kept"]
        except (ValueError, KeyError):
            got = {}
        checks["the four settings are kept"] = got == {"language": said["language"], "timeZone": said["timeZone"],
                                                      "keyboard": {"layout": "fr", "variant": "oss"}, "name": said["hostname"]}
        ev.append(f"--- kept: {kept}")
        # A good file, as the stick writes it.
        v.run("mkdir -p /run/g26 && mount /dev/vda1 /run/g26", check=True)
        push = base64.b64encode(json.dumps(stick).encode()).decode()
        v.run(f"echo {push} | base64 -d > /run/g26/{esp_file} && umount /run/g26", check=True)
        for again in range(5):
            v.run("systemctl restart rouge-setup-suggestions.service", check=True)
            try:
                offered = json.loads(says(v, "cat /run/rouge/setup/suggestions.json"))
            except ValueError:
                offered = None
            if offered == stick:
                break
            time.sleep(3)
        checks["what the stick was told is suggested"] = offered == stick
        ev.append(f"--- suggested after {again + 1} tries: {offered}; the ESP's mounts: {says(v, 'grep -a vda1 /proc/mounts')!r}")
        # The program itself: the compositor's command line names it too.
        program = "$(pgrep -o -f '^(/usr/bin/)?python3 /usr/libexec/rouge-test/setup-standin')"
        rule = []
        for action, want in (("locale1.set-locale", True), ("locale1.set-keyboard", True), ("timedate1.set-timezone", True),
                             ("hostname1.set-static-hostname", True),
                             # systemd's policy gives it with the static one.
                             ("hostname1.set-hostname", True),
                             ("timedate1.set-time", False), ("login1.reboot", False), ("systemd1.manage-units", False)):
            rc = v.run(f"pkcheck -a org.freedesktop.{action} -p {program}")[0]
            rule.append((action, rc, (rc == 0) == want))
        checks["its user may set those four and nothing else"] = all(ok for _, _, ok in rule)
        ev.append(f"--- the rule (action, pkcheck's status, as wanted): {rule}")
        processes = says(v, "ps -u rouge-setup -o args= | sort")
        ev.append(f"--- the processes of rouge-setup\n{processes}")
        wanted = (r"/usr/lib/systemd/systemd --user", r"\(sd-pam\)", r"/usr/libexec/rouge-compositor ",
                  r"\S*python3 /usr/libexec/rouge-test/setup-standin", r"\S*dbus-broker", r"\S*dbus-daemon ")
        checks["nothing runs beside the compositor, the program and what they need"] = \
            bool(processes) and all(any(re.match(w, line.strip()) for w in wanted) for line in processes.splitlines())
        ask = ("import socket; s = socket.socket(socket.AF_UNIX); s.settimeout(20); s.connect('/run/rouge/accounts-check'); "
               "print('answered', s.recv(100))")
        for who in ("rouge-setup", "rouge-greeter"):
            out = says(v, f'setpriv --reuid=$(id -u {who}) --regid=$(id -g {who}) --clear-groups python3 -I -c "{ask}" 2>&1 | tail -1')
            checks[f"the lock screen's check is not open to {who}"] = \
                out == "PermissionError: [Errno 13] Permission denied" and v.run("test -S /run/rouge/accounts-check")[0] == 0
            ev.append(f"--- the check asked by {who}: {out}")
        limits = says(v, f"grep 'Max core file size' /proc/{program}/limits")
        env = says(v, f"tr '\\0' '\\n' < /proc/{program}/environ | cut -d= -f1")
        checks["no core dump and no KIT_ variable for the program"] = limits.split()[4:6] == ["0", "0"] and \
            "ROUGE_SETUP" in env and not any(name.startswith("KIT_") for name in env.split())
        ev.append(f"--- {limits}")
        checks["the program has no STATE_DIRECTORY"] = "STATE_DIRECTORY" not in env.split()
        checks["the program's HOME is the folder in memory"] = \
            says(v, f"tr '\\0' '\\n' < /proc/{program}/environ | grep '^HOME='") == "HOME=/run/rouge-setup"
        keys = f"$({journal} | grep -cF 'the recovery key is on the screen')"
        news = f"$({journal} | grep -cF \"state: {{'answer': 'new'}}\")"
        for what, death in (("the program dies", f"kill -SEGV {program}"),
                            # Not SEGV: a Rust program lets the first one sent to it pass.
                            ("the compositor dies", f"kill -ABRT $(systemctl show -P MainPID {unit})"),
                            ("the account service is restarted", "systemctl restart rouge-accounts.service")):
            before = says(v, f"echo {keys} {news}").split()
            v.run(death, check=True)
            checks[f"{what} at the key: the computer is new again and the setup goes on"] = \
                wait(v, f"[ {keys} -gt {before[0]} ] && [ {news} -gt {before[1]} ]", 120)
        # After the restarts: nothing of the compositor's is in the program's folder.
        checks["the progress folder holds the program's file alone"] = says(v, f"ls -A {progress}") == "progress.json"
        record_folder = "/run/rouge-setup/.local/state/rouge-compositor"
        checks["the compositor keeps its record in memory"] = v.run(f"test -e {record_folder}/guard.json")[0] == 0
        said_of_it = says(v, f"{journal} | grep -F \"windows' places\" | tail -5")
        ev.append(f"--- the compositor's record: {says(v, f'ls -A {record_folder}')}; its lines: {said_of_it!r}")
        # A recovery key is eight groups of eight of these letters.
        key = "([bcdefghijklnrtuv]{8}-){7}[bcdefghijklnrtuv]{8}"
        found = says(v, f"{{ journalctl -b -o cat --no-pager; cat {progress}/*; }} | grep -cE '{said['password']}|{key}'; "
                        "ls /var/lib/systemd/coredump 2>/dev/null | grep -c \"\\.$(id -u rouge-setup)\\.\"")
        checks["neither secret is in the journal, the progress folder or a dump"] = found.split() == ["0", "0"]
        log(v)
        v.power_cut()

        v.extra_args = base + smbios_cred("rouge.test.setup", json.dumps(said))
        mark = v.mark()
        v.start()
        if not relogin(v, mark):
            raise RuntimeError("no login after the power cut")
        session = f"rouge-session@{said['user']}.service"
        checks["after the cut the setup comes again and signs the person in"] = \
            wait(v, f"systemctl -q is-active {session} && ! systemctl -q is-active {unit}", 240)
        log(v)
        out = says(v, f"systemctl show -p ActiveState -p Result -p NRestarts -p StatusText {session}; "
                      f"journalctl -b -u {session} -u rouge-screen@{said['user']}.service -o short-monotonic --no-pager | tail -20; "
                      f"journalctl -b -t rouge-compositor -o short-monotonic --no-pager | tail -20; "
                      "journalctl -b -o cat --no-pager | grep -a -e 'greet:' -e 'session-up' -e 'g26:' | tail -8")
        ev.append(f"--- the person's session\n{out}")
        told = says(v, journal)
        checks["the computer was new again"] = "state: {'answer': 'new'}" in told and "confirm: {'answer': 'done'}" in told
        checks["the person's session is in front"] = wait(
            v, f'[ "$(loginctl show-session "$(loginctl show-seat seat0 -p ActiveSession --value)" -p Name --value)" = {said["user"]} ]', 30)
        checks["the setup has ended and what it left is gone"] = wait(
            v, f'[ "$(systemctl show -P ActiveState {unit})" = inactive ] && [ -e {progress}/.done ] && '
               '[ "$(systemctl show -P ActiveState rouge-setup-over.service)" = inactive ]', 60)
        # By the journal: a unit that has ended may be forgotten, its times with it.
        order = says(v, "journalctl -b -o cat --no-pager _PID=1 | grep -a -e '^Started Graphical session of' "
                        "-e '^Stopped First setup of a new computer'").split("\n")
        status = says(v, f"systemctl show -P StatusText {session}")
        ev.append(f"--- the session's start and the setup's end: {order}; the session says: {status!r}, the desktop's "
                  "own word: this boot has no drop-in that plays it")
        checks["the setup ended only after the person's session had begun and shown a frame"] = \
            [line.split()[0] for line in order if line] == ["Started", "Stopped"] and status.startswith("shown ")
        checks["no process of the setup's user is left"] = wait(v, "! pgrep -u rouge-setup >/dev/null", 60)
        checks["nor a session of it"] = wait(v, "! loginctl list-sessions --no-legend | grep -qw rouge-setup", 60)
        checks["its progress is gone"] = says(v, f"ls -A {progress}") == ".done"
        checks["the suggestions are gone"] = v.run("test -e /run/rouge/setup")[0] != 0
        v.run("mkdir -p /run/g26 && mount /dev/vda1 /run/g26", check=True)
        checks["the stick's file is gone from the ESP"] = v.run(f"test -e /run/g26/{esp_file}")[0] != 0
        v.run("umount /run/g26", check=True)
        v.poweroff()

        v.extra_args = base
        mark = v.mark()
        v.start()
        if not relogin(v, mark):
            raise RuntimeError("no login at the third start")
        checks["the next start shows the sign-in screen"] = wait(v, "systemctl -q is-active rouge-greeter.service", 90)
        checks["and no setup"] = v.run(f"systemctl -q is-active {unit} || pgrep -u rouge-setup")[0] != 0
        checks["the account service says the computer is not new"] = \
            '"not-new"' in says(v, "rouge-accounts computer-state")
        log(v)
        v.poweroff()

        # Another new computer, on which a stand-in session never says `shown`:
        # the try ends, and the person signs in at the sign-in screen, which a
        # stand-in of G20's plays (os/tests/greeter-guest.py), into the desktop's
        # own session.
        stand_in = smbios_cred(f"systemd.unit-dropin.{session}~90-g26", NO_FRAME)
        v = vm(overlay("G26-noword"), "G26-noword",
               extra_args=base + smbios_cred("rouge.test.setup", json.dumps(said)) + stand_in)
        v.start()
        v.login(300)
        checks["with no word of a frame the sign-in screen comes"] = wait(
            v, f"systemctl -q is-active rouge-greeter.service && ! systemctl -q is-active {unit} && "
               f"! systemctl -q is-active {session}", 240)
        told = says(v, journal)
        checks["the setup is told the try failed at frame"] = "signin: {'answer': 'failed', 'at': 'frame'}" in told
        times = says(v, "journalctl -b -o short-monotonic --no-pager _PID=1 | grep -a -e 'Started Graphical session of' "
                        "-e 'Stopping Graphical session of'")
        stamps = [float(x) for x in re.findall(r"^\[ *([0-9.]+)\]", times, re.M)]
        checks["after 3 s for the frame"] = len(stamps) == 2 and 3 <= stamps[1] - stamps[0] <= 10
        checks["the account is there, its folder closed"] = '"not-new"' in says(v, "rouge-accounts computer-state") and \
            v.run(f"mountpoint -q /home/{said['user']}")[0] != 0
        ev.append(f"--- no word of a frame\n{times}")
        log(v)
        guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "greeter-guest.py")
        v.run("mkdir -p /run/g20 && chmod 777 /run/g20", check=True)
        push_file(v, guest, "/run/g20/greeter-guest.py")
        stand = base64.b64encode(("[Service]\nExecStart=\nExecStart=/usr/bin/python3 /run/g20/greeter-guest.py greeter\n")
                                 .encode()).decode()
        again = base64.b64encode(json.dumps({"op": "signin", "user": said["user"], "password": said["password"]}).encode()).decode()
        # A drop-in later by its name than the boot's gives the session the unit's
        # own lines again: the desktop's compositor.
        v.run(f"chmod 644 /run/g20/greeter-guest.py && mkdir -p /run/systemd/system/{session}.d "
              "/run/systemd/system/rouge-greeter.service.d && "
              "{ printf '[Service]\\n'; "
              "grep '^ExecStart=' /usr/lib/systemd/system/rouge-session@.service.d/40-rouge-test-control.conf; } "
              f"> /run/systemd/system/{session}.d/95-g26.conf && "
              f"echo {stand} | base64 -d > /run/systemd/system/rouge-greeter.service.d/90-g26.conf && "
              "systemctl daemon-reload && systemctl restart rouge-greeter.service", check=True)
        wait(v, "systemctl -q is-active rouge-greeter.service", 30)
        time.sleep(2)
        v.run(f"echo {again} | base64 -d > /run/g20/cmd.new && chmod 666 /run/g20/cmd.new && mv /run/g20/cmd.new /run/g20/cmd", check=True)
        checks["a second try at the sign-in screen signs the person in"] = wait(
            v, f"grep -qF '\"done\"' /run/g20/out && systemctl -q is-active {session}", 60)
        runs = says(v, f"systemctl show -P ExecStart {session}")
        status = says(v, f"systemctl show -P StatusText {session}")
        checks["and ends on the word of the desktop's own compositor"] = \
            "path=/usr/libexec/rouge-compositor " in runs and status.startswith("shown ")
        ev.append(f"--- the second try: {says(v, 'cat /run/g20/out')}; the session says: {status!r}, the desktop's "
                  "own word, no drop-in playing it")
        v.poweroff()

        # Another new computer, on which the sign-in after confirm fails.
        v = vm(overlay("G26-wrong"), "G26-wrong",
               extra_args=base + smbios_cred("rouge.test.setup", json.dumps({**said, "signin_password": "not-the-password"})))
        v.start()
        v.login(300)
        checks["a sign-in that fails ends on the sign-in screen"] = wait(
            v, f"systemctl -q is-active rouge-greeter.service && ! systemctl -q is-active {unit} && "
               f"! systemctl -q is-active rouge-session@{said['user']}.service", 240)
        checks["with the account made"] = '"not-new"' in says(v, "rouge-accounts computer-state")
        log(v)
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G26 took {time.time() - t0:.0f} s")
    record("G26", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_first_account():
    """G30 (task T1817): the setup's own operation against the real account
    service. As G26, with the program and root's side of
    kit/packages/system/trial in the stand-in's place, and a drop-in changes
    the program that the setup's unit starts, and nothing else. The files come
    on @machine, which the image keeps for root alone (rouge-machine-area): at
    each start, before the setup, they are copied to where its user can read
    them."""
    title = "The setup's own operation makes the first account, over a power cut and the service's end (TEST image)"
    crit = ("A new computer starts into the setup by itself, and the operation gets to the recovery key. After the program's "
            "death and after a power cut at the key, the first page says that the key shown before opens nothing, and a new "
            "one comes. Once confirmed the person is signed in, and the key that was shown opens the folder later, one with a "
            "letter changed does not. The service killed during confirm, before and after the account's record is written, "
            "and during the sign-in, leaves no picture that stays: a new key, or the sign-in screen with the account there, "
            "before which the setup says nothing but that it is over. Neither the password nor a key is in the journal, the "
            "setup's folders or a dump")
    repo = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    kit = os.path.join(repo, "kit/packages/system")
    unit = "rouge-setup-first.service"
    folder = "first-account-trial"
    at = f"/run/{folder}-program"
    qsock = os.path.join(tempfile.mkdtemp(prefix="g30-"), "qmp.sock")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off"]
    args += smbios_cred("rouge.test.greeter", "1")
    args += setup_starts(f'"/usr/bin/node {at}/trial/program.mjs"', "g30")
    args += smbios_cred("tmpfiles.extra", f"C {at} - - - - /var/lib/rouge/machine/{folder}\n")
    ev, checks = [], {}
    t0 = time.time()

    def machine(name):
        d = overlay(name)
        with os_root(d) as (top, _, _):
            for path in ("package.json", "trial/program.mjs", "trial/guest.py", "src/firstAccountOperation.ts"):
                to = os.path.join(top, "@machine", folder, path)
                os.makedirs(os.path.dirname(to), exist_ok=True)
                shutil.copyfile(os.path.join(kit, path), to)
            sh("chmod", "-R", "u=rwX,go=rX", os.path.join(top, "@machine", folder))
        return vm(d, name, extra_args=args)

    def part(v, name):
        t = time.time()
        _, out = v.run(f"python3 -I {at}/trial/guest.py {name}", timeout=900)
        got = re.findall(r"^check (.+?): (True|False) ?(.*)$", out.replace("\r", ""), re.M)
        for n, ok, _ in got:
            checks[f"{name}: {n}"] = ok == "True"
        checks[f"{name}: it ran to its end"] = f"trial {name}: " in out
        ev.append(f"--- {name}, {time.time() - t:.0f} s\n{out[-16000:]}")

    v = machine("G30")
    try:
        v.start()
        v.login(300)
        part(v, "at-key")
        v.power_cut()
        mark = v.mark()
        v.start()
        if not relogin(v, mark):
            raise RuntimeError("no login after the power cut")
        part(v, "signed-in")
        v.poweroff()
        for name in ("confirm-ended", "signin-ended"):
            v = machine(f"G30-{name}")
            v.start()
            v.login(300)
            part(v, name)
            v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G30 took {time.time() - t0:.0f} s")
    record("G30", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_setup_walk():
    """G52 (task T2944): Apps' real setup program, started in the stand-in's
    place by a drop-in and walked with the machine's keyboard, once with no
    network and once with a cable. The guest finds the panels through the
    accessibility tree and judges what came of it from outside them
    (os/tests/setup-walk-guest.py). Nothing that was typed, no recovery key and
    no tree or picture of the account and recovery panels is kept or printed."""
    title = "The setup program, walked by its keyboard, makes the computer's first account (TEST image)"
    crit = ("On a computer with no account the setup's unit starts Apps' program, once with the cable out and once with it in. "
            "Its panels come in order and are walked with the machine's keys, found by what a screen reader is told. The "
            "account is made, an administrator's, and signed in; the language, the keyboard, the zone (UTC chosen: Etc/UTC), "
            "the privacy answers (true, false, true) and the computer's name (offered in one run, typed in the other) are "
            "what was chosen; a password that does not match is told once and no more once it is repaired; no recovery key is "
            "in the journal; after a restart the sign-in screen comes and no setup")
    here = os.path.dirname(os.path.abspath(__file__))
    spec = importlib.util.spec_from_file_location("setup_walk_guest", os.path.join(here, "setup-walk-guest.py"))
    words = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(words)
    unit, app = "rouge-setup-first.service", "/usr/lib/rouge/apps/onboarding"
    # Typed by the keys alone: in no command, so in no log.
    password = "g52-" + "".join(secrets.choice("abcdefghijklmnopqrstuvwxyz0123456789") for _ in range(12))
    # For the program to be read at all: the session's accessibility bus says
    # from its start that a screen reader reads.
    reads = ("[Service]\nExecStartPost=busctl --user set-property org.a11y.Bus /org/a11y/bus org.a11y.Status "
             "IsEnabled b true\n")
    early = "/run/systemd/user/default.target.wants"
    bus = "at-spi-dbus-bus.service"
    tmpfiles = (f"d /run/systemd/user 0755 root root -\nd /run/systemd/user/{bus}.d 0755 root root -\n"
                f"f~ /run/systemd/user/{bus}.d/90-g52.conf 0644 root root - {base64.b64encode(reads.encode()).decode()}\n"
                f"d {early} 0755 root root -\nL {early}/{bus} - - - - /usr/lib/systemd/user/{bus}\n")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-device", "virtio-tablet-pci"]
    args += smbios_cred("rouge.test.greeter", "1") + smbios_cred("tmpfiles.extra", tmpfiles)
    args += setup_starts(f'"/usr/bin/kit-react start --app {app} --bundle {app}/dist/app.mjs"', "g52")
    ev, checks, absent = [], {}, False
    t0 = time.time()

    def start(v, case, again=False):
        mark = v.mark()
        v.start()
        if case == "offline":
            v.qmp("set_link", name="n0", up=False)
        if again:
            if not relogin(v, mark):
                raise RuntimeError("no login after the restart")
        else:
            v.login(300)
        v.run("mkdir -p /run/g52/out && chmod 755 /run/g52 && chmod 1777 /run/g52/out", check=True)
        push_file(v, os.path.join(here, "setup-walk-guest.py"), "/run/g52/walk.py")
        v.run("chmod 644 /run/g52/walk.py", check=True)

    def walk(v, case):
        def says(command, limit=0):
            rc, out = v.run(f"python3 -I /run/g52/walk.py {command} 2>/dev/null", timeout=limit + 150)
            lines = [line.strip() for line in out.replace("\r", "").splitlines() if line.strip()]
            return lines[-1] if rc == 0 and lines else "no"

        def judged(step, ok):
            checks[f"{case}: {step}"] = bool(ok)
            ev.append(f"--- {case}  [{time.time() - t0:.0f} s] {step}: {'yes' if ok else 'NO'}")
            print(ev[-1], flush=True)
            return ok

        def need(step, ok):
            if not judged(step, ok):
                raise RuntimeError(f"the walk stopped at: {step}")

        def comes(key, what, limit=30):
            return says(f"wait {key} {what} {limit}", limit) == "yes"

        def sends(events):
            v.qmp("input-send-event", events=events)

        def press_keys(*codes):
            for down, order in ((True, codes), (False, codes[::-1])):
                sends([{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": c}}} for c in order])
                time.sleep(0.03)

        def type_text(text):
            for c in text:
                press_keys({" ": "spc", "-": "minus"}.get(c, c))

        def reaches(key):
            for _ in range(30):
                if says(f"focused {key}") == "yes":
                    return True
                press_keys("tab")
            return False

        def activates(key):
            need(f"the keyboard reaches {key}", reaches(key))
            time.sleep(0.6)  # The program takes no press sooner after the focus.
            press_keys("spc")

        def panel(key):
            got = says(f"heading {key} 90", 90)
            need(f"the panel {key} comes", got == "yes")
            time.sleep(0.6)  # nor after a panel is shown

        def next_panel():
            need("Continue is there to press", comes("continue", "enabled"))
            activates("continue")

        carrier = v.run("cat /sys/class/net/e*/carrier 2>/dev/null")[1].split()
        need("the cable is in" if case == "cable" else "there is no network",
             ("1" in carrier) == (case == "cable"))
        if says("ready 90", 90) != "yes":
            # Started before the accessibility bus said that a reader reads.
            ev.append(f"--- {case}: the program was not on the accessibility bus; the setup is started once more")
            v.run(f"systemctl restart {unit}", check=True)
        need("the program is on the accessibility bus", says("ready 90", 90) == "yes")
        panel("welcome")
        activates("start")
        panel("language-page")
        next_panel()
        panel("wifi-page")
        if case == "offline":
            judged("Continue Offline is already selected", comes("offline", "selected", 10))
        next_panel()
        panel("zone-page")
        need("the list of time zones is there", comes("zone-list", "there"))
        need("the keyboard reaches the list", reaches("zone-list"))
        time.sleep(0.6)
        press_keys("home")
        for _ in range(5):
            if comes("utc", "there", 3):
                break
            press_keys("down")
        need("UTC is chosen", comes("utc", "there", 3))
        next_panel()
        panel("privacy-page")
        judged("all three privacy switches start on", all(comes(k, "checked", 5) for k in ("location", "usage", "errors")))
        activates("usage")
        judged("Share usage data is off", comes("usage", "unchecked", 5))
        next_panel()

        panel("account-page")
        # With no key pressed; the panel's heading is there before its first field is.
        until = time.time() + 5
        while not (at := says("focused full") == "yes") and time.time() < until:
            time.sleep(0.3)
        if not at:
            ev.append(f"--- {case}  the keyboard is at {says('where')}")
        judged("Full name has the keyboard", at)
        need("the keyboard reaches Full name", reaches("full"))
        need("announcements are counted", says("watch", 20) == "yes")
        type_text(words.FULL)
        for key, text in (("account", ""), ("password", password), ("confirm", password[:3])):
            press_keys("tab")
            need(f"Tab goes to {key}", says(f"focused {key}") == "yes")
            type_text(text)
        judged("no mismatch is told while it is being typed",
               says("once mismatch") == "0" and says("announced") == "0")
        if case == "offline":
            press_keys("tab")
        else:
            at = says("place account-page").split()
            need("there is a place to click beside the fields", len(at) == 2)
            sends([{"type": "abs", "data": {"axis": a, "value": round(float(p) * 32767)}} for a, p in zip("xy", at)])
            for down in (True, False):
                sends([{"type": "btn", "data": {"down": down, "button": "left"}}])
        need("the mismatch is told after the field is left", comes("mismatch", "there", 10))
        time.sleep(2)  # an announcement, or a second one, would have come
        judged("and told once", says("once mismatch") == "1" and says("announced") == "1")
        judged("Continue is off while they differ", comes("continue", "disabled", 5))
        need("the keyboard reaches Confirm password again", reaches("confirm"))
        press_keys("end")
        for _ in range(8):
            press_keys("backspace")
        type_text(password)
        judged("the mismatch is gone once it is repaired", comes("mismatch", "gone", 10))
        judged("and was not told again", says("announced") == "1")
        need("the keyboard reaches the computer's name", reaches("computer"))
        if case == "cable":
            press_keys("end")
            for _ in range(64):
                press_keys("backspace")
            type_text(words.HOSTNAME)
        next_panel()

        panel("recovery-page")
        judged("Continue is off before the key is said to be saved", comes("continue", "disabled", 5))
        activates("kept")
        need("the key is said to be saved", comes("kept", "checked", 5))
        next_panel()

        def checked(command):
            rc, out = v.run(f"python3 -I /run/g52/walk.py {command} 2>&1", timeout=600)
            checks.update({f"{case}: {command.split()[0]}: {name}": ok for name, ok in words.results(rc, out).items()})
            ev.append(f"--- {case}  [{time.time() - t0:.0f} s] {command}\n{out[-3000:]}")
            print(ev[-1], flush=True)

        checked(f"judge {case}")
        v.poweroff()
        start(v, case, again=True)
        checked("after")

    for case in ("offline", "cable"):
        v = vm(overlay(f"G52-{case}"), f"G52-{case}", extra_args=args)
        try:
            start(v, case)
            if v.run(f"test -e /usr/lib/systemd/system/{unit}")[0] != 0:
                absent = True
                v.poweroff()
                break
            walk(v, case)
            v.poweroff()
        except (vmtest.Timeout, RuntimeError, OSError) as e:
            checks[f"{case}: ran to its end"] = False
            ev.append(f"--- {case}: the test ended early: {type(e).__name__}: {e}")
            try:
                # Counts of known words and the unit's state only: never what the
                # tree says, nor a journal, which may hold what was typed.
                ev.append(v.run("python3 -I /run/g52/walk.py survey 2>/dev/null; "
                                f"systemctl show -p ActiveState -p NRestarts -p Result {unit}", timeout=120)[1])
            except (vmtest.Timeout, RuntimeError, OSError):
                ev.append(tail(v))
        finally:
            v.stop()
    if absent:
        record("G52", title, crit, "recorded", "this image has no first start's setup")
        return
    ev.insert(0, f"--- G52 took {time.time() - t0:.0f} s")
    record("G52", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_graphics():
    """G1 and G2 (task T069): graphics in the TEST image, in a VM with no
    graphics card (a virtio display, software rendering). G1: Smithay's
    example compositor (anvil, udev backend, OpenGL ES through EGL on
    llvmpipe) starts on the virtual screen in a logind session of its own
    (seat0, its own virtual terminal; no seatd, T140); each test client
    (shared memory, OpenGL ES, Vulkan on lavapipe, wgpu on Vulkan and on
    OpenGL ES) fills its window with a known colour, alone and all together,
    at scale 1 and at scale 1.5; kmscube draws without a compositor. The
    screen is read through QEMU (screendump) and the colours are counted
    exactly. G2: the lab's driver switch (rouge-test-gpu-driver) is applied
    at the next boot, before udev loads drivers. Everything it needs is
    defined here but the screen read (screendump, shared with G3)."""
    from collections import Counter

    title1 = ("Graphics without a GPU: anvil draws each test client's window in its exact colour (scale 1 and 1.5, "
              "alone and together); kmscube draws")
    crit1 = ("anvil starts on the virtual screen (OpenGL ES through EGL, llvmpipe) in a logind session of its own "
             "(active, type wayland, on seat0 and its own virtual terminal; seatd not running) and keeps running; "
             "the screen read "
             "through QEMU shows, for each client alone (shm, egl, vulkan, wgpu on Vulkan, wgpu on OpenGL ES), between "
             "90 % and 101 % of its window's area in its exact colour (280x176 at scale 1; 420x264 at scale 1.5 for "
             "wgpu and egl), and each client reports at least 10 frames; with the four clients together each reports "
             "at least 5 frames and one colour at least covers half a window (anvil places windows at random, so "
             "any of them may lie under the others); kmscube reports frames and the screen shows its cube (its grey and "
             "over 1000 other colours). Frame rates and buffer paths are recorded")
    title2 = "Driver switch for the lab (rouge-test-gpu-driver): applied at the next boot, before udev loads drivers"
    crit2 = ("Without the choice file the unit changes nothing; with 'nouveau' written and one restart it reads "
             "it and succeeds before systemd-udev-trigger starts, no ordering cycle or device time-out is logged, "
             "Nvidia's modules are "
             "blacklisted, and no modprobe setting of the image turns nouveau off any more")
    size = (280, 176)
    colours = {"shm": "e01b24", "egl": "2ec27e", "vulkan": "1c71d8", "wgpu": "f6d32d", "wgpu-gl": "9141ac"}
    qsock = os.path.join(tempfile.mkdtemp(prefix="g1-"), "qmp.sock")  # short: a socket path has a length limit
    d = overlay("G1")
    v = vm(d, "G1", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-qmp", f"unix:{qsock},server=on,wait=off"])
    ev, checks, fps = [], {}, {}

    def shot(name):
        return screendump(qsock, f"G1-{name}")

    def count(px, colour):
        return px.count(bytes.fromhex(colour))

    def top(px, n=4):
        c = Counter(px[i:i + 3] for i in range(0, len(px), 3 * 16))
        return [(k.hex(), m * 16) for k, m in c.most_common(n)]

    def start_client(mode, seconds, extra=""):
        env = "WGPU_BACKEND=gl " if mode == "wgpu-gl" else ""
        m = "wgpu" if mode.startswith("wgpu") else mode
        log = f"/run/G1-client-{mode}.log"
        v.run(f"({env}rouge-test-graphics client {m} --color {colours[mode]} --size {size[0]}x{size[1]} "
              f"--seconds {seconds} {extra} > {log} 2>&1 &)")
        return log

    # The client's own last line: its result, or 'MODE: error: ...' from
    # main.rs. Anchored, because Mesa's driver probes print lines such as
    # 'MESA: error: vdrm_device_connect failed' (radv trying the virtio GPU)
    # when a Vulkan client starts; unanchored, they ended the wait after one
    # second, and the Vulkan clients were read as stalled (T069).
    END = "^result mode=|^[a-z]+: error:"

    def wait_drawing(log, lines=2, timeout=60):
        end = time.time() + timeout
        while time.time() < end:
            _, n = v.run(f"grep -c ' fps ' {log}; grep -c -E '{END}' {log}")
            n = [int(x) for x in n.split() if x.isdigit()] + [0, 0]
            if n[0] >= lines or n[1] > 0:
                return
            time.sleep(1)

    def finish(log, timeout=90):
        end = time.time() + timeout
        while time.time() < end:
            rc, _ = v.run(f"grep -q -E '{END}' {log}")
            if rc == 0:
                break
            time.sleep(1)
        time.sleep(0.5)
        _, out = v.run(f"grep -v ' fps ' {log} | cut -c1-400; grep ' fps ' {log} | tail -2")
        return out

    def result(out):
        m = re.search(r"result mode=(\S+) frames=(\d+) seconds=([\d.]+) fps=([\d.]+)", out)
        return (int(m.group(2)), float(m.group(4))) if m else (0, 0.0)

    def alone(name, mode, scale):
        exp = round(size[0] * scale) * round(size[1] * scale)
        log = start_client(mode, 8)
        wait_drawing(log)
        _, _, px = shot(name)
        out = finish(log)
        n = count(px, colours[mode])
        frames, rate = result(out)
        fps[name] = rate
        want = f"buffer {round(size[0] * scale)}x{round(size[1] * scale)} at scale {scale:.3f}"
        ok = 0.9 * exp <= n <= 1.01 * exp and frames >= 10 and want in out
        checks[name] = ok
        ev.append(f"--- {name}: {n} pixels of #{colours[mode]} for {exp} expected ({n / exp:.3f}); "
                  f"{frames} frames, {rate} fps; '{want}' {'seen' if want in out else 'NOT seen'}; "
                  f"screen's main colours {top(px)}\n{out}")

    try:
        v.start()
        v.login(300)
        rc, _ = v.run("command -v rouge-test-graphics")
        if rc != 0:
            v.poweroff()
            record("G1", title1, crit1, "recorded", "this image has no graphics test tools (rouge-test-graphics)")
            return
        _, info = v.run("rouge-test-graphics info 2>&1 | head -80", timeout=60)
        ev.append(f"--- rouge-test-graphics info\n{info}")
        rc, out = v.run("rouge-test-graphics start --software 2>&1 | cut -c1-300", timeout=90)
        checks["anvil starts"] = rc == 0
        ev.append(f"--- anvil, scale 1 (rc {rc})\n{out}")
        # The seat comes from logind (T140): anvil's own session, active, on
        # seat0 and the terminal it was started on; seatd not running.
        src, sess = v.run("rouge-test-graphics session 2>&1; echo vt=$(cat /sys/class/tty/tty0/active); "
                          "loginctl list-sessions --no-legend", timeout=60)
        props = dict(re.findall(r"^(\w+)=(.*)$", sess, re.M))
        vt = props.get("vt", "").removeprefix("tty")  # sysfs gives "tty7"
        checks["logind session"] = (src == 0 and props.get("Active") == "yes" and props.get("Type") == "wayland"
                                    and props.get("Seat") == "seat0" and props.get("TTY") == f"tty{vt}"
                                    and props.get("VTNr") == vt and props.get("Class") in ("user", "user-early")
                                    and props.get("Remote") == "no")
        sd = re.search(r"^seatd: (\S+), socket: (.*)$", sess, re.M)
        checks["no seatd"] = bool(sd) and sd.group(1) != "active" and "No such file" in sd.group(2)
        ev.append(f"--- anvil's logind session (rc {src})\n{sess}")
        if rc == 0:
            _, _, px = shot("anvil")
            ev.append(f"--- anvil alone: screen's main colours {top(px)}")
            for mode in ("shm", "egl", "vulkan", "wgpu", "wgpu-gl"):
                alone(mode, mode, 1.0)
            for mode in ("shm", "egl", "vulkan", "wgpu"):
                _, out = v.run(f"rouge-test-graphics probe {mode} --size {size[0]}x{size[1]} 2>&1 | cut -c1-300", timeout=90)
                ev.append(f"--- buffer path, {mode}\n{out}")
            logs = {m: start_client(m, 12) for m in ("shm", "egl", "vulkan", "wgpu")}
            for log in logs.values():
                wait_drawing(log)
            _, _, px = shot("together")
            outs = {m: finish(log) for m, log in logs.items()}
            exp = size[0] * size[1]
            together = {m: count(px, colours[m]) for m in logs}
            frames = {m: result(o)[0] for m, o in outs.items()}
            # anvil places a new window at a place it draws at random, so with
            # four at once any of them may lie under the others (seen
            # 2026-12-21: 402 pixels of the first one's 49280 showing, with
            # all four drawing). What can be asked of the picture is that the
            # screen is composed while the four draw: one window at least
            # mostly in view. That each client's pixels reach the screen is
            # what the parts above prove, one client at a time.
            checks["together"] = max(together.values()) >= 0.5 * exp and all(f >= 5 for f in frames.values())
            ev.append(f"--- together: pixels per colour {together} (window {exp}); frames {frames}; "
                      f"fps {({m: result(o)[1] for m, o in outs.items()})}")
            _, alive = v.run("systemctl is-active rouge-test-anvil")
            checks["anvil still running"] = alive.strip() == "active"
        rc, out = v.run("rouge-test-graphics start --software --scale 1.5 2>&1 | head -3 | cut -c1-300", timeout=90)
        checks["anvil starts at scale 1.5"] = rc == 0
        ev.append(f"--- anvil, scale 1.5 (rc {rc})\n{out}")
        if rc == 0:
            alone("wgpu-scale1.5", "wgpu", 1.5)
            alone("egl-scale1.5", "egl", 1.5)
        _, alog = v.run("grep -aE 'GL Renderer|GL Version|ERROR|panicked' /run/rouge-test-graphics/anvil.log | cut -c1-300 | head -12")
        ev.append(f"--- anvil's log (renderer, errors)\n{alog}")
        v.run("rouge-test-graphics stop")
        v.run("(rouge-test-graphics kmscube 1200 > /run/G1-kmscube.log 2>&1 &)")
        # kmscube writes its frame counts to a pipe, so they reach the log in
        # blocks, long after the frames: wait for the process, give it time
        # to draw, and read the screen while it still runs.
        end = time.time() + 60
        while time.time() < end:
            rc, _ = v.run("pgrep -x kmscube")
            if rc == 0:
                break
            time.sleep(1)
        time.sleep(5)
        krc, _ = v.run("pgrep -x kmscube")
        _, _, px = shot("kmscube")
        distinct = len(set(px[i:i + 3] for i in range(0, len(px), 3 * 7)))
        end = time.time() + 60
        while time.time() < end:
            rc, _ = v.run("pgrep -x kmscube")
            if rc != 0:
                break
            time.sleep(1)
        _, kout = v.run("grep -E 'vendor|renderer|version|Rendered|kmscube|fail' /run/G1-kmscube.log | grep -v extensions | cut -c1-200")
        kfps = re.findall(r"Rendered (\d+) frames in ([\d.]+) sec \(([\d.]+) fps\)", kout)
        fps["kmscube"] = float(kfps[-1][2]) if kfps else 0.0
        checks["kmscube"] = bool(kfps) and int(kfps[-1][0]) >= 30 and top(px, 1)[0][0] == "808080" and distinct > 1000
        ev.append(f"--- kmscube: {'running' if krc == 0 else 'NOT running'} when the screen was read; {distinct} colours "
                  f"in a sample of the screen, main colours {top(px)}\n{kout}")
        v.run("rouge-test-graphics stop")
    except Exception:
        ev.append(traceback.format_exc())
        checks["harness"] = False
    record("G1", title1, crit1, bool(checks) and all(checks.values()),
           "checks: " + ", ".join(f"{k}={'ok' if x else 'FAIL'}" for k, x in checks.items()) + "\n" + "\n".join(ev),
           fps=fps)

    # G2: the driver switch, through one restart.
    ev2, ok2 = [], False
    try:
        if not v.alive():
            raise RuntimeError("the VM is not running")
        _, before = v.run("journalctl -b -o cat -u rouge-test-gpu-driver.service --no-pager | grep '^rouge-test-gpu-driver:'")
        _, run_before = v.run("ls /run/modprobe.d 2>/dev/null")
        _, image_nb = v.run("grep -lE '^[[:space:]]*blacklist[[:space:]]+nouveau' /usr/lib/modprobe.d/*.conf 2>/dev/null")
        v.run("rouge-test-graphics driver nouveau")
        mark = v.mark()
        v.send("\nsystemctl reboot\n")
        if not relogin(v, mark, 300):
            raise RuntimeError("no login after the restart\n" + tail(v))
        _, res = v.run("systemctl show -P Result rouge-test-gpu-driver.service")
        _, act = v.run("systemctl is-active rouge-test-gpu-driver.service")
        _, st = v.run("journalctl -b -o cat -u rouge-test-gpu-driver.service --no-pager | grep -v '^rouge-test-gpu-driver.service:'")
        _, times = v.run("systemctl show -P ActiveEnterTimestampMonotonic rouge-test-gpu-driver.service; "
                         "systemctl show -P InactiveExitTimestampMonotonic systemd-udev-trigger.service")
        _, cycles = v.run("journalctl -b --no-pager | grep -ciE 'ordering cycle|Timed out waiting for device'")
        _, conf = v.run("ls /run/modprobe.d; modprobe -c | grep -E '^(blacklist|install) (nouveau|nvidia)' | sort -u")
        _, mods = v.run("grep -E '^(nouveau|nvidia|virtio_gpu) ' /proc/modules | cut -d' ' -f1")
        v.run("rouge-test-graphics driver nvidia")
        t = [int(x) for x in times.split() if x.isdigit()]
        ordered = len(t) == 2 and 0 < t[0] <= t[1]
        ran = res.strip() == "success" and act.strip() == "active"
        nv_off = "blacklist nvidia" in conf
        nb_gone = not re.search(r"^blacklist nouveau", conf, re.M)
        no_cycle = cycles.strip() == "0"
        skipped = "the image's own settings" in before and "50-rouge-test-gpu-driver" not in run_before
        ok2 = ran and ordered and nv_off and nb_gone and no_cycle and skipped
        ev2.append(f"before (no choice file): {before.strip()!r}, /run/modprobe.d: {run_before.strip()!r}\n"
                   f"image files that turn nouveau off: {image_nb.strip() or 'none'}\n"
                   f"after writing 'nouveau' and one restart: result {res.strip()}, {act.strip()}\n{st}\n"
                   f"unit active at {t[0] if t else '?'} us, udev trigger started at {t[1] if len(t) > 1 else '?'} us: "
                   f"{'in order' if ordered else 'NOT in order'}\nordering cycles or device time-outs logged: {cycles.strip()}\n"
                   f"modprobe settings now:\n{conf}\ngraphics modules loaded: {mods.strip() or 'none'}\n"
                   f"checks: skipped_without_file={skipped} ran={ran} ordered={ordered} nvidia_off={nv_off} nouveau_allowed={nb_gone} no_cycle={no_cycle}")
        v.poweroff()
    except Exception:
        ev2.append(traceback.format_exc())
    finally:
        v.stop()
    record("G2", title2, crit2, ok2, "\n".join(ev2))


def t_own_language():
    """G25 (task T1776): a person's own language and keyboard reach their
    session, in own-language-guest.py."""
    visits = [f"{who}_{what}" for who in ("noa_image", "mia_image", "mia_computer", "noa_computer", "mia_back")
              for what in ("signed_in", "manager", "program", "compositor", "login", "sshd", "every_process", "layout",
                           "system_same", "signed_out")]
    visits += [f"mia_more_{what}" for what in ("signed_in", "manager", "program", "compositor", "login", "sshd", "bus",
                                               "every_process", "layout", "system_same", "changes", "signed_out")]
    visits += ["mia_back_changes", "mia_japanese_changes", "shapes_differ"]
    # In a sandboxed app, and in what is started after a change in the same session.
    visits += ["app_installed", "mia_more_app", "mia_back_app", *(f"mia_{x}_after_change" for x in ("computer", "more", "back"))]
    visits += [f"mia_{of}_{what}" for of in ("japanese", "chinese") for what in ("signed_in", "listed", "shapes", "signed_out")]
    checks = ["first_account", "second_account", "one_file", "file_modes", "screen_image", *visits, "mia_computer_changes", "computer_chosen",
              "screen_anew", "screen_computer", "screen_after_mia", "file_after_visits", "service_anew",
              "file_after_service", "file_wiped", "finished"]
    crit = ("The first account, made as the setup screen makes it, has Swiss French of its own, words and keys, the second has "
            "none. Before any sign-in the first has its file in /run/rouge/keyboard, root's, for anyone to read, and the "
            "second has none. Each signs in with nothing chosen for the computer and again once it is set to German, with no "
            "restart of the account service. LANG is the person's own both times, and for the one who has none the image's "
            "and then the computer's: in the person's service manager, in a program it starts, in the compositor, in a text "
            "sign-in through login's and sshd's PAM stacks, and in no process another; LANGUAGE and LC_ are nowhere, and the "
            "system's own LANG stays the image's. The keymap that the desktop gives a program has the Swiss French layout "
            "both times, and for the other the American and then the German one. The sign-in screen has the image's language, then the "
            "computer's once it is started again, also after the person with her own. In her last session the person with her own took "
            "four more languages and other formats (T172): from her next sign-in LANGUAGE goes up to her first English one, PANGO_LANGUAGE has "
            "them all but the one that the image lacks, and eight LC_ have the "
            "formats, in each of those places, in a program that the session's bus starts and in an app in Flatpak's sandbox. "
            "What is started after a change in the same session still has the languages of the sign-in. There she gives them "
            "back, and after the next sign-in none of it is left. The file is the same one after the "
            "sign-outs and after the service's stop and start, and is gone once the account is wiped. Two sessions more, with English "
            "first and then Japanese, or Simplified Chinese, further down the list (T2093): a window of Files on a file whose name "
            "has four Han characters draws its list the same as with that one language alone, and not the same for the two")
    here = os.path.dirname(os.path.abspath(__file__))
    got, ev = {}, []
    # With the sign-in screen (os/tools/vmtest.py).
    v = vm(overlay("G25"), "G25", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-smbios",
                                              "type=11,value=io.systemd.credential:rouge.test.greeter=1"])
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g25 /run/ag", check=True)
        push_file(v, os.path.join(here, "own-language-guest.py"), "/run/g25/own-language-guest.py")
        push_file(v, os.path.join(here, "accounts-guest.py"), "/run/g25/ag.py")
        push_file(v, os.path.join(here, "flatpak-repo.sh"), "/run/g25/flatpak-repo.sh")
        rc, out = v.run("python3 /run/g25/own-language-guest.py 2>&1", timeout=900)
        # The pictures of Files' window that T2093's checks compare.
        import base64
        for shot in (f"mia_{of}-{how}" for of in ("japanese", "chinese") for how in ("session", "alone")):
            _, png = v.run(f"base64 -w 1000 /run/g25/{shot}.png", timeout=120)
            with contextlib.suppress(ValueError):
                data = base64.b64decode("".join(re.findall(r"^[A-Za-z0-9+/]+={0,2}\r?$", png, re.M)).replace("\r", ""), validate=True)
                if data.startswith(b"\x89PNG"):
                    with open(os.path.join(A.out, f"G25-{shot}.png"), "wb") as f:
                        f.write(data)
        got = {n: ok == "True" for n, ok in re.findall(r"^check ([a-z_]+): (True|False)\b", out.replace("\r", ""), re.M)}
        ev.append(out[-16000:])
        if rc or not all(got.get(c) for c in checks):
            ev.append(v.run("journalctl -b --no-pager -o short-monotonic -u rouge-accounts -u rouge-computer -u 'rouge-session@*' "
                            "-t rouge-compositor | tail -80")[1])
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
    finally:
        v.stop()
    bad = [c for c in checks if not got.get(c)]
    record("G25", "A person's own language and keyboard reach their session, and the computer's where they have none", crit,
           not bad and set(got) == set(checks), f"not so, or not said: {bad}; not in the list: {sorted(set(got) - set(checks))}\n" + "\n".join(ev))


def comp_log(uid):
    """The command that reads the compositor's journal lines, this boot."""
    # Its processes are in the login session's scope: read by the name the
    # unit gives its log.
    return f"journalctl -b -t rouge-compositor _UID={uid}"


# The one line at the bound that G3 writes down and does not judge (T2434).
DOCK_LATE = re.compile(r"session: READY=1 at the bound \(\d+ ms\); not waited for: shell process `shell` "
                       r"\(it reserves space, and no exclusive zone yet of `com\.rougeos\.Shell\.dock`\)\s*$")


def ready_said(said):
    """What the compositor's lines on READY=1 say: "in" (the shell was in),
    "dock late" (at the bound, and all that was missing is the dock's space)
    or "late" (anything else, and where nothing is said)."""
    bound = [line for line in said.splitlines() if "at the bound" in line]
    if "READY=1 sent" not in said:
        return "late"
    if not bound and "(the bound)" not in said:
        return "in"
    return "dock late" if len(bound) == said.count("(the bound)") and all(DOCK_LATE.search(b) for b in bound) else "late"


def game_mode_step(v, step, user, checks, ev):
    """One step of game-mode-guest.py (G31), in t_session's machine."""
    _, o = v.run(f"python3 -I /run/g3/game-mode-guest.py {step} {user} 2>&1 | tail -1", timeout=600)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"--- {step}: " + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        checks[f"{step}: a result from the guest"] = False
        ev.append(f"--- {step}: no result from the guest:\n{o[-3000:]}")


G24_NAMES = ("the sound card's output has a name people know", "inputs are called by their sockets",
             "two outputs of one kind are told apart", "the identifiers that apps keep are the same without our names",
             "headphones and a digital output are called so", "a screen's output has the screen's own name",
             "the machine's sound cards are given our set of settings",
             "speakers and screens of one card are outputs at the same time")


def g24_output_choice(v, mgr, checks, ev):
    """G24's last nine rows: os/tests/sound-choice-guest.py, as the person, with the made-up sound card. The two
    sound cards that only those rows need are then taken from the machine, as root: the tests after have the
    one card."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "sound-choice-guest.py"),
              "/run/g3/sound-choice-guest.py")
    _, o = v.run(f"{mgr} python3 -I /run/g3/sound-choice-guest.py /usr/libexec/rouge-test/sound/card 2>&1 | tail -1",
                 timeout=120)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        named = {name: r["checks"].pop(name, False) is True for name in G24_NAMES}
        ok = len(r["checks"]) == 5 and all(x is True for x in r["checks"].values())
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        named, ok, r = dict.fromkeys(G24_NAMES, False), False, o[-3000:]
    checks.update(named)
    checks["a connected screen is taken before a digital output, and the person's choice wins"] = ok
    ev.append(f"--- which output is taken\n{json.dumps(r)[:6000]}")
    _, o = v.run("cd /sys/bus/pci/drivers/snd_hda_intel && for c in $(ls -d *:* | tail -n +2); do echo $c > unbind; done; "
                 "ls -d *:* | wc -l", timeout=60)
    ev.append(f"--- sound cards of the machine from here on: {o.strip()[-200:]}")


def g32_portal_connections(v, user, checks, ev):
    """G32: os/tests/portal-connection-guest.py, in G3's machine after G24."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "portal-connection-guest.py"),
              "/run/g3/portal-connection-guest.py")
    _, o = v.run(f"python3 -I /run/g3/portal-connection-guest.py {user} 2>&1 | tail -1", timeout=200)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"])[:6000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g47_voice(v, user, checks, ev):
    """G47: os/tests/voice-guest.py, in G3's machine after G36."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "voice-guest.py"), "/run/g3/voice-guest.py")
    _, o = v.run(f"python3 -I /run/g3/voice-guest.py {user} 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"])[:6000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g48_reader(v, user, checks, ev):
    """G48: os/tests/reader-guest.py, in G3's machine after G47."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "reader-guest.py"), "/run/g3/reader-guest.py")
    _, o = v.run(f"python3 -I /run/g3/reader-guest.py {user} 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(json.dumps(r["seen"])[:8000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g36_menu_reach(v, user, checks, ev):
    """G36: os/tests/menu-reach-guest.py, in G3's machine after G32."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "menu-reach-guest.py"),
              "/run/g3/menu-reach-guest.py")
    _, o = v.run(f"python3 -I /run/g3/menu-reach-guest.py {user} 2>&1 | tail -1", timeout=900)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"])[:8000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g39_microphone(v, user, checks, ev):
    """G39: os/tests/microphone-guest.py, in G3's machine after G36."""
    for name in ("microphone-guest.py", "microphone-orders.lua"):
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), name), f"/run/g3/{name}")
    _, o = v.run(f"python3 -I /run/g3/microphone-guest.py {user} 2>&1 | tail -1", timeout=400)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(json.dumps(r["seen"])[:12000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


# G24's recording. The app has only what its small test runtime brings
# (flatpak-repo.sh): the recording comes out of the sandbox through the pipe,
# and the machine's python3 counts it. pacat says "write() failed: Broken pipe"
# once head has its bytes and closes the pipe: that is how it ends.
# The app records for some seconds, and while it does: what it is linked to is
# written down (sound-graph.py), and a program outside the sandbox records the
# same source. Where that one hears nothing, the test's own source is silent.
G24_RECORD = "pacat --record --raw --device=g24-null | head -c 960000"
G24_OUTSIDE = "pacat --record --raw --device=g24-null | head -c 192000"
G24_COUNT = r'import sys; d = sys.stdin.buffer.read(); print("recorded=%d\nsound=%d" % (len(d), len(d) - d.count(0)))'


def t_session():
    """G3 and G4 (task T208; spec 34): a signed-in user's graphical session in
    the TEST image, in a VM with a virtio display (software rendering). A
    user is made and signs in through the account service; `rouge-session
    start` starts rouge-session@USER.service, which opens the user's logind
    session (PAM service rouge-signin) and runs ours (rouge/compositor.bst)
    in it as the user by default (T301; anvil only with --compositor anvil, G6). Our test client
    and a Flatpak app (made here, with the Wayland socket and nothing else)
    draw on it, started through the user's own service manager with nothing
    opened or set by hand. The menu bar, a piece of the shell installed by
    kit/launcher.bst, is started by ours (T257 stage 4), and the wallpaper
    ours draws itself is seen on the screen (T810). Then the session is
    stopped and the user signs out; and a second time, sign-out alone ends a
    running session. G4
    records what else the session has (bus, PipeWire, portals), for the
    list of what is missing."""
    import random
    title = ("A signed-in user's graphical session: the compositor runs as the user in its logind session; "
             "a client and a Flatpak app draw in it; stop and sign-out end it")
    crit = ("After `rouge-accounts signin`, `rouge-session start USER`, with no option, succeeds; "
            "rouge-session@USER.service runs ours (/usr/libexec/rouge-compositor, NotifyAccess=main, no "
            "EnvironmentFile, no drop-in of the tool; with `--start open`, so its lock's stage is open, and with that "
            "option taken off it is locked, T1360), no unit of that compositor is in the person's manager, and no "
            "anvil runs; ours says in its journal that it chose pixman itself (the "
            "virtio card's EGL device is a software one) and the tool chose no rendering for it; logind shows the user's "
            "display session on seat0, virtual terminal 8 (the one on screen), type wayland, class user, active, "
            "opened by the PAM service rouge-signin; ours is the session's leader and the unit's main process, in the "
            "session's scope (CPUWeight 1000, OOMPolicy continue), runs with the user's ID (and not as root) and an "
            "OOM score adjustment of 200, its standard input no terminal, no process of the scope holding a capability, with "
            "XDG_SESSION_ID naming that session (the manager's too), holding the screen's DRM device and at least one input device "
            "(given by logind); graphical-session.target is active and the user manager's environment holds "
            "WAYLAND_DISPLAY; seatd is not running. Ours says that READY=1 was sent, and not at the bound of 2 s: the shell's pieces "
            "that show something were in (rouge-power says `shows = no`, T1505). Until T2434 is done, a start at the bound where the "
            "dock's space alone was missing is written down as RECORDED in the evidence and in the check's name: that is no pass of it, "
            "and with the menu bar or anything else missing too it fails. The menu bar's piece (/usr/share/rouge/shell.d/"
            "shell.shell, root's, 644: the desktop's one program, T809) is started by ours as the user, and the screen shows the wallpaper, a "
            "gradient that ours draws itself: no background program runs and the image has none (T810) "
            "(#3d4a5c at the top left, read 48 rows down because the menu bar (T430) covers the screen's top edge; "
            "#8a6a52 at the bottom right, within 14 a channel, read 80 rows up; the gradient is #856755 "
            "there). "
            "The dev/TEST image starts no development strip (T2744): its app and its piece file "
            "(/usr/share/rouge/dev/dev-strip.shell) are in the image, and with no file of that name in "
            "/etc/rouge/shell.d no process of the app runs and ours' journal names no piece `dev-strip`. "
            "Our client (shared memory), started as a service of the user's "
            "manager with no Wayland variable given, and a Flatpak app with only the Wayland socket, each fill "
            "90 to 101 % of their 280x176 window in their colour on the screen and report at least 10 frames. "
            "The desktop's portal service (rouge-portal.service) is running with the session, and the Flatpak app reads "
            "through the portal the dark that the person's ~/config/desktop/appearance.json says; the portal's front end has the desktop's name (XDG_CURRENT_DESKTOP) that "
            "the session gives, in its environment and in its own unit (T341). "
            "The larger text of GTK apps (rouge-portal-gtk-style.service, T761) is on: the unit ran `rouge-gtk-style on` and ended, no process "
            "of it is left, $XDG_RUNTIME_DIR/rouge-gtk-style names gtk-3.0 and gtk-4.0, and the account's two gtk.css hold our part between "
            "its marks; with `off` in a drop-in the switch and both files are gone, and on again they are back; a line of the person's own "
            "after our part is there, once, after an `on` and after an `off`. "
            "Our colors (T482) are in GTK 4's gtk.css within 10 s of the person's asking for them in ~/config/desktop/appearance.json, "
            "and gone within 10 s of their taking that back; they are not there before. "
            "`rouge-session scale USER 1.5` answers scale 1.5 drawn the exact way, `... shrink` the shrink way, "
            "`... exact` the exact way again (T352), and `... 1.5x` prints the usage and exits 2, as "
            "`rouge-session scale --help` does. "
            "A Flatpak app asks the bus again half a second after it got SIGTERM from a stop of its scope and is answered, "
            "nothing of the scope is left within 4 s, and its xdg-dbus-proxy goes too when the app is ended by `flatpak kill` (T2292). "
            "`rouge-session stop` first has the apps end, one that runs as a service and one in a scope of its own, each by a stop "
            "of its unit and without an error (T2231); it ends the compositor and the logind session and returns to virtual terminal 1, and "
            "leaves the session's unit inactive with result success and no Wayland socket or lock in the runtime "
            "folder, no menu bar process and nothing in any session's cgroup of the user; "
            "then `rouge-accounts signout` exits 0 and the folder is unmounted. Signed in again with a session "
            "running, `rouge-accounts signout` alone exits 0 and leaves no process of the user, no session and the "
            "folder unmounted, the session's unit not started again; and so it does, in under 15 s, when the "
            "compositor of a third session is stopped by SIGSTOP (T1317)")
    title5 = "The compositor's crash: restarted in the same session up to the start limit, then the session ends"
    crit5 = ("Ours killed (SIGKILL) is started again by rouge-session@USER.service (NRestarts 1) in a new logind "
             "session, which is the person's display session and active, ours its leader, XDG_SESSION_ID naming it "
             "(in the manager too), holding the DRM device and an input device again; a service of the person that "
             "is not part of the session's target runs on (same process); the unit that brings terminal 1 forward "
             "does not run; graphical-session.target is active again and a unit PartOf= and "
             "WantedBy= it was stopped and started (new process, 'Stopped' in the journal); our client draws again "
             "(its colour on 90 to 101 % of its window, 10 frames or more). (d) Sampled in the VM across the kill, "
             "graphical-session.target is never active while the compositor is activating, failed or inactive "
             "(only while it is ready, running its ExecStartPost, or deactivating before its ExecStopPost), and is seen down while it "
             "restarts. (e) After the restart the runtime folder holds one Wayland socket and its lock, the one the "
             "manager's WAYLAND_DISPLAY names (the dead one removed or taken back). (g) A client connected at the "
             "kill (running for 60 s) has exited by the time the compositor is ready again: nothing is promised "
             "to clients across a restart. (h) The menu bar, a piece of the shell and ours' child, is one process "
             "before the kill and one again after it, a new one, the new compositor's child. In a new session, the "
             "third death within "
             "180 seconds (StartLimitBurst=3 counts the first start) leaves the unit failed, the session unit ended, no "
             "display session for the user, the screen on virtual terminal 1, no Wayland socket, no menu bar process "
             "and nothing in any session's cgroup of the user, and sign-out exits 0 "
             "and unmounts. (f) Ours failing before ready on its first start (given a DRM device that does not "
             "exist): `rouge-session start` fails, the compositor ran three times, the unit is then failed, no display "
             "session is left, the screen is on virtual terminal 1, and sign-out exits 0. (i) A restart that leaves "
             "the person with no login session for 13 s keeps the person's service manager (same process) and the "
             "service of (a). (j) The permission file written before the session's start is read by the "
             "compositor as the credential `permit` and is gone from the disk; the compositor started after the kill "
             "reads `none`, as does a session started with no file; a start that failed before ready leaves no file. (k) Three starts that hang, each ended by "
             "a stop command of 8 s more, still leave the unit failed with three runs and terminal 1 in front "
             "(T1317)")
    crit += (". Of the names that programs of the image own on the session's bus, and the two that the desktop will, none is one that an app would own by "
             "having it for its id (os/tests/bus-names-guest.py asks Flatpak; an id of nobody's is owned by its app)")
    user = "s1"
    pw = f"s1-{random.getrandbits(32):08x}"
    ours = "/usr/libexec/rouge-compositor"
    # The lock's stage, asked on the compositor's control socket.
    lock_stage = """python3 -I -c 'import glob, json, socket, sys
s = socket.socket(socket.AF_UNIX)
s.settimeout(10)
s.connect(glob.glob(sys.argv[1] + "/wayland-*.control")[0])
s.sendall(json.dumps({"cmd": "lock_state"}).encode() + bytes([10]))
a = s.makefile().readline().strip()
try:
    print(json.loads(a)["lock"]["stage"])
except (ValueError, KeyError, TypeError):
    print("an answer of another form:", a[:300])'"""
    size = (280, 176)
    colours = {"client": "e01b24", "flatpak": "2ec27e", "restarted": "1c71d8"}
    bar_app = "/usr/lib/rouge/apps/shell"  # the desktop's one program, the menu bar its first part (T809)
    bar_cmd = f"kit-react.mjs start --app {bar_app} "
    qsock = os.path.join(tempfile.mkdtemp(prefix="g3-"), "qmp.sock")
    d = overlay("G3")
    # And three sound cards, which play to nowhere and hear nothing: a line out, a line out with a line in,
    # speakers with a microphone. The names of their outputs and inputs are G24's (T2477).
    v = vm(d, "G3", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-audiodev", "none,id=g24", *(x for i, codec in enumerate(("output", "duplex", "micro"))
                                                             for x in ("-device", f"intel-hda,id=g24-{i}", "-device",
                                                                       f"hda-{codec},bus=g24-{i}.0,audiodev=g24")),
                                "-qmp", f"unix:{qsock},server=on,wait=off"])
    title32 = "What the portal's front end set for a connection that it made for an app stands"
    crit32 = ("os/tests/portal-connection-guest.py, as root beside the person's sound servers (task T2057). WirePlumber runs "
              "with the rule of os/files/sound/50-rouge-portal.conf, whose two files are root's. Two connections with the front "
              "end's words and rights, one for a picture and one for the cameras, stood in for, as the image's front end offers "
              "neither yet: the first knows of the made-up source that it was given and of what it needs to read it, the second "
              "of no source. Both lists are the same with a second source, and after the session manager was started again. The "
              "person's yes to the cameras for this app gives the camera to the second connection and nothing to the first; "
              "their no takes it back. Then the sound servers run as the image has them")
    ev32, checks32 = [], {}
    title36 = "Only the desktop reaches an app's menu"
    crit36 = ("os/tests/menu-reach-guest.py, as root beside the person's session (task T2367). A sandboxed app answers "
              "on a connection under its own name and on one with no name, and sends the menu's change signal. The "
              "desktop, played by the person's own program, reads and presses the menu on both, hears the signal, gets "
              "from the bus a handle of the peer's process (ProcessFD), and reads through that process the app's id and "
              "instance id. Another sandboxed app reads and presses nothing: not by the name, not by the connection's "
              "number, not by trying every number; neither connection is listed to it and no signal reaches it, also "
              "when it is started asking for the whole bus. With a ceiling of the test's own, which opens the boundary, "
              "the same calls are answered, so the refusals are the boundary's. No app takes the name under which menus "
              "are registered, one whose id that name begins with included; an app that asks to own it registers "
              "with the desktop that holds it and cannot take its place")
    ev36, checks36 = [], {}
    title39 = "An app gets nothing from the microphone until the person said yes to that app"
    crit39 = ("os/tests/microphone-guest.py, as root beside the person's sound servers (task T2299, os/files/microphone). The "
              "microphone is made up and plays a tone, and what is judged is what was recorded. The image's ceiling has an ask "
              "line: without one the desktop's dialog does not listen, and nobody would be asked. Two Flatpak apps with the "
              "sound permission; the person's answers are given to rouge-permissions as the desktop gives them, and to "
              "rouge-answers as Settings does. Without an answer an app sees one microphone and hears silence, and the question "
              "about the microphone alone comes with the app's own reason; three looks of a tenth of a second are told each and "
              "ask nothing. With the yes the same recording has the tone, also one that asks not to be moved, the app sees the "
              "real microphone alone, and the other app still has none. After a no an app gets no sound and sees no source, is not asked "
              "about again, and plays. What the computer plays is silence for an app after a yes, after a no and without an "
              "answer, and asking for it asks the person nothing. Where the computer has no microphone the question comes too. "
              "When the session manager starts again, a program outside and an app with a yes have the tone again, and one with "
              "a no does not. While rouge-answers does not come up, an app with a yes, pacat outside a sandbox and playing go "
              "on. Then a change is announced that it does not say: the rule calls it, the last tone comes within 3 s, and "
              "playing and pacat outside go on; once it is said the tone is back. A no in Settings ends the sound within 1 s "
              "(what it was is written down), also of a recording that asks not to be moved, is told as refused for ten seconds, "
              "and a yes there gives the tone. A connection that was shown the silent microphone keeps it with the yes, loses it "
              "with a no, and a new one does not see it. pacat and pw-record (which the desktop uses) outside a sandbox hear the "
              "tone. With one device that both plays and records, apps play with every answer and record with a yes, and a link "
              "made by hand from it to an app without one is taken down. The rule itself and its plugin hold with made-up events "
              "too (microphone-orders.lua). With both services masked and the folder of the changes away the sound servers "
              "start, an app plays and hears nothing, and pacat outside hears the tone; when they are back the yes counts. The "
              "rule and its plugin wrote no fault, and warned of what was away. Then the rule is covered in the same machine, "
              "and both apps, one without an answer and one with a no, must hear the tone: else this test shows nothing. The "
              "sound servers run as the image has them again.")
    ev39, checks39 = [], {}
    title47 = "The voice speaks with no network and without the person's folder"
    crit47 = ("os/tests/voice-guest.py, as root beside the person's sound servers (task T2423). Nothing of speech-dispatcher "
              "runs until its socket unit is started. A client of its protocol then has the same digits said in English, "
              "German and Korean, and the recording of the default output's monitor is not silence; the German and the Korean are "
              "each with more than 0.1 s more or less sound than the English; twelve short lines in a row are each "
              "spoken to the end. The server is in session.slice, its network namespace holds the loopback alone, the person's "
              "folder is empty for it, and its only modules are the image's eSpeak NG. With the units stopped, spd-say "
              "starts no server of its own. A sandboxed app that asks for the voice's folder in the runtime folder, the whole "
              "host and the session bus finds no socket of the voice and gets no answer from the manager over the bus, while "
              "the same look outside a sandbox finds the socket")
    ev47, checks47 = [], {}
    title48 = "The screen reader speaks a window through the speech service, again after the speech service or the reader was restarted, and the reader ends whole when killed"
    crit48 = ("os/tests/reader-guest.py, as root in the person's session (task T2423). Another program calls itself orca, and the "
              "manager's environment names another speech socket. The reader's unit is started: it has a "
              "network of its own, and its "
              "main process is Orca, in session.slice, and its unit file and drop-ins are under /usr. Its own code, with "
              "its unit's settings, says that letters are echoed and modifier and action keys are not. A GTK 3 window of the test is opened; "
              "speech-dispatcher's log (turned on by a drop-in of the test, on the speech service alone) holds the window's "
              "title, a button's name, a check box's name and state, and the new state once it is changed. The speech "
              "service is killed: another one is started and is given words again. The reader's unit is restarted "
              "while it runs: one reader is left, and it speaks. Its main process is "
              "killed: within two seconds nothing of the unit is left and nothing starts it again (the compositor alone "
              "does, T2603); a new start speaks again. A client of the server as the image has it is refused the log of "
              "everything spoken. No key is pressed. The time to ready and the memory of both are recorded, not judged")
    ev48, checks48 = [], {}
    title24 = "An app gets from the sound server what it needs to play and to record"
    crit24 = ("From inside a Flatpak app with the sound permission alone (org.rouge.Test.Sound): the server answers; "
              "a silent stream plays; a yes to the microphone given before the app's first start is gone after it; with "
              "the person's yes given then, and still kept, a recording gets the sound that the test feeds into a "
              "source of its own (without the yes it would be silence, T2299); there is no "
              "/dev/snd, which the machine itself has; loading a module is refused, to the app and to a program of the "
              "person's outside it. The machine's beeper is not a sound card, though the kernel has the driver for it. "
              "What the machine's sound cards give (QEMU's three: line outs, speakers, a line in, a microphone) reads as its "
              "kind, not as its chip; the two line outs are told apart by a number; and the identifiers that apps keep are "
              "the same with WirePlumber started without the image's names. For a made-up card's sockets, which QEMU has "
              "not, the image's naming library says Headphones, Digital Output and the screen's own name (T2477). "
              "Then, with a made-up card that has a digital output and one that has a screen (T2477): alone the digital "
              "one is taken, a connected screen comes before it, also after it was unplugged and plugged in again, and "
              "the person's choice of the digital one wins")
    ev, checks = [], {}
    ev5, rchecks = [], {}
    ev24, checks24 = [], {}
    title31 = "Game mode: a game in front gets the processor first, and everything is given back"
    crit31 = ("os/tests/game-mode-guest.py, as root with the person's session up (tasks T1955, spec 34). A game is a "
              "sleeping process in a scope of app.slice. `systemctl --user start rouge-game@UNIT.service` gives its unit "
              "CPUWeight 900, makes background.slice idle and takes logind's idle lock (cpu.weight, cpu.idle and "
              "systemd-inhibit's list read); a second game's mode ends the first. Given back (no weight of 900, "
              "background.slice at its own file's 30 and not idle, no lock, no unit) when the unit is stopped, when the "
              "whole unit or its program is killed, when the game ends, and when the compositor is killed. A unit that "
              "is not an app's, and an app that does not run, are refused and nothing is set. `rouge-update --auto` "
              "beside a game is put off and writes since when; with that moved 25 hours back it goes on to prepare "
              "(run without a network: it says it cannot reach the update)")
    ev31, checks31 = [], {}
    lost = False  # a fact was not read: the test ends there
    uid = mgr = U = ""

    def rcrun(cmd, timeout=300, lines=8):
        """A command's own exit status, and the end of its output."""
        _, out = v.run(f"{{ {cmd} ; }} > /run/g3/out 2>&1; echo rc=$?; cut -c1-300 /run/g3/out | tail -{lines}",
                       timeout=timeout)
        m = re.search(r"^rc=(\d+)$", out, re.M)
        return (int(m.group(1)) if m else -1), out

    def facts(cmd, timeout=60, maybe=()):
        """The lines name=value a command prints; `maybe`: printed only sometimes."""
        rc, out = v.run(cmd, timeout=timeout)
        return rc, out, vmtest.Facts(out, maybe)

    def snap():
        """The session's state, the compositor's and the helper's, in one call."""
        _, _, f = facts(
            f"sid=$(loginctl show-user {uid} -p Display --value 2>/dev/null); echo sid=$sid; "
            f"[ -n \"$sid\" ] && loginctl show-session \"$sid\" -p Active -p State; "
            f"echo leader=$([ -n \"$sid\" ] && loginctl show-session \"$sid\" -p Leader --value); "
            f"echo manager_session=$({mgr} systemctl --user show-environment 2>/dev/null | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo manager_pid=$(systemctl show -P MainPID user@{uid}.service); "
            f"echo canary=$({mgr} systemctl --user show -P MainPID g5-canary.service 2>/dev/null); "
            f"echo front_runs=$(journalctl -b -u rouge-screen@{user}.service -u rouge-screen-ended.service -o cat --no-pager | grep -c '^Finished'); "
            f"echo permit_file=$([ -e /run/rouge-session/{user}.permit ] && echo yes || echo no); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
            f"pid=$(pgrep -u {uid} -f '^{ours}' | head -1); echo comp_pid=$pid; "
            f"echo comp_session=$([ -n \"$pid\" ] && tr '\\0' '\\n' < /proc/$pid/environ | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo comp_drm=$([ -n \"$pid\" ] && ls -l /proc/$pid/fd | grep -c ' /dev/dri/card'); "
            f"echo comp_input=$([ -n \"$pid\" ] && ls -l /proc/$pid/fd | grep -c ' /dev/input/event'); "
            f"echo comp_permit=$([ -n \"$pid\" ] && cat /proc/$pid/root$(tr '\\0' '\\n' < /proc/$pid/environ | "
            f"sed -n 's/^CREDENTIALS_DIRECTORY=//p')/permit 2>&1 | head -c 80); "
            f"echo clients=$(pgrep -u {uid} -f '^/usr/libexec/rouge-test/graphics/rouge-gfx-client shm' | wc -l); "
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState -P SubState')} 2>/dev/null | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo restarts=$({comp_show(mgr, user, '-P NRestarts')} 2>/dev/null); "
            f"echo target=$({mgr} systemctl --user is-active graphical-session.target 2>/dev/null); "
            f"echo helper=$({mgr} systemctl --user is-active g3-helper.service 2>/dev/null); "
            f"echo helper_pid=$({mgr} systemctl --user show -P MainPID g3-helper.service 2>/dev/null); "
            f"echo sockets=$(ls /run/user/{uid} 2>/dev/null | grep '^wayland-' | tr '\\n' ' '); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment 2>/dev/null | sed -n 's/^WAYLAND_DISPLAY=//p'); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); "
            # The menu bar, a piece of the shell (T257 stage 4, T430): a child of
            # ours, so in its unit's cgroup; how many, and whose child.
            f"barp=$(pgrep -u {uid} -f '{bar_cmd}'); echo bar=$(echo $barp | wc -w); echo bar_pids=$(echo $barp); "
            f"echo bar_parents=$(for p in $barp; do awk '/^PPid:/ {{print $2}}' /proc/$p/status; done | tr '\\n' ' '); "
            f"echo cg_procs=$(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-*.scope/cgroup.procs 2>/dev/null | wc -l)",
            maybe=("Active", "State"))  # there is a session to show
        return f

    def draw(name, cmd, into=None, evs=None):
        """Run a drawing command as the user (in the background), read the
        screen while it draws, then its result line."""
        log = f"/run/g3/{name}.log"
        v.run(f"( {cmd} > {log} 2>&1 & )")
        end = time.time() + 120
        while time.time() < end:
            _, n = v.run(f"grep -c ' fps ' {log}; grep -c -E '^result mode=|: error:' {log}")
            n = [int(x) for x in n.split() if x.isdigit()] + [0, 0]
            if n[0] >= 2 or n[1] > 0:
                break
            time.sleep(1)
        _, _, px = screendump(qsock, f"G3-{name}")
        end = time.time() + 90
        while time.time() < end:
            if v.run(f"grep -q -E '^result mode=|: error:' {log}")[0] == 0:
                break
            time.sleep(1)
        _, out = v.run(f"grep -v ' fps ' {log} | cut -c1-300 | tail -20; grep ' fps ' {log} | tail -1")
        n = px.count(bytes.fromhex(colours[name]))
        exp = size[0] * size[1]
        m = re.search(r"result mode=\S+ frames=(\d+)", out)
        frames = int(m.group(1)) if m else 0
        (checks if into is None else into)[f"{name} draws"] = 0.9 * exp <= n <= 1.01 * exp and frames >= 10
        (ev if evs is None else evs).append(f"--- {name}: {n} pixels of #{colours[name]} for {exp} ({n / exp:.3f}); {frames} frames\n{out}")

    try:
        v.start()
        v.login(300)
        if v.run("command -v rouge-session")[0] != 0:
            v.poweroff()
            record("G3", title, crit, "recorded", "this image has no rouge-session (accounts variant without our service)")
            return
        v.run("mkdir -p /run/g3 && chmod 755 /run/g3", check=True)
        rc1, out1 = rcrun(f"NEWPASSWORD='{pw}' rouge-accounts create {user} --size 1G", lines=3)
        rc2, out2 = rcrun(f"PASSWORD='{pw}' rouge-accounts signin {user}", lines=3)
        rc3, _ = v.run(f"mountpoint -q /home/{user}")
        checks["created and signed in"] = rc1 == 0 and rc2 == 0 and rc3 == 0
        # A group of the person's beside their own, for the session to keep.
        v.run(f"echo 'g3-other:x:4242:{user}' >> /etc/group", check=True)
        ev.append(f"--- create (rc {rc1})\n{out1}\n--- sign-in (rc {rc2})\n{out2}")
        _, ids = v.run(f"id -u {user}; id -g {user}")
        uid, gid = ids.split()[:2]
        mgr = (f"setpriv --reuid={uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin HOME=/home/{user} "
               f"XDG_RUNTIME_DIR=/run/user/{uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus")
        # A service of the user's manager: the environment a session gives.
        U = f"{mgr} systemd-run --user --wait --pipe --quiet --collect --"

        # The Flatpak app, installed before the session exists.
        v.run(f"systemctl start user@{uid}.service")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "flatpak-repo.sh"), "/run/g3/flatpak-repo.sh")
        rc0, out = rcrun("bash /run/g3/flatpak-repo.sh /run/g3/repo-dir wayland", lines=5)
        rc, out2 = rcrun(f"{U} sh -c 'flatpak remote-add --user --gpg-import=/run/g3/repo-dir/key.gpg rouge-test "
                         f"file:///run/g3/repo-dir/repo && flatpak install --user -y --noninteractive rouge-test "
                         f"org.rouge.Test.Wayland'", timeout=900, lines=5)
        checks["Flatpak app installed"] = rc0 == 0 and rc == 0
        ev.append(f"--- test repository and install (rc {rc})\n{out}\n{out2}")
        _, before = v.run(f"ls /run/user/{uid} | grep -c '^wayland-'; {mgr} systemctl --user show-environment | grep -c WAYLAND_DISPLAY")
        ev.append(f"--- before the session: Wayland sockets, WAYLAND_DISPLAY in the manager: {before.split()}")
        # The sound servers wait for the session (T1570): this account's manager
        # runs with none, which is when rtkit refuses them, for good.
        servers = f"{mgr} systemctl --user is-active pipewire.service pipewire-pulse.service | tr '\\n' ' '"
        _, early = v.run(servers)
        checks["the sound servers are not started before a session"] = early.split() == ["inactive", "inactive"]
        ev.append(f"--- pipewire, pipewire-pulse before the session: {early.split()}")

        # Without the play set's two windows (kit/play.bst): the clients below
        # are started by nobody's press, and beside a window that has the
        # keyboard such a one opens under it (T511), its pixels covered. The
        # same when the session's target starts again after a crash (G5).
        v.run("mkdir -p /run/systemd/user && ln -sfn /dev/null /run/systemd/user/rouge-dev-apps.service && "
              f"{mgr} systemctl --user daemon-reload", check=True)
        # A permission to open (G5 (j)): root's, as the sign-in screen's helper
        # will write it (T1306).
        v.run(f"mkdir -p /run/rouge-session && chmod 755 /run/rouge-session && "
              f"(umask 077; echo g5 > /run/rouge-session/{user}.permit)", check=True)
        # No option: ours, which chooses its renderer itself (T301).
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=40)
        checks["session starts"] = rc == 0
        ev.append(f"--- rouge-session start (rc {rc})\n{out}")
        _, _, o = facts(
            f"echo program=$({comp_show(mgr, user, '-P ExecStart')} 2>/dev/null | sed -n 's/.*path=\\([^ ;]*\\).*/\\1/p' | head -1); "
            f"echo notify=$({comp_show(mgr, user, '-P NotifyAccess')} 2>/dev/null); "
            f"echo envfiles=$({comp_show(mgr, user, '-P EnvironmentFiles')} 2>/dev/null); "
            f"echo dropins=$({comp_show(mgr, user, '-P DropInPaths')} 2>/dev/null); "
            f"echo own_unit=$({mgr} systemctl --user list-unit-files --no-legend 'rouge-compositor*' 2>/dev/null | wc -l); "
            f"echo pixman=$(journalctl -b _UID={uid} -o cat --no-pager | grep -c 'EGL device is a software one: drawing with pixman')")
        checks["ours by default, run by the session's unit"] = (
            o.get("program") == ours and o.get("notify") == "main"
            # One file of variables, root's: the session's terminal (T1980).
            and o.get("envfiles") == f"/run/rouge-session/{user}.tty (ignore_errors=yes)"
            and "50-rouge-session" not in o.get("dropins", "") and o.get("own_unit") == "0")
        checks["ours chose software rendering itself"] = (
            int(o.get("pixman") or 0) >= 1 and "software rendering" not in out and "hardware rendering" not in out)
        ev.append(f"--- the unit and the renderer\n{o}")
        rc, out, f = facts(
            f"sid=$(loginctl show-user {uid} -p Display --value); echo sid=$sid; "
            f"loginctl show-session \"$sid\" -p Name -p Service -p Type -p Class -p Seat -p TTY -p VTNr -p Remote "
            f"-p Active -p State -p Leader; "
            f"echo leader_cgroup=$(cut -d: -f3- /proc/$(loginctl show-session \"$sid\" -p Leader --value)/cgroup); "
            f"pid=$(pgrep -u {uid} -f '^{ours}' | head -1); echo comp_pid=$pid; "
            f"[ -n \"$pid\" ] && {{ echo comp_uids=$(awk '/^Uid:/ {{print $2\"/\"$3}}' /proc/$pid/status); "
            f"echo comp_cgroup=$(cut -d: -f3- /proc/$pid/cgroup); "
            f"echo comp_session=$(tr '\\0' '\\n' < /proc/$pid/environ | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo comp_drm=$(ls -l /proc/$pid/fd | grep -c ' /dev/dri/card'); "
            f"echo comp_input=$(ls -l /proc/$pid/fd | grep -c ' /dev/input/event'); "
            f"echo comp_stdin=$(readlink /proc/$pid/fd/0); echo comp_oom=$(cat /proc/$pid/oom_score_adj); }}; "
            # The compositor's and every process of its session's scope.
            f"echo caps=$(for p in $(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-$sid.scope/cgroup.procs); do "
            f"sed -n 's/^Cap\\(Prm\\|Eff\\|Amb\\):[[:space:]]*//p' /proc/$p/status; done | sort -u | tr '\\n' ' '); "
            f"echo main=$({comp_show(mgr, user, '-P MainPID')}); "
            f"echo scope_oom=$(systemctl show -P OOMPolicy session-$sid.scope); "
            f"echo scope_weight=$(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-$sid.scope/cpu.weight); "
            f"echo manager_session=$({mgr} systemctl --user show-environment | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo comp_count=$(pgrep -f '^{ours}' | wc -l); echo root_comp=$(pgrep -u 0 -f '^{ours}' | wc -l); "
            f"echo anvil=$(pgrep -x anvil | wc -l); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); echo seatd=$(systemctl is-active seatd.service); "
            f"echo target=$({mgr} systemctl --user is-active graphical-session.target); "
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState')}); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment | sed -n 's/^WAYLAND_DISPLAY=//p'); "
            f"echo sockets=$(ls /run/user/{uid} | grep '^wayland-' | tr '\\n' ' ')",
            # These need a session to show, or a compositor that runs.
            maybe=("Name", "Service", "Type", "Class", "Seat", "TTY", "VTNr", "Remote", "Active", "State", "Leader",
                   "comp_uids", "comp_cgroup", "comp_session", "comp_drm", "comp_input", "comp_stdin", "comp_oom"))
        sid = f.get("sid", "")
        checks["logind session"] = (bool(sid) and f.get("Name") == user and f.get("Service") == "rouge-signin"
                                    and f.get("Type") == "wayland" and f.get("Class") == "user"
                                    and f.get("Seat") == "seat0" and f.get("VTNr") == "8"
                                    and f.get("Remote") == "no" and f.get("Active") == "yes" and f.get("vt") == "tty8"
                                    and f.get("Leader") == f.get("comp_pid") == f.get("main") != ""
                                    and f.get("leader_cgroup") == f"/user.slice/user-{uid}.slice/session-{sid}.scope")
        checks["ours as the user"] = (f.get("comp_uids") == f"{uid}/{uid}" and f.get("root_comp") == "0"
                                      and f.get("comp_count") == "1" and f.get("anvil") == "0" and
                                      f.get("comp_cgroup") == f"/user.slice/user-{uid}.slice/session-{sid}.scope")
        checks["a part of the desktop killed for lack of memory does not end the session (OOMPolicy)"] = f.get("scope_oom") == "continue"
        checks["no capability in the session's scope"] = f.get("caps", "").split() == ["0000000000000000"]
        checks["the weight of the session's scope, the OOM score, no terminal as input"] = (
            f.get("scope_weight") == "1000" and f.get("comp_oom") == "200" and f.get("comp_stdin") == "/dev/null"
            and f.get("manager_session") == sid)
        checks["ours on the session's seat"] = (f.get("comp_session") == sid and int(f.get("comp_drm") or 0) >= 1
                                                and int(f.get("comp_input") or 0) >= 1 and f.get("seatd") != "active")
        # The password check's socket is opened to our own sessions alone: the
        # compositor holds its group and is answered; a program of the person's
        # in their service manager cannot connect.
        sock = "/run/rouge/accounts-check"
        connect = f"import socket; socket.socket(socket.AF_UNIX).connect('{sock}'); print('connected')"
        _, _, c = facts(
            f"g=$(getent group rouge-lock | cut -d: -f3); pid={f.get('comp_pid') or 0}; echo socket=$(stat -c %a:%U:%G {sock}); "
            f"echo held=$([ -n \"$g\" ] && grep '^Groups:' /proc/$pid/status | grep -cw \"$g\"); "
            # The person's own groups, one of them the test's: kept beside it.
            f"echo own=$(id -G {user}); "
            f"echo missing=$(for i in $(id -G {user}); do grep -E '^(Gid|Groups):' /proc/$pid/status | grep -qw $i || echo $i; done); "
            f"echo answered=$(journalctl -b _PID=$pid -o cat --no-pager | grep -c 'the password can be checked'); "
            f"echo theirs=$({mgr} systemd-run --user --pipe --wait --collect -q python3 -I -c \"{connect}\" 2>&1 | tail -n 1)")
        checks["the password check's socket is opened to our own sessions alone"] = (
            c.get("socket") == "660:root:rouge-lock" and c.get("held") == "1" and int(c.get("answered") or 0) >= 1
            and c.get("theirs") == "PermissionError: [Errno 13] Permission denied")
        checks["the compositor keeps the person's own groups"] = "4242" in c.get("own", "").split() and c.get("missing") == ""
        ev.append(f"--- the password check's socket\n{c.out}")
        # A service that was killed and came back answers the same compositor,
        # on a new connection.
        _, _, c = facts(
            f"pid={f.get('comp_pid') or 0}; n() {{ journalctl -b _PID=$pid -o cat --no-pager | grep -c 'the password can be checked'; }}; "
            f"echo before=$(n); systemctl kill --signal=KILL rouge-accounts.service; echo killed=$?; "
            f"for i in $(seq 90); do [ $(n) -gt 1 ] && break; sleep 1; done; echo after=$(n); "
            f"echo service=$(systemctl is-active rouge-accounts.service)", timeout=180)
        checks["the compositor is answered again after the account service was killed"] = (
            c.get("killed") == "0" and c.get("service") == "active" and int(c.get("after") or 0) > int(c.get("before") or 0) >= 1)
        ev.append(f"--- after the account service was killed\n{c.out}")
        checks["session target and socket"] = (f.get("target") == "active" and f.get("compositor") == "active"
                                                and bool(f.get("manager_wayland"))
                                                and f.get("manager_wayland", "-") in f.get("sockets", ""))
        ev.append(f"--- the session (rc {rc})\n{out}")
        # The threads that move sound are real time (T1570): after the sign-in,
        # and again once a sound tool has started the servers by their sockets.
        threads = (f"for p in $(pgrep -u {uid} -x 'pipewire|pipewire-pulse|wireplumber'); do for t in /proc/$p/task/*; do "
                   "case $(cat $t/comm) in data-loop*) echo \"thread $(cat /proc/$p/comm) "
                   "$(chrt -p ${t##*/} | sed -n 's/.*scheduling policy: //p')\";; esac; done; done")

        def sound_is_real_time():
            end = time.time() + 30
            while True:
                _, o = v.run(threads, timeout=60)
                found = [l.split()[1:] for l in o.splitlines() if l.startswith("thread ")]
                # Four threads: WirePlumber has two.
                ok = ({f[0] for f in found} == {"pipewire", "pipewire-pulse", "wireplumber"}
                      and len(found) >= 4 and all(f[1].startswith("SCHED_RR") for f in found))
                if ok:
                    return ok, o
                if time.time() > end:
                    # With systemd's own lines: a killed rtkit is one of them.
                    return ok, o + v.run("journalctl -u rtkit-daemon -b -o cat --no-pager | tail -20", timeout=60)[1]
                time.sleep(1)

        ok_rt, o = sound_is_real_time()
        checks["the threads that move sound are real time after the sign-in"] = ok_rt
        ev.append(f"--- the sound servers' data threads\n{o}")
        v.run(f"{mgr} systemctl --user stop pipewire.service pipewire-pulse.service wireplumber.service", timeout=60)
        rc, o = rcrun(f"{U} sh -c 'pactl info | head -3'", timeout=60, lines=3)
        ok_rt, o2 = sound_is_real_time()
        checks["a sound tool starts the stopped servers, real time again"] = rc == 0 and ok_rt
        ev.append(f"--- after a stop, by a sound tool (rc {rc})\n{o}\n{o2}")
        # Again and again within rtkit's 20 s: with its own limit of 25
        # requests the third start of the servers ran without real time
        # (T1717; 8 requests a start). reset-failed: systemd allows a unit 5
        # starts in 10 s, which is not what is tested here.
        # WirePlumber's own log of its two module-rt, one for each context:
        # each says that the portal is off (T1810). A WirePlumber that no
        # longer reads our line shows here, not by a thread now and then.
        v.run(f"{mgr} systemctl --user set-environment WIREPLUMBER_DEBUG=2,mod.rt:5", timeout=60)
        rounds = []
        for _ in range(4):
            v.run(f"{mgr} sh -c 'systemctl --user stop pipewire.service pipewire-pulse.service wireplumber.service; "
                  "systemctl --user reset-failed pipewire.service pipewire-pulse.service wireplumber.service'", timeout=60)
            rc, o = rcrun(f"{U} sh -c 'pactl info | head -3'", timeout=60, lines=3)
            ok_rt, o2 = sound_is_real_time()
            rounds.append(rc == 0 and ok_rt)
            if not rounds[-1]:
                ev.append(f"--- round {len(rounds)} (rc {rc})\n{o}\n{o2}")
                break
        checks["the sound servers restarted again and again, real time each time"] = all(rounds)
        _, o = v.run(f"sleep 1; journalctl _PID=$({mgr} systemctl --user show -P MainPID wireplumber.service) "
                     "-o cat --no-pager | grep -c 'Portal Realtime disabled'", timeout=60)
        v.run(f"{mgr} systemctl --user unset-environment WIREPLUMBER_DEBUG", timeout=60)
        checks["WirePlumber's two modules ask the priority service themselves"] = "2" in o.split()
        ev.append(f"--- WirePlumber's modules with the portal off\n{o}")
        # rtkit under its own RLIMIT_RTTIME is killed after some thousands of
        # requests, and the requests then waiting are lost without a word
        # (T1717): too many for a test to make, so the limit itself is judged.
        _, own = v.run("grep 'Max realtime timeout' /proc/$(pidof rtkit-daemon)/limits", timeout=60)
        checks["rtkit is under no real-time limit of its own"] = own.split()[3:5] == ["unlimited", "unlimited"]
        ev.append(f"--- rtkit's own limit\n{own}")
        ev.append(f"--- restarts in a row: {rounds}")
        # G24: what an app gets from the sound server. The device folder is made
        # by the sequencer's module, so the machine needs no sound card.
        rc, o = rcrun(f"{U} sh -c 'flatpak install --user -y --noninteractive rouge-test org.rouge.Test.Sound'",
                      timeout=600, lines=3)
        checks24["the test app installed"] = rc == 0
        ev24.append(f"--- install (rc {rc})\n{o}")
        _, o = v.run("modprobe snd-seq; ls /dev/snd", timeout=60)
        checks24["the machine has a device folder"] = "seq" in o.split()
        ev24.append(f"--- /dev/snd of the machine\n{o}")
        rc, o = rcrun(f"{mgr} pw-cli create-node adapter '{{ factory.name=support.null-audio-sink node.name=g24-null "
                      "media.class=Audio/Source/Virtual audio.position=[FL FR] object.linger=true }' && "
                      f"sleep 1 && {mgr} pactl list short sources", timeout=60)
        checks24["the null source is there"] = rc == 0 and "g24-null" in o
        ev24.append(f"--- the sources (rc {rc})\n{o}")
        # Something to hear in one of that source's two channels (no byte of
        # it is zero, so about half of what is recorded is not), and the
        # person's yes to the app, as Settings gives it: without the yes the app
        # would get as many bytes, all of them silence (T2299, os/files/microphone).
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "microphone-guest.py"), "/run/g3/microphone-guest.py")
        v.run("yes | head -c 6000000 > /run/g3/g24.raw; chmod 644 /run/g3/g24.raw", timeout=60)
        rc, o = rcrun(f"{mgr} systemd-run --user --collect -q -u g24-sound pw-play --raw --format=s16 --rate=48000 "
                      "--channels=1 --target=0 -P '{ node.name=g24-sound }' /run/g3/g24.raw && sleep 1 && "
                      f"{mgr} pw-link g24-sound:output_MONO g24-null:input_FL", timeout=60)
        ev24.append(f"--- the sound into the source (rc {rc})\n{o}")

        def answers24(method, **parameters):
            _, out = v.run(f"{U} python3 -I /run/g3/microphone-guest.py call /run/rouge-answers/answers "
                           f"com.rougeos.Answers.{method} {shlex.quote(json.dumps(parameters))} 2>&1 | tail -1", timeout=60)
            ev24.append(f"--- {method}: {out.strip()[-600:]}")
            try:
                reply = json.loads(out.strip().splitlines()[-1])[1]
                return None if "error" in reply else reply["parameters"]
            except (ValueError, IndexError, KeyError, TypeError):
                return None

        def yes24():
            revision = (answers24("Read") or {}).get("revision")
            return answers24("Save", app="org.rouge.Test.Sound", origin="settings",
                             answers=[{"word": "microphone", "yes": True}], revision=revision) is not None

        def kept24():
            """What Read says is kept for the app and the microphone."""
            apps = (answers24("Read", app="org.rouge.Test.Sound") or {}).get("apps") or [{}]
            return next((w.get("state") for w in apps[0].get("words", []) if w.get("word") == "microphone"), None)

        # An app's first start drops what was said about it before
        # (os/services/answers/README.md, "The dialog at a start": "Another
        # install than the one kept is another app, and so is the first one:
        # what was said before is dropped in the same save."). A yes given
        # before it is tried here; the test's own is given after it, when a
        # person can give one in Settings. The next step is that first start.
        is_early = yes24()
        # The machine has a beeper and the kernel a driver that makes a sound
        # card of it (T1828).
        _, o = v.run("ls -d /sys/devices/platform/pcspkr; grep -c '/snd-pcsp' /usr/lib/modules/$(uname -r)/modules.dep; "
                     "ls -d /sys/module/snd_pcsp", timeout=60)
        checks24["the beeper is no sound output"] = (
            "/sys/devices/platform/pcspkr\n1\n" in o.replace("\r", "") and "\n/sys/module/snd_pcsp" not in o.replace("\r", ""))
        ev24.append(f"--- the beeper\n{o}")
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "sound-guest.sh"), "/run/g3/sound-guest.sh")
        rc, o = rcrun(f"timeout 60 {U} sh -c 'flatpak run --command=bash org.rouge.Test.Sound -s "
                      "< /run/g3/sound-guest.sh'", timeout=90, lines=12)
        got = dict(l.split("=", 1) for l in o.splitlines() if "=" in l and not l.startswith("rc="))
        ev24.append(f"--- inside the app (rc {rc})\n{o}")
        checks24["a yes given before the app's first start does not count"] = is_early and kept24() == "unanswered"
        is_yes = yes24()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "sound-graph.py"), "/run/g3/sound-graph.py")
        checks24["the person's yes is kept right before the recording"] = is_yes and kept24() == "yes"
        rc, o = rcrun(f"timeout 60 {U} flatpak run --command=bash org.rouge.Test.Sound -c '{G24_RECORD}' "
                      f"| python3 -I -c '{G24_COUNT}' > /run/g3/g24.app & sleep 3; "
                      f"{mgr} pw-dump -r /run/user/{uid}/pipewire-0-manager | python3 -I /run/g3/sound-graph.py; "
                      f"timeout 20 {U} sh -c '{G24_OUTSIDE}' | python3 -I -c '{G24_COUNT}' | sed s/^/outside-/; "
                      "wait; cat /run/g3/g24.app", timeout=120, lines=30)
        got |= dict(l.split("=", 1) for l in o.splitlines() if l.startswith(("recorded=", "sound=", "outside-sound=")))
        ev24.append(f"--- the app's recording, what hears what, and the same source outside (rc {rc})\n{o}")
        _, o = v.run(f"journalctl _UID={uid} -b -o short-monotonic --no-pager -t wireplumber "
                     "| grep -aE 'rouge-microphone|rouge-local-call|CRITICAL|traceback' | tail -12 | cut -c1-300", timeout=60)
        ev24.append(f"--- what the microphone's rule said\n{o}")
        checks24["the server answers the app"] = got.get("info") == "0"
        checks24["the app plays"] = got.get("play") == "0"
        heard, outside = (got.get(k, "").strip() for k in ("sound", "outside-sound"))
        if outside.isdigit() and int(outside) > 48000:
            checks24["with the person's yes the app records the source's sound"] = (
                is_yes and got.get("recorded", "").strip() == "960000" and heard.isdigit() and int(heard) > 240000)
        else:
            checks24["the test's source is silent: nothing is said of the app's recording"] = False
        # The tests after this one begin without the yes.
        answers24("Forget", app="org.rouge.Test.Sound")
        v.run(f"{mgr} systemctl --user stop g24-sound", timeout=60)
        checks24["the app has no device folder"] = got.get("devices") == "no"
        checks24["the app is refused a module"] = got.get("load", "0") != "0" and "denied" in got.get("answer", "").lower()
        rc, o = rcrun(f"{mgr} pactl load-module module-null-sink sink_name=g24-host; echo load=$?; "
                      f"{mgr} pactl list short sinks", timeout=60)
        checks24["a program outside the app is refused one too"] = (
            "load=1" in o and "denied" in o.lower() and "g24-host" not in o and "g24-asked" not in o)
        ev24.append(f"--- outside the app\n{o}")
        g24_output_choice(v, mgr, checks24, ev24)
        # G32, beside the same sound servers.
        g32_portal_connections(v, user, checks32, ev32)
        g36_menu_reach(v, user, checks36, ev36)
        g47_voice(v, user, checks47, ev47)
        g48_reader(v, user, checks48, ev48)
        # G39, the same: the microphone and the person's answers.
        g39_microphone(v, user, checks39, ev39)
        # READY=1 is sent once the shell's pieces that show something are in
        # (T1505); at the bound of 2 s it is a fault.
        _, ready = v.run(f"{comp_log(uid)} --no-pager -o cat | grep -a 'session: READY=1' | cut -c1-300 | head -5",
                         timeout=60)
        said = ready_said(ready)
        if said == "dock late":
            checks["RECORDED, no pass: the session was ready at the bound, without the dock's space alone (T2434)"] = True
            ev.append("--- RECORDED: the dock's space came after 2 s (T2434); the menu bar and every other piece were in")
        else:
            checks["the session is ready once its shell is in, not at the bound"] = said == "in"
        ev.append(f"--- what the compositor says of its READY=1\n{ready}")
        _, stage = v.run(f"{lock_stage} /run/user/{uid}; tr '\\0' ' ' < /proc/$(pgrep -u {uid} -f '^{ours}')/cmdline", timeout=60)
        checks["the test image's session starts open, by its option"] = (
            stage.split()[:1] == ["open"] and "--start open" in stage)
        ev.append(f"--- the lock's stage and the compositor's command line\n{stage}")
        _, alog = v.run(f"{comp_log(uid)} --no-pager -o cat | "
                        f"grep -aiE 'seat|logind|session|primary gpu|GL Renderer|pixman|EGL|renderer|listening|ERROR|panicked' | "
                        f"cut -c1-240 | head -25", timeout=60)
        ev.append(f"--- the compositor's journal (seat, renderer, errors)\n{alog}")

        # A piece of the shell (T257 stage 4) from /usr/share/rouge/shell.d,
        # started by ours: the menu bar. And the wallpaper, which ours draws
        # itself (T810, desktop/compositor/src/wallpaper.rs: #3d4a5c at the
        # top left to #8a6a52 at the bottom right) under everything: no
        # program for it runs or is installed.
        end, piece = time.time() + 90, {}
        while time.time() < end:
            _, _, piece = facts(
                f"echo piece=$(stat -c %U:%a /usr/share/rouge/shell.d/shell.shell 2>/dev/null); "
                f"echo background=$(ls -d /usr/share/rouge/shell.d/background.shell /usr/lib/rouge/apps/background 2>/dev/null | wc -l); "
                f"echo background_runs=$(pgrep -u {uid} -f 'kit-react.mjs start --app /usr/lib/rouge/apps/background ' | wc -l); "
                f"pid=$(pgrep -u {uid} -f '{bar_cmd}' | head -1); echo bar_pid=$pid; "
                f"[ -n \"$pid\" ] && echo bar_ppid_is_ours=$([ \"$(awk '/^PPid:/ {{print $2}}' /proc/$pid/status)\" = "
                f"\"$(pgrep -u {uid} -f '^{ours}' | head -1)\" ] && echo yes || echo no); "
                f"echo bar_log=\"$(journalctl -b _UID={uid} --no-pager -o cat 2>/dev/null | grep -F -e 'shell process `shell`' | tail -3 | cut -c1-200 | tr '\\n' '|')\"",
                maybe=("bar_ppid_is_ours",))  # needs a menu bar that runs
            if piece.get("bar_pid") and piece.get("bar_ppid_is_ours"):
                break
            time.sleep(2)
        time.sleep(5)
        bw, bh, bpx = screendump(qsock, "G3-background")

        def at(x, y):
            i = (y * bw + x) * 3
            return tuple(bpx[i:i + 3])

        def near(c, want, tol=14):
            return all(abs(a - b) <= tol for a, b in zip(c, want))
        # The bottom right is read 80 rows up, clear of what lies along the
        # bottom edge. The gradient there is #856755, within 14 of its corner's.
        # The top left is read 48 rows down: the menu bar (kit/launcher.bst,
        # T430) covers the screen's top edge.
        tl, br = at(4, 48), at(bw - 5, bh - 80)
        checks["the menu bar, a piece of the shell, started by ours"] = (
            piece.get("piece") == "root:644" and bool(piece.get("bar_pid")) and piece.get("bar_ppid_is_ours") == "yes")
        checks["the wallpaper, drawn by ours with no program"] = (
            piece.get("background") == "0" and piece.get("background_runs") == "0"
            and near(tl, (0x3d, 0x4a, 0x5c)) and near(br, (0x8a, 0x6a, 0x52)))
        # No development strip (T2744). Read once the menu bar is in and the
        # screen drawn: ours starts every piece of shell.d together.
        _, strip = v.run(
            "test -f /usr/lib/rouge/apps/dev-strip/dist/app.mjs && test -f /usr/share/rouge/dev/dev-strip.shell && echo held=yes; "
            "test -e /etc/rouge/shell.d/dev-strip.shell || echo brought_back=no; "
            f"echo runs=$(pgrep -u {uid} -f 'kit-react.mjs start --app /usr/lib/rouge/apps/dev-strip ' | wc -l); "
            f"echo named=$(journalctl -b _UID={uid} --no-pager -o cat | grep -a -c -F 'shell process `dev-strip`'); "
            f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -F 'dev-strip' | cut -c1-200 | head -5", timeout=60)
        said = strip.split()
        checks["no development strip: the image holds it, and no process or piece of it runs"] = (
            bool(piece.get("bar_pid")) and all(w in said for w in ("held=yes", "brought_back=no", "runs=0", "named=0")))
        ev.append(f"--- the development strip (T2744)\n{strip}")
        ev.append(f"--- the wallpaper: top left (48 rows down) {bytes(tl).hex()}, bottom right (80 rows up) {bytes(br).hex()} "
                  f"(want 3d4a5c and 8a6a52, within 14 a channel); picture G3-background.png\n{piece}")
        # The threads that make a frame ask for short turns, so that they run
        # at once when they wake on a busy computer (D419; T1577, T1578): the
        # compositor's first thread, and of an app its first (it draws) and the
        # one that runs its JavaScript. No other thread does.
        _, turns = v.run(f"for w in \"ours $(pgrep -u {uid} -f '^{ours}' | head -1)\" \"bar {piece.get('bar_pid') or 0}\"; do "
                         "set -- $w; for t in /proc/$2/task/*; do echo \"turn $1 $2 ${t##*/} "
                         "$(chrt -p ${t##*/} | sed -n 's/.*runtime parameter: //p') $(cat $t/comm)\"; done; done", timeout=60)
        rows = [l.split()[1:] for l in turns.splitlines() if l.startswith("turn ") and len(l.split()) >= 5]
        short = {who: [tid == pid for w, pid, tid, ns, *_ in rows if w == who and ns == want]
                 for who, want in (("ours", "300000"), ("bar", "500000"))}
        checks["the threads that make a frame have their short turns, and no other"] = (
            short["ours"] == [True] and sorted(short["bar"]) == [False, True])
        ev.append(f"--- each thread's turn in nanoseconds: who, process, thread, turn, name\n{turns}")

        if checks["session starts"]:
            _, _, px = screendump(qsock, "G3-session")
            draw("client", f"{U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['client']} "
                           f"--size {size[0]}x{size[1]} --seconds 8")
            _, inside = v.run(f"{U} flatpak run --command=bash org.rouge.Test.Wayland -c "
                              f"'echo WAYLAND_DISPLAY=$WAYLAND_DISPLAY; echo $XDG_RUNTIME_DIR/*' 2>&1 | head -12", timeout=180)
            ev.append(f"--- inside the sandbox\n{inside}")
            draw("flatpak", f"{U} flatpak run org.rouge.Test.Wayland shm --color {colours['flatpak']} "
                            f"--size {size[0]}x{size[1]} --seconds 8")
            # The desktop's portal service (T341) in a real session, with
            # nothing set by hand: started with it, and asked by the app.
            # What it does with a damaged file, or gone, is accounts' F15.
            v.run(f"{U} sh -c 'printf \"{{\\\"colorScheme\\\":\\\"dark\\\"}}\" > ~/config/desktop/.new && "
                  "mv ~/config/desktop/.new ~/config/desktop/appearance.json'")
            time.sleep(0.5)
            _, state = v.run(f"{mgr} systemctl --user show -P ActiveState -P SubState rouge-portal.service")
            rcp, said = rcrun(f"{U} flatpak run --command=bash org.rouge.Test.Wayland -c 'gdbus call --session --timeout 20 "
                              "--dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop "
                              "--method org.freedesktop.portal.Settings.ReadOne org.freedesktop.appearance color-scheme'", timeout=60, lines=3)
            checks["a Flatpak app reads the person's dark through the portal service, started with the session"] = (
                state.split() == ["active", "running"] and rcp == 0 and "uint32 1" in said)
            ev.append(f"--- the portal service: {' '.join(state.split())}; what the app read (rc {rcp}): {said}")
            # The desktop's name stands in the session's unit and in the front
            # end's own (T341): the two must agree.
            _, names = v.run(f"{mgr} systemctl --user show-environment | sed -n 's/^XDG_CURRENT_DESKTOP=/manager=/p'; "
                             f"tr '\\0' '\\n' < /proc/$({mgr} systemctl --user show -P MainPID xdg-desktop-portal.service)/environ | "
                             "sed -n 's/^XDG_CURRENT_DESKTOP=/front=/p'; "
                             f"{mgr} systemctl --user show -P Environment xdg-desktop-portal.service | sed 's/^/unit=/'")
            named = dict(re.findall(r"^(\w+)=(.*)$", names, re.M))
            checks["the portal's front end has the desktop's name that the session gives"] = (
                bool(named.get("manager")) and named.get("front") == named["manager"]
                and named.get("unit") == f"XDG_CURRENT_DESKTOP={named['manager']}")
            ev.append(f"--- the desktop's name: {named}")
            # The larger text of GTK apps (T761), on in the image: its unit has
            # run at the session's start. Off as a drop-in says it, and on
            # again; then both once more with a line of the person's own
            # standing after our part.
            gtk = "rouge-portal-gtk-style.service"
            styles = f"/home/{user}/config/xdg/config"
            own = "label { color: red; }"

            def gtk_style():
                # For each version: our part's three lines, counted between its
                # two marks; the person's line anywhere, and after our part;
                # whether the file is there.
                _, o = v.run(f"{mgr} systemctl --user show -P ActiveState -P SubState -P Result {gtk} | tr '\\n' ' ' | sed 's/^/state=/'; echo; "
                             f"echo \"does=$({mgr} systemctl --user show -P ExecStart {gtk} | sed 's/.*argv\\[\\]=\\([^;]*\\) ;.*/\\1/')\"; "
                             f"echo procs=$(pgrep -u {uid} -f rouge-gtk-style | wc -l); "
                             f"echo switch=$(cat /run/user/{uid}/rouge-gtk-style 2>/dev/null || echo none); "
                             f"for n in 3 4; do f={styles}/gtk-$n.0/gtk.css; "
                             "echo css$n=$(sed -n '\\|^/[*] rouge: begin|,\\|^/[*] rouge: end|p' $f 2>/dev/null | "
                             "grep -c -e '^/[*] rouge: begin' -e 'window, popover, tooltip { font-size: 13pt; }' -e '^/[*] rouge: end'); "
                             f"echo own$n=$(cat $f 2>/dev/null | grep -c -x -F '{own}'),"
                             f"$(sed -n '\\|^/[*] rouge: end|,$p' $f 2>/dev/null | grep -c -x -F '{own}'); "
                             "echo file$n=$([ -e $f ] && echo yes || echo no); done")
                return dict(re.findall(r"^(\w+)=(.*?) *$", o, re.M))
            program = "/usr/libexec/rouge-portal/rouge-gtk-style"
            none = {"own3": "0,0", "own4": "0,0"}
            run = {"state": "inactive dead success", "procs": "0"}
            on = {**run, "does": f"{program} on", "switch": "gtk-3.0 gtk-4.0", "css3": "3", "css4": "3",
                  "file3": "yes", "file4": "yes", **none}
            off = {**run, "does": f"{program} off", "switch": "none", "css3": "0", "css4": "0",
                   "file3": "no", "file4": "no", **none}
            kept = {"own3": "1,1", "own4": "1,1"}
            on_own = {**on, **kept}
            off_own = {**off, "own3": "1,0", "own4": "1,0", "file3": "yes", "file4": "yes"}
            drop = f"/run/systemd/user/{gtk}.d"
            again = f"{mgr} systemctl --user daemon-reload && {mgr} systemctl --user restart {gtk}"

            def turned(is_on):
                v.run((f"rm -rf {drop}; " if is_on else
                       f"mkdir -p {drop} && printf '[Service]\\nExecStart=\\nExecStart={program} off\\n' > {drop}/90-g3.conf && ")
                      + again, timeout=60)
                return gtk_style()
            read = [gtk_style(), turned(False), turned(True)]
            v.run(f"for n in 3 4; do echo '{own}' >> {styles}/gtk-$n.0/gtk.css; done")
            read += [turned(True), turned(False), turned(True)]
            # The account as it was: the next checks find no line of the test's.
            v.run(f"sed -i '/^label {{ color: red; }}$/d' {styles}/gtk-3.0/gtk.css {styles}/gtk-4.0/gtk.css")
            checks["the larger text of GTK apps is on as shipped: the switch names both versions, and each style file holds our part"] = read[0] == on
            checks["off, nothing of it is left; on again, it is all back"] = read[1:3] == [off, on]
            checks["a line of the person's own after our part is there, once, after an on and after an off"] = (
                read[3:] == [on_own, off_own, on_own])
            ev.append(f"--- the larger text of GTK apps: as shipped, off, on; then with the person's line: on, off, on: {json.dumps(read)}")

            # Our colors in the apps built on libadwaita (T482): the .path unit
            # has the file written again at each change of the person's own.
            lines = f"$(grep -c '@define-color window_bg_color' {styles}/gtk-4.0/gtk.css)"

            def lines_once(more, awaited):
                v.run(f"{U} sh -c 'printf \"{{\\\"colorScheme\\\":\\\"dark\\\"{more}}}\" > ~/config/desktop/.new && "
                      "mv ~/config/desktop/.new ~/config/desktop/appearance.json'")
                _, o = v.run(f"for n in $(seq 50); do c={lines}; [ \"$c\" = {awaited} ] && break; sleep 0.2; done; echo $c", timeout=60)
                return o.strip()
            # One line for light and one for dark. Then all is as it was.
            told = [v.run(f"echo {lines}")[1].strip(), lines_once(',\\"isColoringOtherApps\\":true', 2), lines_once("", 0)]
            checks["our colors are in GTK 4's style file soon after the person asks for them, and gone soon after they do not"] = told == ["0", "2", "0"]
            ev.append(f"--- our colors for libadwaita, lines in gtk-4.0/gtk.css: before, asked for, taken back: {told}")

        # G4: what else the session has, recorded for spec 34's list.
        _, have = v.run(
            f"{mgr} systemctl --user list-units --all --no-legend --plain 'dbus*' 'pipewire*' 'wireplumber*' "
            f"'xdg-desktop-portal*' 'xdg-document-portal*' 'graphical-session*' 2>&1 | cut -c1-160; echo '-- unit files'; "
            f"{mgr} systemctl --user list-unit-files --no-legend 2>&1 | grep -E 'dbus|pipewire|wireplumber|portal|pulse' | cut -c1-120; "
            f"echo '-- programs'; for p in dbus-broker dbus-daemon pipewire wireplumber pipewire-pulse Xwayland "
            f"/usr/libexec/xdg-desktop-portal /usr/libexec/xdg-document-portal /usr/libexec/xdg-desktop-portal-gtk "
            f"/usr/libexec/xdg-desktop-portal-gnome rtkit-daemon gnome-keyring-daemon; do "
            f"command -v $p >/dev/null 2>&1 && echo \"has $p\" || echo \"lacks $p\"; done; "
            f"echo '-- portal backends'; ls /usr/share/xdg-desktop-portal/portals/ 2>&1; "
            f"ls /usr/share/xdg-desktop-portal/*.conf 2>&1; echo '-- runtime folder'; ls /run/user/{uid}", timeout=60)
        record("G4", "What else a user's graphical session has today (bus, PipeWire, portals)",
               "Recorded, not judged: the list of what spec 34 says the image still lacks", "recorded", have)

        # G31: game mode (T1955); its last check is made across G5's kill.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "game-mode-guest.py"),
                  "/run/g3/game-mode-guest.py")
        game_mode_step(v, "check", user, checks31, ev31)

        # A name that a program of the image owns here is no app's to own by
        # having it for its id (os/docs/flatpak-ceiling.md; T527).
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "bus-names-guest.py"), "/run/g3/bus-names-guest.py")
        rc, said = v.run(f"chmod 644 /run/g3/bus-names-guest.py; {U} python3 -I /run/g3/bus-names-guest.py", timeout=120)
        try:
            bus = json.loads(said.strip().splitlines()[-1])
        except (ValueError, IndexError):
            bus = {}
        checks["no app can have a name that a program of the image owns on the bus"] = (
            rc == 0 and bus.get("free") == [] and bus.get("control") is True and "org.freedesktop.systemd1" in bus.get("owned", {}))
        ev.append(f"--- names on the bus that an app would own by its id (add each to 0003's ceiling_reserved_names): "
                  f"{bus.get('free', said[-1500:])}\nowned: {json.dumps(bus.get('owned'))}")

        # G5 (a, b): the compositor killed is restarted by its unit in the same
        # logind session (a new one), graphical-session.target
        # goes down and up with it and a unit PartOf= it is restarted.
        v.run("mkdir -p /run/systemd/user/graphical-session.target.wants && printf '[Unit]\\nPartOf=graphical-session.target\\n"
              "After=graphical-session.target\\n[Service]\\nExecStart=/bin/sleep infinity\\n[Install]\\n"
              "WantedBy=graphical-session.target\\n' > /run/systemd/user/g3-helper.service && "
              "ln -sf ../g3-helper.service /run/systemd/user/graphical-session.target.wants/g3-helper.service")
        v.run(f"{mgr} systemctl --user daemon-reload; {mgr} systemctl --user start g3-helper.service; "
              f"{mgr} systemd-run --user --quiet --unit=g5-canary sleep infinity")
        game_mode_step(v, "arm", user, checks31, ev31)
        # A client connected at the kill, meant to run for 60 s (g).
        v.run(f"( {U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['restarted']} "
              f"--size {size[0]}x{size[1]} --seconds 60 > /run/g3/held.log 2>&1 & )")
        end = time.time() + 30
        while time.time() < end and v.run("grep -q ' fps ' /run/g3/held.log")[0] != 0:
            time.sleep(1)
        r1 = snap()
        # The compositor's and the target's states sampled in the VM across
        # the kill (T237: the target was active again 2 ms after the death,
        # 1.4 s before a compositor was ready). Between the death and the
        # unit's ExecStopPost (tens of ms, the unit "deactivating") the
        # target is still up; from then until ready it must be down. The
        # target is read before and after the compositor and counts as
        # active only if both reads say so: the two units change state
        # within a few ms of each other at both ends, between two reads.
        v.run(f"( end=$((SECONDS+8)); while [ $SECONDS -lt $end ]; do "
              f"t1=$({mgr} systemctl --user show -P ActiveState graphical-session.target); "
              f"c=$({comp_show(mgr, user, '-P ActiveState -P SubState')} | tr '\\n' ' '); "
              f"t2=$({mgr} systemctl --user show -P ActiveState graphical-session.target); "
              f"[ $t1 = active ] && [ $t2 = active ] && t=active || t=$t1/$t2; "
              f"echo \"$(date +%T.%3N) comp=[$c] target=$t\"; done > /run/g3/samples 2>&1 & ) ; sleep 0.5")
        if r1.get("comp_pid"):  # never `kill 0`: that is the console's own process group
            v.run(f"kill -KILL {r1['comp_pid']}; date +%s > /run/g3/kill1")
        killed = time.time()
        r2 = r1
        end = time.time() + 60
        while time.time() < end:
            time.sleep(2)
            r2 = snap()
            # `unit` is the same unit's state, read a moment before in the same
            # look: with it "activating" the look is taken once more.
            if (r2.get("comp_pid") not in ("", r1.get("comp_pid")) and r2.get("compositor") == "active running"
                    and r2.get("target") == "active" and r2.get("helper") == "active" and r2.get("unit") == "active"):
                break
        # The menu bar (T257 stage 4) dies with ours (its unit's cgroup) and
        # the new compositor starts it again: one process, a new one, the new
        # compositor's child.
        end = time.time() + 45
        while time.time() < end and not (r2.get("bar") == "1" and r2.get("bar_parents", "").split() == [r2.get("comp_pid")]):
            time.sleep(2)
            r2 = snap()
        rchecks["(h) the menu bar: one, started again by the new compositor"] = (
            r1.get("bar") == "1" and r1.get("bar_parents", "").split() == [r1.get("comp_pid")]
            and r2.get("bar") == "1" and r2.get("bar_pids") != r1.get("bar_pids")
            and r2.get("bar_parents", "").split() == [r2.get("comp_pid")])
        ev5.append(f"--- the menu bar across the kill: before {r1.get('bar')} {r1.get('bar_pids')} (parents "
                   f"{r1.get('bar_parents')}, ours {r1.get('comp_pid')}); after {r2.get('bar')} {r2.get('bar_pids')} "
                   f"(parents {r2.get('bar_parents')}, ours {r2.get('comp_pid')})")
        game_mode_step(v, "after", user, checks31, ev31)
        _, tj = v.run("journalctl -b USER_UNIT=graphical-session.target -o short-monotonic --no-pager | cut -c1-160 | tail -6; "
                      "journalctl -b USER_UNIT=g3-helper.service -o short-monotonic --no-pager | cut -c1-160 | tail -6",
                      timeout=60)
        rchecks["(a) a new session, restarted, seat taken again"] = (
            bool(r1.get("sid")) and r2.get("sid") not in ("", r1.get("sid")) and r2.get("Active") == "yes"
            and r2.get("comp_pid") not in ("", r1.get("comp_pid")) and r2.get("comp_session") == r2.get("sid")
            and r2.get("manager_session") == r2.get("sid")
            and int(r2.get("comp_drm") or 0) >= 1 and int(r2.get("comp_input") or 0) >= 1
            and r2.get("leader") == r2.get("comp_pid") and r2.get("unit") == "active"
            and r2.get("compositor") == "active running" and r2.get("restarts") == "1"
            and r1.get("canary") not in ("", "0") and r2.get("canary") == r1.get("canary")
            and r2.get("front_runs") == r1.get("front_runs"))
        rchecks["(j) the permission read by the first start alone, and gone"] = (
            r1.get("comp_permit") == "g5" and r2.get("comp_permit") == "none" and r1.get("permit_file") == "no")
        rchecks["(b) target down and up, PartOf unit restarted"] = (
            r1.get("helper") == "active" and r2.get("helper") == "active" and r2.get("target") == "active"
            and r2.get("helper_pid") not in ("", "0", r1.get("helper_pid")) and "Stopped" in tj)
        time.sleep(max(0.0, killed + 9 - time.time()))  # the sampler (8 s) has ended
        _, samples = v.run("cat /run/g3/samples", timeout=60)
        rows = re.findall(r"^(\S+) comp=\[(.*?) ?\] target=(\S*)$", samples, re.M)
        early = [r for r in rows if r[2] == "active" and not (
            r[1] in ("active running", "activating start-post") or r[1].startswith("deactivating"))]
        down = [r for r in rows if r[1].startswith("activating") and r[2] != "active"]
        rchecks["(d) target down from the compositor's stop until it is ready again"] = (
            len(rows) >= 20 and not early and bool(down))
        changes = [r for i, r in enumerate(rows) if i == 0 or r[1:] != rows[i - 1][1:]]
        ev5.append(f"--- {len(rows)} samples across the kill; the target active while the compositor was not ready: "
                   f"{len(early)}; changes:\n" + "\n".join(" ".join(r) for r in changes))
        # Point 3 after a kill: the dead socket is removed by the unit's
        # ExecStopPost, the restarted compositor's live one is in place.
        # Ours also has its control socket there (wayland-N.control), not
        # a Wayland socket.
        socks = r2.get("sockets", "").split()
        live = [x for x in socks if re.fullmatch(r"wayland-\d+", x)]
        rchecks["(e) one live socket after the restart, named in the manager"] = (
            bool(r2.get("manager_wayland")) and live == [r2.get("manager_wayland")]
            and f"{r2.get('manager_wayland')}.lock" in socks)
        _, held = v.run("cut -c1-200 /run/g3/held.log | grep -v ' fps ' | tail -4; grep -c ' fps ' /run/g3/held.log")
        rchecks["(g) a client of the killed compositor exits"] = (
            r1.get("clients") == "1" and r2.get("clients") == "0" and time.time() - killed < 50)
        ev5.append(f"--- the client connected at the kill (clients before {r1.get('clients')}, after "
                   f"{r2.get('clients')})\n{held}")
        ev5.append(f"--- before the kill\n{r1}\n--- after\n{r2}\n--- the target's and the helper's journal\n{tj}")
        draw("restarted", f"{U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['restarted']} "
                          f"--size {size[0]}x{size[1]} --seconds 8", rchecks, ev5)

        # G5 (i): a restart that takes long (here: a stop command of 13 s)
        # leaves the person with no login session for longer than logind's
        # default 10 s; the person's manager stays.
        slow = "/run/systemd/system/rouge-session@.service.d"
        v.run(f"mkdir -p {slow} && printf '[Service]\\nTimeoutStopSec=30\\nExecStopPost=+/usr/bin/sleep 13\\n' "
              f"> {slow}/90-g5-slow.conf && systemctl daemon-reload", check=True)
        before = snap()
        if before.get("comp_pid"):
            v.run(f"kill -KILL {before['comp_pid']}")
        after, end = before, time.time() + 60
        while time.time() < end:
            time.sleep(2)
            after = snap()
            if after.get("comp_pid") not in ("", before.get("comp_pid")) and after.get("compositor") == "active running":
                break
        rchecks["(i) a restart with a 13 s gap keeps the person's manager"] = (
            after.get("compositor") == "active running" and after.get("comp_pid") != before.get("comp_pid")
            and before.get("manager_pid") not in ("", "0") and after.get("manager_pid") == before.get("manager_pid")
            and after.get("canary") == before.get("canary"))
        ev5.append(f"--- a restart with a gap of 13 s\n{before}\n{after}")
        v.run(f"rm -r {slow} && systemctl daemon-reload", check=True)

        # T352: the display scale read and switched at run time through the
        # session tool (a development aid of the TEST image, over our
        # compositor's control socket, as the user): 1.5, the shrink way,
        # the exact way, each answered as it is set; a scale that is not a
        # number is refused before anything is sent, and --help is read as a
        # request for the usage, never as a user's name.
        sc = [rcrun(f"rouge-session scale {user} {a}", timeout=60, lines=4) for a in ("1.5", "shrink", "exact", "1.5x")]
        sc.append(rcrun("rouge-session scale --help", timeout=60, lines=2))
        checks["the display scale and its way switched at run time (rouge-session scale)"] = (
            sc[0][0] == 0 and "scale 1.5, drawn the exact way" in sc[0][1]
            and sc[1][0] == 0 and "scale 1.5, drawn the shrink way" in sc[1][1]
            and sc[2][0] == 0 and "scale 1.5, drawn the exact way" in sc[2][1]
            and sc[3][0] == 2
            and sc[4][0] == 2 and "ROUGE_SESSION_ENV" in sc[4][1] and "no user" not in sc[4][1])
        ev.append("--- rouge-session scale 1.5, shrink, exact, 1.5x; rouge-session scale --help\n" + "\n".join(f"(rc {rc}) {out}" for rc, out in sc))

        # T2292: os/tests/helper-last-guest.sh, with the Flatpak app installed above.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "helper-last-guest.sh"), "/run/g3/helper-last-guest.sh")
        rc, out = rcrun(f"{mgr} timeout 90 bash /run/g3/helper-last-guest.sh org.rouge.Test.Wayland", timeout=120, lines=16)
        f = dict(re.findall(r"^(\w+)=(.*)$", out, re.M))
        checks["a Flatpak app's bus answers while it ends at the stop of its scope (T2292)"] = (
            f.get("stop_start") == "answered" and "xdg-dbus-proxy" in f.get("stop_programs", "").split() and f.get("stop_end") == "answered")
        checks["that scope is then empty, within 4 s"] = f.get("stop_left") == "0" and int(f.get("stop_ms") or 9999) < 4000
        checks["the app's proxy goes too when the app is killed"] = (
            "xdg-dbus-proxy" in f.get("kill_programs", "").split() and f.get("kill_left") == "0")
        ev.append(f"--- the end of a Flatpak app and its proxy (rc {rc})\n{out}")

        # T2231: an app that runs as a service, and one that moved to a scope
        # of its own as Flatpak's do, are asked to end while they have a
        # display. One that loses it instead ends with an error and without a
        # stop of its unit.
        client = (f"/usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colours['restarted']} "
                  f"--size {size[0]}x{size[1]} --seconds 600")
        apps = ("app-org.example.Ends@1.service", "app-flatpak-org.example.Ends-2.scope")
        v.run(f"{mgr} systemd-run --user --quiet --slice=app.slice --unit={apps[0]} {client}; "
              f"{mgr} systemd-run --user --quiet --unit=ends-2.service /usr/bin/systemd-run --user --scope --quiet "
              f"--slice=app.slice --unit={apps[1]} {client}; sleep 4")
        _, up = v.run(f"{mgr} systemctl --user is-active {' '.join(apps)}")

        rc, out = rcrun(f"rouge-session stop {user}", timeout=60)
        time.sleep(1)
        _, ends = v.run("journalctl --sync; " + "; ".join(
            f"echo {n}: $(journalctl -b USER_UNIT={n} -o cat --no-pager | grep -c '^Stopping ') "
            f"$({mgr} systemctl --user is-failed {n})" for n in apps))
        checks["apps are asked to end while the desktop is there (T2231)"] = (
            up.split() == ["active", "active"] and [l.split()[1:] for l in ends.splitlines() if l.startswith("app-")] == [["1", "inactive"]] * 2)
        ev.append(f"--- two apps at the session's end: before {up.split()}; stops of their units, and whether they failed:\n{ends}")
        rc2, out2, g = facts(
            f"for i in $(seq 20); do [ -z \"$(loginctl show-user {uid} -p Display --value 2>/dev/null)\" ] && "
            f"[ $(cat /sys/class/tty/tty0/active) = tty1 ] && break; sleep 0.5; done; echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo session_state=$(loginctl show-session '{sid}' -p State --value 2>&1 | head -1); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); echo comp=$(pgrep -f '^{ours}' | wc -l); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment 2>/dev/null | grep -c WAYLAND_DISPLAY); "
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState -P Result')} 2>&1 | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo runtime=$([ -d /run/user/{uid} ] && echo yes); "
            f"echo sockets=$(ls /run/user/{uid} 2>/dev/null | grep -c '^wayland-'); "
            f"echo bar=$(pgrep -u {uid} -f '{bar_cmd}' | wc -l); "
            f"echo cg_procs=$(cat /sys/fs/cgroup/user.slice/user-{uid}.slice/session-*.scope/cgroup.procs 2>/dev/null | wc -l)")
        checks["stop ends the session"] = (rc == 0 and g.get("display") == "" and g.get("unit") != "active"
                                          and g.get("comp") == "0" and g.get("vt") == "tty1"
                                          and g.get("manager_wayland") == "0")
        # T237: a stop is a success (the compositor exits 0 on SIGTERM), and
        # leaves no socket behind (the manager still runs, so the folder is
        # there to be looked at).
        checks["stop leaves the compositor inactive (success) and no socket"] = (
            g.get("compositor") == "inactive success" and g.get("runtime") == "yes" and g.get("sockets") == "0")
        checks["stop leaves no menu bar and nothing in the compositor's cgroup"] = (
            g.get("bar") == "0" and g.get("cg_procs") == "0")
        ev.append(f"--- rouge-session stop (rc {rc})\n{out}\n{out2}")
        rc, out = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rc3, _ = v.run(f"mountpoint -q /home/{user}")
        checks["sign-out after stop"] = rc == 0 and rc3 != 0
        ev.append(f"--- sign-out after the session ended\n{out}")

        # G5 (c): deaths within the start limit end the session cleanly.
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=3)
        ev5.append(f"--- session for the start limit (rc {rc})\n{out}")
        deaths, t0, last = 0, time.time(), snap()
        rchecks["(j) a start with no file, the permission none"] = rc == 0 and last.get("comp_permit") == "none"
        while deaths < 5 and last.get("unit") == "active" and last.get("compositor") == "active running":
            prev = last.get("comp_pid")
            if not prev:
                break
            v.run(f"kill -KILL {prev}")
            deaths += 1
            end = time.time() + 40
            while time.time() < end:
                time.sleep(2)
                last = snap()
                if last.get("compositor", "").startswith(("failed", "inactive")) or (
                        last.get("comp_pid") not in ("", prev) and last.get("compositor") == "active running" and last.get("unit") == "active"):
                    break
        took = round(time.time() - t0)
        time.sleep(3)  # the front unit and the scope's end
        last = snap()
        _, lj = v.run(f"journalctl -b -u rouge-session@{user}.service -o cat --no-pager | tail -4 | cut -c1-200")
        rc, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rc3, _ = v.run(f"mountpoint -q /home/{user}")
        rchecks["(c) three deaths in a minute end the session"] = (
            deaths == 3 and took < 60 and last.get("compositor") == "failed failed"
            and last.get("unit") in ("inactive", "failed") and last.get("sid") == "" and last.get("vt") == "tty1"
            and last.get("sockets", "x") == "" and last.get("bar") == "0" and last.get("cg_procs") == "0"
            and rc == 0 and rc3 != 0)
        ev5.append(f"--- start limit: {deaths} deaths in {took} s; last state {last}\n{lj}\n--- sign-out (rc {rc})\n{so}")

        # G5 (f): a compositor that fails before it is ready on its first
        # start ends the session once; the unit is not left restarting in a
        # logind session that no longer exists (T237). Ours, given a DRM device that does not exist (a script
        # bound over its path, test only).
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        v.run(f"cp {ours} /run/g3/rouge-compositor && printf '%s\\n' '#!/bin/sh' "
              f"'echo \"g3: ours with a DRM device that does not exist\"' "
              f"'exec /run/g3/rouge-compositor --drm-device /dev/dri/card-g3-none \"$@\"' > /run/g3/fail && "
              f"chmod 755 /run/g3/fail /run/g3/rouge-compositor && mount --bind /run/g3/fail {ours}", check=True)
        v.run(f"(umask 077; echo g5 > /run/rouge-session/{user}.permit)", check=True)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=6)
        time.sleep(5)  # RestartSec=1: a fourth start would have run by now
        _, out2, a = facts(
            f"echo compositor=$({comp_show(mgr, user, '-P ActiveState -P SubState -P NRestarts')} 2>&1 | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo runs=$(journalctl -b _UID={uid} -o cat --no-pager | grep -c 'g3: ours with a DRM device'); "
            f"echo permit_file=$([ -e /run/rouge-session/{user}.permit ] && echo yes || echo no); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
            f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo vt=$(cat /sys/class/tty/tty0/active); "
            f"journalctl -b -u rouge-session@{user}.service -o cat --no-pager | tail -3 | cut -c1-200")
        v.run(f"umount {ours}")
        rc2, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rchecks["(f) a failure before ready ends the session after three starts"] = (
            rc != 0 and a.get("compositor", "").startswith("failed failed") and a.get("runs") == "3"
            and a.get("unit") != "active" and a.get("display") == "" and a.get("permit_file") == "no"
            and a.get("vt") == "tty1" and rc2 == 0)
        ev5.append(f"--- first start fails before ready (rouge-session start rc {rc})\n{out}\n{out2}\n"
                   f"--- sign-out (rc {rc2})\n{so}")

        # G5 (k): starts that hang, each with a slow end (a stop command of
        # 8 s on top), still reach the start limit and end on terminal 1.
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        v.run("printf '%s\\n' '#!/bin/sh' 'echo \"g5: a start that hangs\"' 'exec sleep infinity' > /run/g3/fail && "
              f"chmod 755 /run/g3/fail && mount --bind /run/g3/fail {ours}", check=True)
        v.run(f"mkdir -p {slow} && printf '[Service]\\nExecStopPost=+/usr/bin/sleep 8\\n' "
              f"> {slow}/90-g5-slow.conf && systemctl daemon-reload", check=True)
        _, out2, a = facts(
            f"systemctl reset-failed rouge-session@{user}.service 2>/dev/null; t=$SECONDS; "
            f"systemctl start --no-block rouge-session@{user}.service; "
            f"while [ $((SECONDS-t)) -lt 130 ]; do sleep 2; "
            f"[ $(systemctl show -P ActiveState rouge-session@{user}.service) = failed ] && break; done; "
            f"echo took=$((SECONDS-t)); sleep 3; "
            f"echo compositor=$(systemctl show -P ActiveState -P Result rouge-session@{user}.service | tr '\\n' ' '); "
            f"echo runs=$(journalctl -b _UID={uid} -o cat --no-pager | grep -c '^g5: a start that hangs'); "
            f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo vt=$(cat /sys/class/tty/tty0/active)", timeout=180)
        v.run(f"systemctl stop rouge-session@{user}.service; umount {ours}; rm -r {slow} && systemctl daemon-reload")
        rc2, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        rchecks["(k) three hanging starts with a slow end reach the limit"] = (
            a.get("compositor", "").startswith("failed") and a.get("runs") == "3" and a.get("display") == ""
            and a.get("vt") == "tty1" and rc2 == 0)
        ev5.append(f"--- starts that hang\n{out2}\n--- sign-out (rc {rc2})\n{so}")
        # Without that option ours starts locked (T1360): the same session
        # with the option taken off its command line, by a script bound over
        # its path (test only).
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        v.run(f"printf '%s\\n' '#!/bin/bash' 'a=(); while [ $# != 0 ]; do [ \"$1\" = --start ] && shift 2 && continue; "
              f"a+=(\"$1\"); shift; done' 'exec /run/g3/rouge-compositor \"${{a[@]}}\"' > /run/g3/fail && "
              f"mount --bind /run/g3/fail {ours}", check=True)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=6)
        _, stage = v.run(f"{lock_stage} /run/user/{uid}", timeout=60)
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "lock-group-guest.py"), "/run/g3/lock-group.py")
        _, o = v.run(f"python3 -I /run/g3/lock-group.py {user}", timeout=120)
        ev.append(f"--- the session's group\n{o}")
        rcrun(f"rouge-session stop {user}", timeout=120, lines=3)
        v.run(f"umount {ours}")
        rc2, so = rcrun(f"rouge-accounts signout {user}", timeout=120, lines=3)
        checks["without the option it starts locked"] = rc == 0 and stage.split()[:1] == ["locked"] and rc2 == 0
        ev.append(f"--- without --start open (start rc {rc}, sign-out rc {rc2}): {stage}\n{out}\n{so}")

        # Sign-out alone ends a running session.
        # Both timed to what the screen shows (T1136).
        _, (rc, out) = sign_in_to_desktop(v, qsock, user, pw, "/run/g3")
        ev.append(f"--- second session (rc {rc})\n{out}")
        so = person_times.until_screen_changes(v, qsock, f"rouge-accounts signout {user} > /run/g3/so 2>&1",
                                               person_times.SIGNOUT)
        rc2, out2 = v.run(f"echo rc={so}; tail -3 /run/g3/so; sleep 1; "
                          f"mountpoint -q /home/{user}; echo mounted=$?; echo procs=$(pgrep -u {uid} | wc -l); "
                          f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
                          f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
                          f"echo vt=$(cat /sys/class/tty/tty0/active)", timeout=120)
        h = vmtest.Facts(out2)
        checks["sign-out ends a running session"] = (rc == 0 and h.get("rc") == "0" and h.get("mounted") != "0"
                                                    and h.get("procs") == "0" and h.get("display") == ""
                                                    and h.get("unit") != "active")
        ev.append(f"--- sign-out with the session running\n{out2}")
        # And with a compositor that does not answer: the unit is stopped
        # before the first program is ended, so it is not started again.
        v.run(f"PASSWORD='{pw}' rouge-accounts signin {user}", timeout=300)
        rc, out = rcrun(f"rouge-session start {user}", timeout=150, lines=3)
        rc2, out2, h = facts(
            f"kill -STOP $(pgrep -u {uid} -f '^{ours}' | head -1); echo stopped=$?; t=$(date +%s%N); "
            f"rouge-accounts signout {user} > /run/g3/so 2>&1; echo rc=$?; echo ms=$(( ($(date +%s%N)-t)/1000000 )); "
            f"tail -c 600 /run/g3/so; echo; sleep 3; mountpoint -q /home/{user}; echo mounted=$?; "
            f"echo procs=$(pgrep -u {uid} | wc -l); echo restarts=$(systemctl show -P NRestarts rouge-session@{user}.service); "
            f"echo unit=$(systemctl is-active rouge-session@{user}.service); "
            f"echo display=$(loginctl show-user {uid} -p Display --value 2>/dev/null)", timeout=120)
        checks["sign-out with a stopped compositor leaves nothing"] = (
            rc == 0 and h.get("stopped") == "0" and h.get("rc") == "0" and int(h.get("ms") or 99999) < 15000
            and h.get("mounted") != "0" and h.get("procs") == "0" and h.get("display") == ""
            and h.get("restarts") == "0" and h.get("unit") != "active")
        ev.append(f"--- sign-out with the compositor stopped (start rc {rc})\n{out2}")
        _, j = v.run(f"journalctl -b -u 'rouge-session@*' --no-pager -o short-monotonic | cut -c1-220 | tail -30", timeout=60)
        ev.append(f"--- the session units' journal\n{j}")
        v.poweroff()
    except vmtest.NotRead as e:
        lost = True
        ev.append(str(e))
        ev5.append(str(e))
        ev31.append(str(e))
        with contextlib.suppress(Exception):
            v.stop()
    except Exception:  # noqa: BLE001
        ev.append(traceback.format_exc())
        checks["harness"] = False
        with contextlib.suppress(Exception):
            v.stop()
    ok = verdict(checks, lost)
    record("G3", title, crit, ok, f"checks: {checks}\n" + "\n".join(ev))
    ok5 = verdict(rchecks, lost and len(rchecks) < 13) if lost else all(rchecks.values()) and len(rchecks) == 13
    record("G5", title5, crit5, ok5, f"checks: {rchecks}\n" + "\n".join(ev5))
    ok32 = verdict(checks32, lost and len(checks32) < 9) if lost else all(checks32.values()) and len(checks32) == 9
    record("G32", title32, crit32, ok32, f"checks: {checks32}\n" + "\n".join(ev32))
    ok36 = verdict(checks36, lost and len(checks36) < 11) if lost else all(checks36.values()) and len(checks36) == 11
    record("G36", title36, crit36, ok36, f"checks: {checks36}\n" + "\n".join(ev36))
    ok39 = verdict(checks39, lost and len(checks39) < 36) if lost else all(checks39.values()) and len(checks39) == 36
    record("G39", title39, crit39, ok39, f"checks: {checks39}\n" + "\n".join(ev39))
    ok47 = verdict(checks47, lost and len(checks47) < 15) if lost else all(checks47.values()) and len(checks47) == 15
    record("G47", title47, crit47, ok47, f"checks: {checks47}\n" + "\n".join(ev47))
    ok48 = verdict(checks48, lost and len(checks48) < 15) if lost else all(checks48.values()) and len(checks48) == 15
    record("G48", title48, crit48, ok48, f"checks: {checks48}\n" + "\n".join(ev48))
    ok24 = verdict(checks24, lost and len(checks24) < 21) if lost else all(checks24.values()) and len(checks24) == 21
    record("G24", title24, crit24, ok24, f"checks: {checks24}\n" + "\n".join(ev24))
    ok31 = verdict(checks31, lost and len(checks31) < 13) if lost else all(checks31.values()) and len(checks31) == 13
    record("G31", title31, crit31, ok31, f"checks: {checks31}\n" + "\n".join(ev31))


def t_screen_voice():
    """G50 (task T2650): sound and voice at first setup and at the sign-in screen,
    only while asked (os/tests/screen-voice-guest.py)."""
    title = "Before sign-in there is sound and a voice only while the compositor asks"
    crit = ("A new computer starts into its setup; then, with an account made, the sign-in screen. At each, as its user: "
            "no program of sound runs and no socket of it listens, also after a start of any part by hand; "
            "rouge-voice.target brings the sockets and the session manager; a sentence said through the voice is in the "
            "recording of the default output's monitor; no source is listed but monitors, no camera or Bluetooth library "
            "is loaded; every output starts at 60 % and not muted, and wpctl sets and mutes it; a stop in the middle of a "
            "sentence is over within 2 s and leaves nothing; asked for "
            "and spoken to as the compositor does it, the first sentence is taken within 1 s, also with cold caches, and "
            "the voice says when each line is over; a start right after a stop wins, and speaks; the compositor "
            "killed while the voice speaks, nothing of sound stays; with the user's manager stopped, the screen killed is started again within 4 s, the sign-in screen is ready within 5 s, and the voice is ended once the manager answers again. Then a person signs in on the same machine: their sound starts by itself as "
            "before, with a source to record from and the camera's library loaded")
    here = os.path.dirname(os.path.abspath(__file__))
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", *smbios_cred("rouge.test.greeter", "1"),
            "-audiodev", "none,id=g50", "-device", "intel-hda,id=g50", "-device", "hda-duplex,bus=g50.0,audiodev=g50"]
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G50"), "G50", extra_args=args)

    def guest(label, *words):
        _, o = v.run(f"python3 -I /run/g50/screen-voice-guest.py {' '.join(words)} 2>&1 | tail -1", timeout=400)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks.update({f"{label}: {k}": x is True for k, x in r["checks"].items()})
            ev.append(f"--- {label}  [{time.time() - t0:.0f} s]\n" + json.dumps(r["seen"])[:8000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            checks[f"{label}: the guest ran to its end"] = False
            ev.append(f"--- {label}: no result from the guest:\n{o[-3000:]}")

    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/user/rouge-voice.target")[0] != 0:
            v.poweroff()
            record("G50", title, crit, "recorded", "this image has no sound before sign-in")
            return
        v.run("mkdir -p /run/g50 && chmod 755 /run/g50", check=True)
        push_file(v, os.path.join(here, "screen-voice-guest.py"), "/run/g50/screen-voice-guest.py")
        guest("first setup", "screen", "rouge-setup", "rouge-setup-first.service")
        v.run("NEWPASSWORD='g50-trial-12345' rouge-accounts create g50 --size 1G", check=True, timeout=300)
        v.run("systemctl stop rouge-setup-first.service && systemctl start rouge-greeter.service", check=True, timeout=120)
        guest("sign-in screen", "screen", "rouge-greeter", "rouge-greeter.service")
        v.run("PASSWORD='g50-trial-12345' rouge-accounts signin g50 && rouge-session start g50", check=True, timeout=300)
        guest("a person", "person", "g50")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ok = len(checks) >= 43 and all(checks.values())
    record("G50", title, crit, ok, f"took {time.time() - t0:.0f} s\nchecks: {checks}\n" + "\n".join(ev))


def t_desktop_watch():
    """G42 (tasks T2442, T2425; spec 34): a desktop that hangs in front of a
    person, stood in for by SIGSTOP to its compositor, in a VM with the sign-in
    screen (os/tests/desktop-watch-guest.py). The password is typed on the
    machine's keyboard. After a hang that nothing ends, the test ends too."""
    title = "A desktop that hangs is ended by its unit's watch and starts again locked; three in a row end at the sign-in screen"
    crit = ("The session runs the product's own command line with the control socket added, so it starts locked. Unlocked, its "
            "compositor is stopped by SIGSTOP and nothing is pressed or moved: the process is gone 19.5 to 32 s later (30 s after its "
            "last sign of life, which may be 10 s old) and the unit's Result is `watchdog`; systemd says killed by ABRT, not dumped, "
            "and coredumpctl and /var/lib/systemd/coredump have nothing of it. The unit starts again (NRestarts one higher, a new "
            "process, a new login session), `lock_state` says locked, the account service says that it checks the password, and "
            "the password opens it. Two more, each stopped 10 s after its start, are ended the same way; the fourth start is "
            "refused (StartLimitBurst=3 within 180 s) and the sign-in screen is in front. Written down: the seconds from the "
            "stop to the end, to READY=1 and to the password's check, from the signal to the end of the process, the whole "
            "course, and each other picture on the screen meanwhile (G42-*.png)")
    here = os.path.dirname(os.path.abspath(__file__))
    folder = tempfile.mkdtemp(prefix="g42-")
    qsock = os.path.join(folder, "qmp.sock")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off",
            *smbios_cred("rouge.test.greeter", "1")]
    # No account and no developer's key: it would show the first start's setup.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service", "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g42", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G42"), "G42", extra_args=args)

    def look(name, over):
        """What a person sees meanwhile: the seconds at which the screen shows another picture, each kept."""
        begin, last = time.time(), None
        while not over.wait(0.5):
            now = person_times.screen(qsock, folder)
            if last is None or person_times.changed(last, now):
                ev.append(f"--- {name}: a new picture on the screen after {time.time() - begin:.1f} s")
                person_times.keep(now, A.out, f"G42-{name}")
            last = now

    def phase(name):
        """Whether all was well."""
        over = threading.Event()
        looks = threading.Thread(target=look, args=(name, over), daemon=True)
        looks.start()
        rc, out = v.run(f"python3 -I /run/g42/desktop-watch-guest.py {name} 2>&1", timeout=300)
        over.set()
        looks.join(30)
        out = out.replace("\r", "")
        got = {n: ok == "True" for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M)}
        checks.update(got)
        if rc != 0 or not got or not re.search(rf"^end {name}$", out, re.M):
            checks[f"the guest ran to its end: {name}"] = False
        ev.append(f"--- {name}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)
        return all(checks.values())

    def typed():
        for key in (*"g42trial12345", "ret"):
            press_key(qsock, key)
        return True

    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g42 && chmod 755 /run/g42", check=True)
        for name in ("desktop-watch-guest.py", "greeter-guest.py"):
            push_file(v, os.path.join(here, name), f"/run/g42/{name}")
        # Each only if all was well before it.
        _ = phase("setup") and typed() and phase("opened") and phase("first") and typed() and phase("again") and phase("row")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G42 took {time.time() - t0:.0f} s")
    record("G42", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_sign_in_look():
    """G44 (task T2398; spec 34 section 2.1): the look of the sign-in screen, drawn
    by a program over the compositor's plain cover, in a VM with a virtio display
    (os/tests/sign-in-look-guest.py), on the image's own units.
    Typed on the machine's keyboard. The plain cover alone is G20's."""
    title = "The sign-in screen has its look: over the plain cover, and without the program everything still works"
    crit = ("From the start of the machine the plain cover is on the screen first and the look after it. With one person and with "
            "two the program draws what it is told, and Right chooses the other. It is the only piece of the shell that runs, as "
            "the screen's user, with no capability and the unit's filter of system calls. The first half of a password typed on the "
            "cover, before a program that comes 12 s late, counts with the second half typed on the look. After a sign-in nothing "
            "of the screen runs or is kept. With the program killed, stopped by SIGSTOP, or ending at each start the plain cover "
            "is on the screen, and in the last two the password typed there signs in. Written down: the seconds to the "
            "cover, to the look and to READY=1, a sign-out's, memory and processor time. Pictures: G44-*.png")
    here = os.path.dirname(os.path.abspath(__file__))
    folder = tempfile.mkdtemp(prefix="g44-")
    qsock = os.path.join(folder, "qmp.sock")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off",
            *smbios_cred("rouge.test.greeter", "1")]
    # No account and no developer's key: it would show the first start's setup.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service", "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g44", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G44"), "G44", extra_args=args)

    def on_screen(picture):
        w, h, px = picture
        parts = cover_parts([(i % w, i // w) for i in range(w * h) if px[3 * i + 1] > 0x80], w, h)
        # The look has the time in large figures over the middle (kit/packages/lock-look/src/places.ts): strokes far wider
        # than those of a console's letters.
        wide = b"\1" * 10
        parts["time"] = sum(bytes(px[3 * i + 1] > 0x80 for i in range(y * w + w // 4, y * w + w * 3 // 4)).count(wide)
                            for y in range(h // 10, h // 4))
        return "cover" if parts["middle"] > 100 and not parts["rest"] else "look" if parts["time"] > 50 else "neither", parts

    def seen(name, what, limit=10):
        end = time.time() + limit
        while True:
            picture = person_times.screen(qsock, folder)
            now, parts = on_screen(picture)
            if now == what or time.time() > end:
                person_times.keep(picture, A.out, f"G44-{name}")
                checks[f"{name}: the screen shows the {what}"] = now == what
                ev.append(f"--- {name}: the {what} wanted, {now} seen, lit pixels {parts}")
                return picture
            time.sleep(0.3)

    def from_the_start(over):
        """What the screen shows from the machine's start until the look."""
        order = []
        while not over.wait(0.1) and "look" not in [what for _, what in order]:
            try:
                picture = person_times.screen(qsock, folder)
            except (OSError, RuntimeError, ValueError, AttributeError):
                continue
            what, _ = on_screen(picture)
            if what != "neither" and what not in [x for _, x in order]:
                order.append((round(time.time() - t0, 1), what))
                person_times.keep(picture, A.out, f"G44-start-{what}")
        ev.append(f"--- from the start of the machine, seconds and what came on the screen: {order}")
        checks["from the start: the plain cover first, then the look"] = [what for _, what in order] == ["cover", "look"]

    def phase(name, *more):
        _, out = v.run(f"python3 -I /run/g44/sign-in-look-guest.py {name} {' '.join(more)} 2>&1", timeout=300)
        out = out.replace("\r", "")
        got = {n: ok == "True" for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M)}
        checks.update({f"{name}: {n}": ok for n, ok in got.items()})
        checks[f"{name}: it ran to its end"] = bool(re.search(rf"^end {name}$", out, re.M))
        ev.append(f"--- {name}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)

    def typed(keys):
        for key in keys:
            press_key(qsock, key)

    password = [*"g44trial12345", "ret"]
    over = threading.Event()
    looks = threading.Thread(target=from_the_start, args=(over,), daemon=True)
    try:
        v.start()
        looks.start()
        v.login(300)
        looks.join(30)
        over.set()
        looks.join(30)
        v.run("mkdir -p /run/g44 && chmod 755 /run/g44", check=True)
        for name in ("sign-in-look-guest.py", "greeter-guest.py"):
            push_file(v, os.path.join(here, name), f"/run/g44/{name}")
        phase("boot")
        phase("setup")
        seen("one-person", "look")
        phase("alone")
        phase("two")
        first = seen("two-people", "look")
        press_key(qsock, "right")
        phase("drawn")
        time.sleep(1)
        other = seen("two-people-right", "look")
        w, h, _ = first
        checks["Right: another person is drawn"] = sum(
            a != b for a, b in zip(first[2][3 * w * (h // 2):], other[2][3 * w * (h // 2):])) > 1000
        # A password begun on the cover.
        phase("late")
        typed(password[:6])
        phase("begun")
        seen("begun-on-the-cover", "look")
        typed(password[6:])
        phase("came", "g44a")
        phase("back", "g44a")
        # A program that dies, one that hangs, and one that ends at each start.
        phase("looks")
        phase("killed")
        phase("stopped")
        typed(password[:1])
        phase("covered")
        seen("stopped", "cover")
        typed(password[1:])
        phase("came", "g44a")
        phase("back", "g44a")
        phase("dead")
        seen("dead", "cover")
        typed(password)
        phase("came", "g44a")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, OSError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        over.set()
        v.stop()
    ev.insert(0, f"--- G44 took {time.time() - t0:.0f} s")
    record("G44", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_two_desktops():
    """G45 (task T1940; D252; spec 26 section 18.4): two people, each with the
    image's own desktop, and the ways from one to the other by the sign-in
    screen (os/tests/two-desktops-guest.py). Only the hands are the test's."""
    title = "From one person to another and back by the sign-in screen, with two real desktops: only one's own password opens each, and nothing else is seen"
    crit = ("One person signs in at the sign-in screen with the machine's keyboard, though little memory is there and the second person is "
            "signed in with no desktop, who then signs out. The first locks, and presses the button for somebody else with the machine's "
            "pointer: the sign-in screen comes, started for this. With less memory than a second desktop needs the second person is "
            "refused and nothing of theirs is opened; with enough they sign in, and their desktop opens by the account service's word. "
            "Then twice a change between the two: button, sign-in screen, Return on the one who is signed in, with no password there and "
            "the last time with that little memory. Their own locked screen has its first picture within 4 s, drawn by its program, "
            "with the keyboard and the pointer; the other's password is refused there and their own opens it. After each change nothing of "
            "the sign-in screen runs. The machine's screen is read all the time: from a lock until the next right password neither window is "
            "on it, and after it that person's own alone. A picture that stands for less than the time between two readings can be missed; "
            "the longest such time is written down. Then the computer is put to sleep in the middle of a change: it is "
            "given up before the sleep, the sign-in screen is there after the wake, and the change is made by a new press. Last the other "
            "person is signed out right after being brought forward: the sign-in screen comes back and the one still signed in opens "
            "theirs. Written down too: the seconds from each press to the picture, the memory, and "
            "pictures (G45-*.png)")
    here = os.path.dirname(os.path.abspath(__file__))
    folder = tempfile.mkdtemp(prefix="g45-")
    qsock = os.path.join(folder, "qmp.sock")
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", "-qmp", f"unix:{qsock},server=on,wait=off",
            "-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet", *smbios_cred("rouge.test.greeter", "1")]
    # No account and no developer's key: it would show the first start's setup.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service", "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g45", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    a, b = "g27a", "g27b"
    password = {a: "g45first12345", b: "g45second6789"}
    color = {a: "12e84f", b: "e812c4"}
    ev, checks, seen, locked = [], {}, [], []
    t0 = time.time()
    # Room for a second desktop beside the first, by the service's own limit (os/accounts/src/room.rs).
    v = vm(overlay("G45"), "G45", memory=4096, extra_args=args)
    # One command at a time on QEMU's socket, and none of them for long: the screen is read between two of a press.
    turn, over = threading.Lock(), threading.Event()

    def qmp(f, what, **arguments):
        with turn:
            f.write(json.dumps({"execute": what, "arguments": arguments}) + "\n")
            f.flush()
            while not {"return", "error"} & (said := json.loads(f.readline())).keys():
                pass
        if "error" in said:
            raise RuntimeError(f"QMP {what}: {said['error']}")

    def picture(f):
        ppm = os.path.join(folder, f"{threading.get_ident()}.ppm")
        qmp(f, "screendump", filename=ppm)
        with open(ppm, "rb") as x:
            data = x.read()
        w, h = map(int, data.split(None, 3)[1:3])
        return w, h, data[-3 * w * h:]

    def whose(px):
        """Whose window is on it: 40 runs of 8 points in its color, which is a small part of it."""
        return {u for u, c in color.items() if px.count(bytes.fromhex(c) * 8) >= 40}

    def reads(f):
        while not over.is_set():
            try:
                px = picture(f)[2]
                seen.append((time.time(), whose(px), max(px[::301]) < 24))
            except (OSError, RuntimeError, ValueError, IndexError):
                pass
            time.sleep(0.02)

    def between(begin, end):
        """What was read then: how many pictures, whose windows, how many all dark, and the longest time without one."""
        then = [x for x in seen if begin <= x[0] <= end]
        times = [begin, *(x[0] for x in then), end]
        return (len(then), set().union(*(x[1] for x in then)), sum(x[2] for x in then),
                max(y - x for x, y in zip(times, times[1:])))

    def keep(f, name):
        now = picture(f)
        person_times.keep(now, A.out, f"G45-{name}")
        return now

    def button(px, w):
        """The middle of the button for somebody else, beside the bar at the top right (desktop/apps/lock/src/lockStatus.tsx): the bar is
        the first long stretch of light points there, the button's ring is 32 wide and 8 before it."""
        for x in range(w // 2, w - 24):
            if min(px[3 * (40 * w + x):3 * (40 * w + x + 24)]) > 0x90:
                return x - 24, 50
        return None

    def typed(f, keys):
        for key in keys:
            for down in (True, False):
                qmp(f, "input-send-event", events=[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": key}}}])
                time.sleep(0.05)

    def pressed(f, x, y, w, h):
        # First to the middle: each desktop has a pointer of its own, and a tablet that stands where it stood says nothing.
        for place in ((w // 2, h // 2), (x, y)):
            qmp(f, "input-send-event", events=[{"type": "abs", "data": {"axis": n, "value": round(at * 32767 / (size - 1))}}
                                               for n, at, size in zip("xy", place, (w, h))])
            time.sleep(0.2)
        for down in (True, False):
            qmp(f, "input-send-event", events=[{"type": "btn", "data": {"down": down, "button": "left"}}])
            time.sleep(0.05)

    def phase(name, *more):
        """Whether all of it was well."""
        _, out = v.run(f"python3 -I /run/g27/two-desktops-guest.py {name} {' '.join(more)} 2>&1", timeout=300)
        out = out.replace("\r", "")
        got = {n: ok == "True" for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M)}
        got[f"{name} {' '.join(more) if name not in ('setup', 'afar') else ''}".strip() + ": it ran to its end"] = bool(re.search(rf"^end {name}$", out, re.M))
        checks.update(got)
        ev.append(f"--- {name}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)
        return all(got.values())

    def own_window(f, user, name):
        """USER's desktop is on the screen, with their window and nobody else's."""
        end = time.time() + 10
        while (now := whose(picture(f)[2])) != {user} and time.time() < end:
            time.sleep(0.1)
        keep(f, name)
        checks[f"{name}: {user}'s own window is on the screen, and not the other's"] = now == {user}
        return now == {user}

    def picks(f, user):
        """USER, at the sign-in screen: its list is in the order of `rouge-accounts list` and does not go
        round, so to its left end and right from there. (A machine with a developer's key has a third account.)"""
        names = [u["user"] for u in json.loads(v.run("rouge-accounts list", check=True)[1])["users"]]
        typed(f, ["left"] * len(names) + ["right"] * names.index(user))
        time.sleep(0.5)
        keep(f, f"{user}-picked")

    def to_the_sign_in_screen(f, user):
        """From USER's open desktop. False: something is missing that the rest stands on."""
        if not phase("lock", user):
            return False
        w, h, px = keep(f, f"{user}-locked")
        at = button(px, w)
        ev.append(f"--- the button on {user}'s locked screen: {at}")
        checks[f"{user}'s locked screen has the bar that the button stands beside"] = at is not None
        if at is None:
            return False
        locked.append(time.time())
        pressed(f, *at, w, h)
        came = phase("asked", user)
        keep(f, f"{user}-to-the-sign-in-screen")
        return came

    def not_seen(user, right):
        """Until USER's password, from the lock before it, nobody's window; after it only theirs."""
        n, windows, dark, gap = between(locked[-1], right)
        checks[f"way {len(locked)}: neither's window is on the screen from the lock until {user}'s password"] = n >= 20 and not windows
        ev.append(f"--- way {len(locked)}, to {user}: {n} pictures read in {right - locked[-1]:.1f} s, the longest time without one "
                  f"{gap:.2f} s, {dark} all dark; windows seen: {sorted(windows) or 'none'}")
        is_own = own_window(f, user, f"{user}-open-{len(locked)}")
        n, windows, _, gap = between(right, time.time())
        checks[f"way {len(locked)}: after it no window but {user}'s is on the screen"] = n > 0 and not windows - {user}
        ev.append(f"--- after the right password: {n} pictures, the longest time without one {gap:.2f} s; windows seen: {sorted(windows) or 'none'}")
        return is_own

    def signs_in(f, user):
        """At the sign-in screen, USER picked."""
        typed(f, password[user])
        right = time.time()
        typed(f, ["ret"])
        return phase("signed_in", user, color[user]) and right

    def second(f):
        """B signs in beside A, refused once for the memory."""
        if not to_the_sign_in_screen(f, a) or not phase("full"):
            return False
        picks(f, b)
        typed(f, [*password[b], "ret"])
        refused = phase("no_room", b)
        keep(f, "no-room")
        if not phase("free") or not refused:
            return False
        right = signs_in(f, b)
        return right and not_seen(b, right)

    def back(f, user, other, is_full=False):
        """From USER's desktop to OTHER's, who is signed in."""
        if not to_the_sign_in_screen(f, user) or is_full and not phase("full"):
            return False
        picks(f, other)
        typed(f, ["ret"])
        came = phase("came", other)
        keep(f, f"{other}-comes")
        if is_full:
            phase("free")
        if not came:
            return False
        typed(f, [*password[user], "ret"])
        phase("refused", user, other)
        keep(f, f"{other}-refused")
        typed(f, password[other])
        right = time.time()
        typed(f, ["ret"])
        return phase("opened", user, other) and not_seen(other, right)

    def midway(f, name, *more):
        """A guest's part that says when Return is to be pressed, and may put
        the computer to sleep: a key on the serial port wakes it."""
        mark = v.mark()
        v.send(f"\npython3 -I /run/g27/two-desktops-guest.py {name} {' '.join(more)} 2>&1\n")
        if v.wait(["g45 waits"], 60, since=mark)[0] is None:
            checks[f"{name}: it began"] = False
            return False
        time.sleep(0.5)
        typed(f, ["ret"])
        for _ in range(24):
            if v.wait([f"end {name}"], 10, since=mark)[0]:
                break
            v.send("\n")
        with v.lock:
            out = v.buf[mark:].decode("utf-8", "replace").replace("\r", "")
        got = {n: ok == "True" for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M)}
        got[f"{name}: it ran to its end"] = bool(re.search(rf"^end {name}$", out, re.M))
        checks.update(got)
        ev.append(f"--- {name}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)
        return all(got.values())

    def asleep(f, user, other):
        """From USER's desktop toward OTHER's, with a sleep in the middle; then there."""
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup", check=True)
        if not to_the_sign_in_screen(f, user):
            return False
        picks(f, other)
        if not midway(f, "asleep", other, user):
            return False
        keep(f, "woke")
        # A field takes keys after a press or Escape; the list is gone through anew.
        typed(f, ["esc"])
        picks(f, other)
        typed(f, ["ret"])
        if not phase("came", other):
            return False
        typed(f, password[other])
        right = time.time()
        typed(f, ["ret"])
        return phase("opened", user, other) and not_seen(other, right)

    def signed_out(f, user, other):
        """From USER's desktop toward OTHER's, who is signed out on the way."""
        if not to_the_sign_in_screen(f, user):
            return False
        picks(f, other)
        if not midway(f, "signed_out_midway", other, user):
            return False
        keep(f, "signed-out-midway")
        typed(f, ["esc"])
        picks(f, user)
        typed(f, ["ret"])
        if not phase("came_alone", user):
            return False
        typed(f, password[user])
        right = time.time()
        typed(f, ["ret"])
        return phase("open_again", user) and not_seen(user, right)

    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g27 && chmod 755 /run/g27", check=True)
        for name in ("two-desktops-guest.py", "two-people-guest.py", "greeter-guest.py"):
            push_file(v, os.path.join(here, name), f"/run/g27/{name}")
        v.run("chmod 644 /run/g27/*.py", check=True)
        with contextlib.closing(socket.socket(socket.AF_UNIX)) as s:
            s.settimeout(30)
            s.connect(qsock)
            f = s.makefile("rw")
            f.readline()
            qmp(f, "qmp_capabilities")
            reader = threading.Thread(target=reads, args=(f,), daemon=True)
            try:
                # Somebody with no desktop is no reason to refuse the first one for the memory.
                if phase("setup", *(f"{u}:{password[u]}" for u in (a, b))) and phase("afar", b, password[b]) and phase("full"):
                    picks(f, a)
                    if signs_in(f, a) and own_window(f, a, "one-signed-in") and phase("free") and phase("leaves", b, a):
                        reader.start()
                        _ = (second(f) and back(f, b, a) and back(f, a, b, is_full=True)
                             and asleep(f, b, a) and signed_out(f, a, b))
            finally:
                over.set()
                if reader.is_alive():
                    reader.join(30)
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, OSError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        over.set()
        v.stop()
    last = f"way 5: after it no window but {a}'s is on the screen"
    ev.insert(0, f"--- G45 took {time.time() - t0:.0f} s")
    # Each step is tried only if the one before it was well, so the last ones have to be there.
    record("G45", title, crit, last in checks and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_session_anvil():
    """G6 (tasks T240, T301; spec 34): the TEST compositor (anvil) in a user's
    session, chosen for one session with `rouge-session start USER
    --compositor anvil`, now that ours is the default (G3). The tool then
    writes a drop-in of rouge-session@USER.service that runs the TEST wrapper
    with anvil's options.
    Shown: the tool chooses anvil's rendering itself, anvil runs as the user
    on the session's seat, a client draws, a kill is a restart, a stop ends
    it inactive (success); the next start without the option is ours again;
    --software and --hardware are refused without --compositor anvil."""
    import random
    title = "The TEST compositor (anvil) in a user's session, chosen for one session (rouge-session --compositor anvil)"
    crit = ("`rouge-session start USER --software` (ours, the default) is refused and starts nothing. "
            "`rouge-session start USER --compositor anvil` succeeds and says it chose software rendering itself (a "
            "virtio card without virgl); rouge-session@USER.service runs the TEST wrapper "
            "(/usr/libexec/rouge-test/session/compositor) through the tool's drop-in, root's, mode 644; anvil runs with "
            "the user's ID in the session's scope, with XDG_SESSION_ID naming the "
            "session, holding the screen's DRM device and an input device, and ours does not run; "
            "graphical-session.target is active and the manager holds WAYLAND_DISPLAY. Our client draws "
            "90 to 101 % of its 280x176 window in its colour, 10 frames or more. anvil killed is restarted "
            "(NRestarts 1) in a new session and the target is active again. `rouge-session stop` leaves the unit "
            "inactive (success), no Wayland socket, no drop-in, no anvil. Started again without the option, "
            "ours runs with no drop-in and anvil does not; then stop and sign-out exit 0")
    u = "s1"
    pw = f"{u}-{random.getrandbits(32):08x}"
    size = (280, 176)
    colour = "e01b24"
    ours = "/usr/libexec/rouge-compositor"
    wrapper = "/usr/libexec/rouge-test/session/compositor"
    qsock = os.path.join(tempfile.mkdtemp(prefix="g6-"), "qmp.sock")
    d = overlay("G6")
    v = vm(d, "G6", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-qmp", f"unix:{qsock},server=on,wait=off"])
    ev, checks = [], {}
    uid = mgr = ""

    def rcrun(cmd, timeout=300, lines=8):
        _, out = v.run(f"{{ {cmd} ; }} > /run/g6/out 2>&1; echo rc=$?; cut -c1-300 /run/g6/out | tail -{lines}",
                       timeout=timeout)
        m = re.search(r"^rc=(\d+)$", out, re.M)
        return (int(m.group(1)) if m else -1), out

    def state():
        """The session's unit, the compositor and what is around them."""
        dropin = f"/run/systemd/system/rouge-session@{u}.service.d/50-rouge-session.conf"
        _, out = v.run(
            f"echo sid=$(loginctl show-user {uid} -p Display --value 2>/dev/null); "
            f"echo unit=$(systemctl is-active rouge-session@{u}.service); "
            f"echo compositor=$({comp_show(mgr, u, '-P ActiveState -P Result')} 2>&1 | tr '\\n' ' ' | sed 's/ $//'); "
            f"echo restarts=$({comp_show(mgr, u, '-P NRestarts')} 2>/dev/null); "
            f"echo program=$({comp_show(mgr, u, '-P ExecStart')} 2>/dev/null | sed -n 's/.*path=\\([^ ;]*\\).*/\\1/p' | head -1); "
            f"echo dropin=$(stat -c %U:%a {dropin} 2>/dev/null || echo none); "
            f"echo target=$({mgr} systemctl --user is-active graphical-session.target 2>/dev/null); "
            f"echo manager_wayland=$({mgr} systemctl --user show-environment 2>/dev/null | sed -n 's/^WAYLAND_DISPLAY=//p'); "
            f"echo ours_count=$(pgrep -f '^{ours}' | wc -l); echo anvil=$(pgrep -u {uid} -x anvil | wc -l); "
            f"pid=$(pgrep -u {uid} -x anvil | head -1); echo anvil_pid=$pid; "
            f"[ -n \"$pid\" ] && {{ echo anvil_uids=$(awk '/^Uid:/ {{print $2\"/\"$3}}' /proc/$pid/status); "
            f"echo anvil_cgroup=$(cut -d: -f3- /proc/$pid/cgroup); "
            f"echo anvil_session=$(tr '\\0' '\\n' < /proc/$pid/environ | sed -n 's/^XDG_SESSION_ID=//p'); "
            f"echo anvil_drm=$(ls -l /proc/$pid/fd | grep -c ' /dev/dri/card'); "
            f"echo anvil_input=$(ls -l /proc/$pid/fd | grep -c ' /dev/input/event'); }}; "
            f"echo sockets=$(ls /run/user/{uid} 2>/dev/null | grep -c '^wayland-'); "
            f"echo vt=$(cat /sys/class/tty/tty0/active)", timeout=60)
        return dict(re.findall(r"^(\w+)=(.*)$", out, re.M))

    try:
        v.start()
        v.login(300)
        # G6 runs on the TEST disk only (integrity.yml's graphics group),
        # which must carry both: their absence is a failure, not a record.
        rc, out = v.run(f"command -v rouge-session && ls -l {ours} {wrapper}")
        if rc != 0:
            v.poweroff()
            record("G6", title, crit, False, f"the TEST image lacks rouge-session, {ours} or {wrapper}:\n{out}")
            return
        v.run("mkdir -p /run/g6 && chmod 755 /run/g6", check=True)
        rc1, out1 = rcrun(f"NEWPASSWORD='{pw}' rouge-accounts create {u} --size 1G", lines=3)
        rc2, out2 = rcrun(f"PASSWORD='{pw}' rouge-accounts signin {u}", lines=3)
        checks["created and signed in"] = rc1 == 0 and rc2 == 0
        ev.append(f"--- create (rc {rc1})\n{out1}\n--- sign-in (rc {rc2})\n{out2}")
        _, o = v.run(f"id -u {u}; id -g {u}")
        uid, gid = o.split()[:2]
        mgr = (f"setpriv --reuid={uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin "
               f"HOME=/home/{u} XDG_RUNTIME_DIR=/run/user/{uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus")
        v.run(f"systemctl start user@{uid}.service")
        U = f"{mgr} systemd-run --user --wait --pipe --quiet --collect --"

        rc, out = rcrun(f"rouge-session start {u} --software", timeout=60, lines=3)
        f = state()
        checks["--software refused with ours (the default), nothing started"] = (
            rc != 0 and f.get("unit") != "active" and f.get("dropin") == "none")
        ev.append(f"--- --software without --compositor anvil (rc {rc})\n{out}")

        # The play set's windows open late and anvil places each at random:
        # one covered half the client (run 51389495544). They are held back
        # until the client is measured; G7 is their test.
        v.run("mkdir -p /run/systemd/user && ln -sf /dev/null /run/systemd/user/rouge-dev-apps.service", check=True)
        v.run(f"{mgr} systemctl --user daemon-reload", check=True)

        # No --software: the tool sees a virtio card without virgl (T237).
        rc, out = rcrun(f"rouge-session start {u} --compositor anvil", timeout=150, lines=30)
        f = state()
        sid = f.get("sid")
        checks["session starts with anvil"] = rc == 0 and f.get("compositor") == "active success" and bool(sid)
        checks["software rendering chosen by the tool"] = "software rendering: the screen's card" in out
        checks["the tool's drop-in runs the TEST wrapper"] = f.get("program") == wrapper and f.get("dropin") == "root:644"
        checks["anvil as the user on the session's seat, not ours"] = (
            f.get("anvil_uids") == f"{uid}/{uid}" and f.get("anvil") == "1" and f.get("ours_count") == "0"
            and f.get("anvil_cgroup") == f"/user.slice/user-{uid}.slice/session-{sid}.scope"
            and f.get("anvil_session") == sid and int(f.get("anvil_drm") or 0) >= 1 and int(f.get("anvil_input") or 0) >= 1
            and f.get("target") == "active" and bool(f.get("manager_wayland")))
        ev.append(f"--- rouge-session start {u} --compositor anvil (rc {rc})\n{out}\n{f}")

        # A client, started as a service of the user's manager.
        log = "/run/g6/client.log"
        v.run(f"( {U} /usr/libexec/rouge-test/graphics/rouge-gfx-client shm --color {colour} "
              f"--size {size[0]}x{size[1]} --seconds 8 > {log} 2>&1 & )")
        end = time.time() + 120
        while time.time() < end:
            _, n = v.run(f"grep -c ' fps ' {log}; grep -c -E '^result mode=|: error:' {log}")
            n = [int(x) for x in n.split() if x.isdigit()] + [0, 0]
            if n[0] >= 2 or n[1] > 0:
                break
            time.sleep(1)
        _, _, px = screendump(qsock, "G6-client")
        end = time.time() + 90
        while time.time() < end and v.run(f"grep -q -E '^result mode=|: error:' {log}")[0] != 0:
            time.sleep(1)
        _, out = v.run(f"grep -v ' fps ' {log} | cut -c1-300 | tail -10; grep ' fps ' {log} | tail -1")
        n, exp = px.count(bytes.fromhex(colour)), size[0] * size[1]
        m = re.search(r"result mode=\S+ frames=(\d+)", out)
        frames = int(m.group(1)) if m else 0
        checks["a client draws on anvil"] = 0.9 * exp <= n <= 1.01 * exp and frames >= 10
        ev.append(f"--- client: {n} pixels of #{colour} for {exp} ({n / exp:.3f}); {frames} frames\n{out}")
        if not checks["a client draws on anvil"]:
            # Seen once (run 50816662621): 18 frames in 8 s and none of the
            # client's colour on the screen, where a start that works gives
            # about 600 frames. anvil's own messages say whether it had the
            # screen; they are recorded when the check fails.
            _, aj = v.run(f"{comp_log(uid)} --no-pager -o short-monotonic "
                          "2>&1 | cut -c1-240 | tail -40; loginctl list-sessions --no-legend; "
                          "cat /sys/class/tty/tty0/active", timeout=60)
            ev.append(f"--- anvil's own journal, the sessions and the active terminal (the client's check failed)\n{aj}")

        v.run("rm /run/systemd/user/rouge-dev-apps.service", check=True)
        v.run(f"{mgr} systemctl --user daemon-reload", check=True)

        # A kill is a restart, in the same session, still anvil.
        pid = f.get("anvil_pid")
        g = {}
        if pid:  # never `kill 0`: that is the console's own process group
            v.run(f"kill -KILL {pid}")
            end = time.time() + 30
            while time.time() < end:
                time.sleep(1)
                g = state()
                if g.get("anvil_pid") not in ("", pid) and g.get("compositor") == "active success" and g.get("target") == "active":
                    break
        checks["anvil killed is restarted, in a new session"] = (
            bool(pid) and g.get("restarts") == "1" and g.get("anvil_pid") not in ("", pid) and g.get("sid") not in ("", sid)
            and g.get("unit") == "active" and g.get("target") == "active" and g.get("program") == wrapper)
        ev.append(f"--- after a kill of anvil (pid {pid})\n{g}")

        rc, out = rcrun(f"rouge-session stop {u}", timeout=60)
        time.sleep(1)
        g = state()
        checks["stop: inactive (success), no socket, no drop-in, no anvil"] = (
            rc == 0 and g.get("compositor") == "inactive success" and g.get("sockets") == "0"
            and g.get("dropin") == "none" and g.get("anvil") == "0"
            and g.get("sid") == "" and g.get("vt") == "tty1")
        ev.append(f"--- rouge-session stop (rc {rc})\n{out}\n{g}")

        # The choice lasts one session: the next start without it is ours.
        rc, out = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        g = state()
        checks["then without the option: ours again"] = (
            rc == 0 and g.get("compositor") == "active success" and g.get("program") == ours
            and g.get("ours_count") == "1" and g.get("anvil") == "0" and g.get("dropin") == "none")
        ev.append(f"--- a start without the option (rc {rc})\n{out}\n{g}")
        rc, out = rcrun(f"rouge-session stop {u}", timeout=60)
        rc2, so = rcrun(f"rouge-accounts signout {u}", timeout=120, lines=3)
        checks["stop and sign-out"] = rc == 0 and rc2 == 0
        ev.append(f"--- stop (rc {rc}), sign-out (rc {rc2})\n{so}")
        _, j = v.run(f"journalctl -b -u 'rouge-session@*' --no-pager -o short-monotonic | cut -c1-220 | tail -30", timeout=60)
        ev.append(f"--- the session units' journal\n{j}")
        v.poweroff()
    except Exception:  # noqa: BLE001
        ev.append(traceback.format_exc())
        checks["harness"] = False
        with contextlib.suppress(Exception):
            v.stop()
    ok = all(checks.values()) and bool(checks)
    record("G6", title, crit, ok, f"checks: {checks}\n" + "\n".join(ev))


def disc_image(path, label, name, text):
    """An optical disc (ISO 9660) with one small file."""
    def both(n, size):
        return n.to_bytes(size, "little") + n.to_bytes(size, "big")

    def entry(what, sector, length, folder):
        body = bytes([0]) + both(sector, 4) + both(length, 4) + bytes([126, 1, 1, 0, 0, 0, 0, 2 if folder else 0, 0, 0]) + both(1, 2)
        body += bytes([len(what)]) + what
        body += b"\0" * ((len(body) + 1) % 2)
        return bytes([len(body) + 1]) + body

    root = entry(b"\0", 20, 2048, True)
    table = bytes([1, 0]) + (20).to_bytes(4, "little") + (1).to_bytes(2, "little") + b"\0\0"
    table_big = bytes([1, 0]) + (20).to_bytes(4, "big") + (1).to_bytes(2, "big") + b"\0\0"
    first = (b"\1CD001\1\0" + b" " * 32 + label.encode().ljust(32) + bytes(8) + both(200, 4) + bytes(32) + both(1, 2) + both(1, 2)
             + both(2048, 2) + both(len(table), 4) + (18).to_bytes(4, "little") + bytes(4) + (19).to_bytes(4, "big") + bytes(4) + root
             + b" " * 623 + (b"0" * 16 + b"\0") * 4 + b"\1")
    folder = root + entry(b"\1", 20, 2048, True) + entry(f"{name.upper()};1".encode(), 21, len(text), False)
    with open(path, "wb") as f:
        for sector, what in ((16, first), (17, b"\xffCD001\1"), (18, table), (19, table_big), (20, folder), (21, text.encode())):
            f.seek(sector * 2048)
            f.write(what)
        f.truncate(200 * 2048)


def t_external_disks():
    """G29 (task T2034): external disks through the service rouge-disks, asked as
    Files asks (os/services/disks). USB disks are plugged in and pulled out while
    the machine runs; the guest's half is os/tests/external-disks-guest.py. A
    short first part asks the disk service underneath as it comes: why there is
    one of ours in front of it."""
    title = "External disks: opened by the person at the screen alone, and never called ejected while something is not written"
    crit = ("rouge-disks runs as its own user without a capability. The person at the screen finds each external disk in a file of "
            "their own, and none inside the computer; somebody behind finds and opens nothing, and learns nothing. With one volume of "
            "two held, an eject is `busy` and that volume stays as it was. Who lets go at `closing` is waited for; a slow disk is "
            "written out whole before `done`, and is whole with the disk pulled out at once; a copy to it lasts until it is there, but for 16 MiB; whether the whole disk can be taken out is said "
            "for it in a word, which is taken back before anything on it is opened, and is not `safe` after an eject or an opening that failed, nor while an environment has a mount of its own; a volume that nobody uses is closed when the desktop agrees, "
            "never while something holds it, and the disk is whole when it is pulled out then; "
            "a file is written to a FAT, exFAT, ext4 and NTFS stick and the person does nothing more: once the desktop has agreed, the disk is said to be safe within seconds, "
            "and pulled out at that moment each file system is clean and the file whole; a FAT or exFAT stick that a program holds open is asked nothing "
            "while nothing is written, and a file saved and closed ten seconds before it is pulled out is whole on it; a disk that fails to write is never `done`, nor is one "
            "that counts an error for another reason right after a writing, and after a sleep the file says that this may be why; "
            "a question that a disk does not know, asked while nothing is written, changes nothing where the disk has no memory of its own; "
            "one that is pulled out meanwhile is `gone`. A call for a disk that has gone never reaches the next one, also after a sleep. "
            "After a sign-out the disk is closed and the next person can open it. Two people can have one volume open, each in a folder "
            "that the other does not get into, with every file their own; what one of them holds keeps the disk from being ejected, and the answer names who; the eject of one is told to both; "
            "one can sign out and come back while the other goes on; and when the disk is pulled out, both folders go. Ended in the middle of an eject, the service starts "
            "again and finds how things are. An app that has looked at a file no longer keeps the disk, because of the desktop's portal. "
            "While an app runs that was given such a file (a scope with Flatpak's name stands in for it), the portal's "
            "holds.json names the volume and the app, the person's alone to read, and names nothing once it has ended. "
            "A card in the computer's own reader is opened also when it is put in after the service's start, and at no moment does the file say "
            "that it cannot be read, unless that stays so. "
            "On an NTFS stick, a name with accents, Chinese letters and a picture is the same here and on another computer, and what one "
            "person has saved the next one can change. "
            "A disk on which a Windows sleeps is opened only to be read, and not a byte of it changes; a used-up file of such a sleep does not count. "
            "Each of the base's text files is tried with and without it")
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "external-disks-guest.py")
    slow = 10_000_000
    img = {}
    data = "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7"  # what other systems give a data partition
    for name, table in {"two": f"label: gpt\nsize=512MiB, type={data}\ntype={data}\n",
                        "a": "label: dos\ntype=c\n", "b": "label: dos\ntype=c\n",
                        "odd": "label: dos\nsize=64MiB, type=7\ntype=83\n", "bad": "label: dos\ntype=7\n",
                        "in": f"label: gpt\ntype={data}\n", "card": "label: dos\ntype=c\n", "plain": "",
                        "ntfs": "label: dos\nstart=2048, type=7\n", "asleep": "label: dos\nstart=2048, type=7\n",
                        "alone-vfat": "label: dos\ntype=c\n", "alone-exfat": "label: dos\ntype=7\n",
                        "alone-ext4": "label: dos\ntype=83\n", "alone-ntfs": "label: dos\nstart=2048, type=7\n"}.items():
        img[name] = os.path.join(A.work, f"g29-{name}.img")
        with open(img[name], "wb") as f:
            f.truncate((3 << 30) if name == "two" else (128 << 20))
        if table:
            sh("sfdisk", "-q", img[name], input=table)
    ntfs = lzma.open(os.path.join(os.path.dirname(guest), "fixtures/ntfs-names/volume.img.xz")).read()
    # The first has a hibernation file that is used up, as most disks of Windows computers do.
    for name, volume in (("ntfs", ntfs), ("asleep", ntfs.replace(b"wake\0", b"hibr\0")), ("alone-ntfs", ntfs)):
        with open(img[name], "r+b") as f:
            f.seek(2048 * 512)
            f.write(volume)
    img["disc"] = os.path.join(A.work, "g29-disc.img")
    disc_image(img["disc"], "FILM", "who.txt", "DSC01-1\n")
    serial = {"two": "TWO01", "a": "AAA01", "b": "BBB01", "odd": "ODD01", "bad": "BAD01", "plain": "PLN01", "disc": "DSC01", "ntfs": "NTF01", "asleep": "WIN01",
              "alone-vfat": "LFT01", "alone-exfat": "LFT02", "alone-ext4": "LFT03", "alone-ntfs": "LFT04"}
    said, order, t0 = {}, [], time.time()
    v = vm(overlay("G29"), "G29", usb=True, extra_args=[
        "-drive", f"file={img['in']},if=none,format=raw,id=inside", "-device", "virtio-blk-pci,drive=inside,serial=IN01",
        "-drive", f"file={img['card']},if=none,format=raw,id=card", "-device", "sdhci-pci,id=reader", "-device", "sd-card,drive=card"])

    def g(cmd, timeout=300):
        _, out = v.run(f"python3 -I /run/g29/external-disks-guest.py {cmd} 2>&1", timeout=timeout)
        order.append(f"=== {cmd}  [{time.time() - t0:.0f} s]\n{out}")
        print(order[-1], flush=True)
        for line in out.splitlines():
            f = line.split(" | ", 2)
            if len(f) == 3:
                said[f[0]] = f[2]
        if "Traceback (most recent call last)" in out or "no disk " in out:
            said[f"broken {cmd}"] = out[-300:]

    def plug(name, **kw):
        v.plug(name, img[name], serial=kw.pop("serial", serial[name]), **kw)

    def asleep(meanwhile=lambda: None):
        """One sleep, asked of the login service, which tells the others, and
        ended by a key on the serial port as in SR1. The command waits for it."""
        how = "it did not stay asleep: what was to happen in the sleep did not"
        n = "$(cat /sys/power/suspend_stats/success)"
        try:
            v.run(f"n={n}; systemctl suspend -i; for i in $(seq 40); do sleep 0.25; [ {n} = $n ] || break; done", timeout=20)
        except vmtest.Timeout:
            meanwhile()
            time.sleep(2)
            v.send("\n")
            how = "ended by a key"
        v.run("sleep 3", timeout=60)
        order.append(f"=== a sleep, {how}  [{time.time() - t0:.0f} s]")

    ended = ""
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g29 && chmod 755 /run/g29", check=True)
        push_file(v, guest, "/run/g29/external-disks-guest.py")
        g("card-away")
        # First the disk service as it comes, without our text files.
        g("without udev polkit options bus")
        g("setup", timeout=600)
        for name, volumes in (("two", "vfat:DATA exfat:MORE"), ("a", "vfat:SAME"), ("b", "vfat:SAME"), ("odd", "broken:BROKEN luks:SECRET"),
                              ("bad", "exfat:BAD"), ("plain", "whole:PLAIN")):
            plug(name)
            g(f"make {serial[name]} {volumes}")
            v.unplug(name)
        g("internal")
        plug("bad", bad_sector=(64 << 20) // 512)
        g("raw-bad")
        v.unplug("bad")
        plug("two")
        g("raw-portal")
        v.unplug("two")
        # From here on the image as it is, and the service.
        g("with-files")
        g("card")
        g("unit")
        g("unit-views")
        plug("two")
        for case in ("two", "busy", "let-go"):
            g(case)
        v.unplug("two")
        # Pulled out during a write, and put back.
        plug("two")
        g("writing")
        v.unplug("two")
        g("pulled")
        plug("two")
        g("back")
        v.unplug("two")
        # The same label twice; a call that comes late.
        plug("a")
        plug("b")
        g("same-label")
        v.unplug("a")
        v.unplug("b")
        plug("a")
        g("note-a")
        v.unplug("a")
        g("settled")
        plug("b")
        g("stale")
        v.unplug("b")
        # Whether the whole disk can be taken out. (After those with the same label twice:
        # a disk that was ejected keeps its number in the file, and the next one gets another.)
        for case in ("said-first", "used", "inside", "open-fails"):
            plug("a")
            g(case)
            v.unplug("a")
        # Pulled out while it rests, without an eject.
        for case in ("rest", "rested"):
            plug("a")
            g(case)
            v.unplug("a")
        plug("a")
        g("named")
        v.unplug("a")
        for name, case, kw in (("a", "read-only", {"serial": "ROA01", "read_only": True}), ("odd", "odd", {}), ("plain", "plain", {}), ("plain", "case", {"case": True}),
                               ("disc", "disc", {"read_only": True, "disc": True}), ("bad", "bad", {"bad_sector": (64 << 20) // 512})):
            plug(name, **kw)
            g(case)
            v.unplug(name)
        # NTFS from another computer, and what is on the disk itself after a file was saved here.
        plug("ntfs")
        g("ntfs")
        v.unplug("ntfs")
        with open(img["ntfs"], "rb") as f:
            raw = f.read()
        said["ntfs-raw"] = "; ".join(("the name in UTF-16" if "Übung 写字 😀.txt".encode("utf-16-le") in raw else "another name",
                                      "with a number of its owner" if b"$LXUID" in raw else "no number of its owner"))
        plug("ntfs")
        g("ntfs-next")
        v.unplug("ntfs")
        # A Windows sleeps on it: nothing may be written to that disk, not by the opening either.
        plug("asleep")
        g("asleep")
        v.unplug("asleep")
        with open(img["asleep"], "rb") as f:
            f.seek(2048 * 512)
            said["asleep-raw"] = "as it was" if f.read(len(ntfs)) == ntfs.replace(b"wake\0", b"hibr\0") else "changed"
        # A slow disk: a copy lasts as long as the disk needs, and the eject is short.
        plug("two", write_rate=slow)
        g("limit")
        v.unplug("two", write_rate=slow)
        plug("two")
        g("whole limit")
        v.unplug("two")
        # The same with as much waiting in memory as fits: written out whole, and pulled
        # out right after `done`.
        plug("two", write_rate=slow)
        g("slow")
        v.unplug("two", write_rate=slow)
        plug("two")
        g("whole slow")
        g("handed")
        v.unplug("two")
        plug("two")
        g("handed-back")
        g("behind")
        v.unplug("two")
        # Pulled out while two people have it open.
        plug("two")
        g("shared")
        v.unplug("two")
        g("shared-pulled")
        # Pulled out during the eject; the service ended during it.
        plug("two", write_rate=slow)
        g("cut")
        v.unplug("two", write_rate=slow)
        g("cut-after")
        plug("two", write_rate=slow)
        g("killed")
        v.unplug("two", write_rate=slow)
        plug("two", write_rate=slow)
        g("whole killed")
        g("signout")
        v.unplug("two", write_rate=slow)
        g("setup-again")
        # One of two signs out, the other one goes on, and the first one is back.
        plug("two")
        g("shared-left")
        v.unplug("two")
        # Each text file, and what the service's user may do at all.
        plug("a")
        g("rights")
        g("form")
        v.unplug("a")
        # Questions that a disk does not know, with nothing written, and after a write
        # that was lost.
        plug("a", memory=False)
        g("asked")
        v.unplug("a")
        plug("a")
        g("asked asked-memory")
        v.unplug("a")
        plug("bad", bad_sector=(64 << 20) // 512)
        g("asked-bad")
        v.unplug("bad")
        # One right after a writing, after a sleep and without one.
        for case in ("word", "no-word"):
            plug("a")
            g(f"error {case}")
            v.unplug("a")
        # A sleep with a volume open: the same disk, then another in its place.
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup")
        plug("a")
        g("sleep-open sleep")
        asleep()
        g("slept sleep")
        v.unplug("a")
        plug("a")
        g("sleep-open swap")
        asleep(lambda: (v.unplug("a"), plug("b", serial=serial["a"])))
        g("slept swap")
        v.unplug("b")
        # Left to itself on each kind of file system: a file is written and the person
        # does nothing more. The stick is pulled out as soon as it is said to be safe.
        for kind in ("vfat", "exfat", "ext4", "ntfs"):
            name = f"alone-{kind}"
            plug(name)
            g(f"alone-make {kind} {serial[name]}")
            g(f"alone {kind} {serial[name]}")
            v.unplug(name)
            plug(name)
            g(f"alone-after {kind} {serial[name]}")
            v.unplug(name)
        # Held open by a program, so it does not rest: what was saved ten seconds ago is on it.
        for kind in ("vfat", "exfat"):
            name = f"alone-{kind}"
            plug(name)
            g(f"held {kind} {serial[name]}")
            v.unplug(name)
            plug(name)
            g(f"held-after {kind} {serial[name]}")
            v.unplug(name)
        g("after-all")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ended = f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}"
    finally:
        v.stop()
    refused = r"NotAuthorized(CanObtain)?: .*"
    safe, used, unsure = (rf"stick, \S.* \d+, {word}; " for word in ("safe", "not_safe", "not_known"))
    off = r"ok off .*"
    done = r"done, asked by person, power off; not listed"
    want = {
        # Why there is a service. When one of these fails, a new udisks may have
        # repaired it: then look at what the service does because of it.
        "raw-bad-close": r"ok: .*", "raw-bad-errors": r"[1-9]\d*", "raw-bad-eject": r"ok: .*", "raw-bad-eject-gone": "gone",
        "raw-portal-read": r"reads: .*", "raw-portal-without": r"DeviceBusy: .*", "raw-portal-with": r"ok: .*",
        # The service, its files and who is let in.
        "unit": r"active, user rouge-disks, capabilities 0, starts again 0, threads \d+", "unit-exposure": r".* [01]\.\d \S+.*",
        "file-folder": "rouge-disks 750", "file-own": r'0: \{"version":1', "file-other": r"1: .*Permission denied",
        "file-inside": "0; filesystem", "unit-stranger": "kept from it by the bus",
        "call-root": r"Refused not_allowed .*", "call-word": r"BadRequest .*", "call-extra": r"BadRequest .*",
        "call-nothing": r"Refused gone .*", "call-nothing-behind": r"Refused behind .*",
        "two-file": safe + r"p1 DATA 1 vfat closed; p2 MORE 1 exfat closed", "two-file-behind": "0 disks",
        "two-behind-open": r"Refused behind .*", "two-behind-eject": r"Refused behind .*",
        "two-open-1": r"ok /run/media/ann/[0-9a-f]{8}-\d+-p1-\d+ .*", "two-again": "True",
        "two-file-open": used + r"p1 DATA 1 vfat open; p2 MORE 1 exfat open", "two-writes": r"0: TWO01-1 / wrote",
        "two-behind-reads": r"[12]: .*Permission denied.*",
        "busy-eject": r"NotEjected busy p2 .*", "busy-eject-file": r"busy p2, asked by person, power -; " + used + r"p1 DATA 1 vfat closed; p2 MORE 1 exfat open",
        "busy-left": "the same opening, reads TWO01-2", "busy-reopen": r"ok .*",
        "let-go-eject": off, "let-go-eject-file": done, "let-go-eject-gone": "gone", "let-go-holder": "holds, let go",
        # Whether the whole disk can be taken out: taken back before anything is opened, and
        # not said only because every volume is closed.
        "first-said": "safe, not mounted; not_safe, not mounted; not_safe, mounted", "first-open": r"ok /run/media/ann/\S+", "first-eject": off, "first-eject-file": done,
        "used-eject": r"NotEjected failed .*", "used-eject-file": "failed, asked by person, power -; " + unsure + r"p1 SAME \d+ vfat closed",
        "used-killed": unsure + r"p1 SAME \d+ vfat closed", "used-again": off, "used-again-file": done,
        "inside-eject": r"NotEjected failed .*", "inside-eject-file": "failed, asked by person, power -; " + unsure + r"p1 SAME \d+ vfat closed",
        "inside-writes": "goes on; not_known", "inside-over": "not_known", "inside-again": off, "inside-again-file": done,
        "fails-open": r"NotOpened .*", "fails-file": "safe; " + unsure + r"p1 SAME \d+ vfat failed", "fails-killed": unsure + r"p1 SAME \d+ vfat closed",
        "fails-since": "a higher one",
        # A volume that nobody uses: closed only at the desktop's word and while nothing holds it.
        "rest-open": r"ok /run/media/ann/\S+.*", "rest-silent": "as before, not_safe",
        "rest-held-word": r'\["ok", \{"is_soon": true\}\]', "rest-held": "as before, not_safe",
        "rest-free-word": r'\["ok", \{"is_soon": true\}\]', "rest-closed": "closed closed, not mounted, safe, no entry",
        "rested-file": "was open False, was writing no, during a sleep False", "rested-check": "0",
        "rested-open": r"ok .*", "rested-whole": r"(\d+) of \1 MB whole.*", "rested-eject": off,
        # A disk that is pulled out keeps the name of its volume.
        "named-file": "gone: as before", "named-gone": r"SAME \d+",
        # Pulled out, put back, and taken for another one.
        "pull-file": "not listed; was open True, was writing not_known, during a sleep False", "pull-folders": "gone",
        "pull-writer": r"stopped at (write|writing out): .*", "pull-late": r"Refused gone .*",
        "back-attachment": "a new attachment", "back-data": r"(\d+) of \1 MB whole.*", "back-eject": off,
        "same-file": used + r"p1 SAME 1 vfat open \| " + used + r"p1 SAME 2 vfat open", "same-reads": "AAA01-1, BBB01-1",
        "same-eject-a": off, "same-other": used + r"p1 SAME 2 vfat open, reads BBB01-1", "same-eject-b": off,
        "stale-names": r".*: the same name", "stale-open": r"Refused gone .*", "stale-eject": r"Refused gone .*",
        "stale-file": safe + r"p1 SAME \d+ vfat closed", "stale-eject-b": off,
        # Kinds of disks.
        "readonly-open": r"ok /run/media/\S+ switch .*", "readonly-write": r"1: .*Read-only file system", "readonly-eject": off,
        "odd-file": safe + r"p1 \S+ \d+ \S+ not_readable; p2 \S+ \d+ crypto_LUKS encrypted",
        "odd-open-1": r"Refused not_readable .*", "odd-open-2": r"Refused encrypted .*", "odd-eject": off,
        "plain-open": r"ok /run/media/ann/[0-9a-f]{8}-\d+-p0-\d+ .*", "plain-reads": "0: PLN01-1", "plain-eject": off,
        "case-open": r"ok .*", "case-errors": "0", "case-reads": "0: PLN01-1", "case-eject": off, "case-eject-file": done,
        "disc-file": r"optical, \S.* \d+, safe; p0 FILM \d+ iso9660 closed", "disc-open": r"ok /run/media/\S+ (file_system|switch) .*",
        "disc-reads": "0: DSC01-1", "disc-eject": r"ok on .*", "disc-after": "not listed",
        "two-number": "its own, its own, its own", "disc-number": "its own", "card-number": "its own, its own",
        "disc-first": r" \| ".join([r"optical, [^;|]* \d+, safe; p0 FILM \d+ iso9660 closed"] * 8),
        # Names and files between computers, and between people.
        "ntfs-open": r"ok /run/media/ann/\S+ \(.*", "ntfs-theirs": "0: from another computer", "ntfs-ours": "0: saved", "ntfs-eject": off,
        "ntfs-raw": "the name in UTF-16; no number of its owner",
        "ntfs-next-open": r"ok /run/media/bob/\S+ \(.*", "ntfs-next-changes": "0: of ann / of bob / of bob", "ntfs-next-eject": off,
        "asleep-open": r"ok /run/media/ann/\S+ hibernated \(.*", "asleep-file": "hibernated", "asleep-reads": "0: NTF01-1",
        "asleep-saves": "refused", "asleep-eject": off, "asleep-raw": "as it was",
        # `done` is said when it is true.
        "bad-eject": r"NotEjected failed .*", "bad-eject-file": r"failed, asked by person, power -; " + unsure + r"p1 BAD \d+ exfat closed",
        "bad-later": "no entry; " + unsure + r"p1 BAD \d+ exfat closed", "bad-killed-before": "no entry; " + unsure + r"p1 BAD \d+ exfat closed",
        "bad-again": r"NotEjected failed .*", "bad-killed": r"NotEjected failed .*", "bad-disk": "still on",
        "limit-set": r"1 \d\d? MiB; 0", "limit-copy": "as long as the disk needs .*", "limit-eject": "ok off.*", "limit-wait": "short .*",
        "limit-whole": r"60 of 60 MB whole.*",
        "slow-moves": r"[3-9]|\d\d", "slow-eject": "ok off; ok off; one eject", "slow-whole": r"60 of 60 MB whole.*",
        # Pulled out in the middle of an eject, there are two orders. The disk is seen
        # to be gone first; or the last of it cannot be written first, and it leaves the
        # list a moment after the eject has ended. Each is taken only as a whole.
        "cut-eject": "NotEjected (gone|failed)",
        "cut-file": r"NotEjected gone: gone, asked by person, power -; was open True, was writing yes, during a sleep False"
                    r"|NotEjected failed: failed, asked by person, power -; was open False, was writing not_known, during a sleep False",
        "killed-file": "gone, then there", "killed-eject": "no answer.*", "killed-again": r"NotEjected failed .*", "killed-anew-eject": off, "killed-whole": r"60 of 60 MB whole.*",
        # Files handed to an app.
        "handed-read": r"reads: .*", "handed-without": r"NotEjected busy p2 .*", "handed-portal": "active", "handed-read-again": r"reads: .*",
        "holds-file": "ann:600 the volume, for the app", "holds-ended": "nothing held",
        "handed-with": off, "handed-back-old": r"ended: .*", "handed-back-new": r"reads: .*", "handed-back-old-still": r"ended: .*",
        # Who is at the screen.
        "locked-open": r"Refused locked .*", "behind-file-front": used + r"also open for ann; p1 DATA \d+ vfat closed; p2 MORE \d+ exfat closed", "behind-file": used + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat open",
        "behind-open": r"Refused behind .*",
        # Two people at one disk: each has a folder of their own, and one eject is for both.
        "views-socket": "root 711 / rouge-disks 600", "views-person": "no answer: Permission denied", "views-root": "no answer.*", "views-other-unit": "no answer.*",
        "views-refused": "2", "views-rights": "cap_setgid cap_setuid cap_sys_admin; user", "views-exposure": r".* \d\.\d \S+.*",
        "shared-open": r"ok /run/media/bob/[0-9a-f]{8}-\d+-p2-v\d+ \(.*", "shared-again": "True",
        "shared-file-front": used + r"also open for ann; p1 DATA \d+ vfat closed; p2 MORE \d+ exfat open",
        "shared-file": used + r"also open for bob; p1 DATA \d+ vfat closed; p2 MORE \d+ exfat open", "shared-folder": "as udisks makes ann's",
        "shared-bob": "0: TWO01-2 / bob:bob / bob:bob", "shared-ann": "0: of bob / ann:ann / ann:ann", "shared-both": "0: of bob / of ann",
        "shared-apart-ann": r"[12]: .*Permission denied.*", "shared-apart-bob": r"[12]: .*Permission denied.*", "shared-run": r"126: .*Permission denied",
        "shared-busy": r"NotEjected busy p2 held by ann .*", "shared-busy-file": r"busy p2, asked by person, power -; " + used + r"also open for ann; p1 DATA \d+ vfat closed; p2 MORE \d+ exfat closed",
        "shared-busy-ann": r"busy p2, asked by person \(bob\), power -; " + used + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat open", "shared-other": "True",
        "shared-eject": off, "shared-eject-file": done, "shared-eject-gone": "gone", "shared-eject-ann": r"done, asked by person \(bob\), power off; not listed",
        "both-open-ann": r"ok /run/media/ann/\S+ \(.*", "both-open-bob": r"ok /run/media/bob/\S+-v\d+ \(.*", "both-open": "1",
        **{f"both-pulled-{x}": "not listed; was open True, was writing not_known, during a sleep False" for x in ("ann", "bob")},
        "both-pulled-views": "gone", "both-pulled-holder": "still there",
        "left-open-ann": r"ok /run/media/ann/\S+-p2-\d+ \(.*", "left-open-bob": r"ok /run/media/bob/\S+-v\d+ \(.*", "left-write": "0: saved", "left-signout": "0",
        "left-closed": "gone; " + used + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat open", "left-goes-on": "0: of bob / saved",
        "left-back": r"ok /run/media/ann/\S+-v\d+ \(.*", "left-reads": "0: of bob / more / ann", "left-eject": off, "left-eject-file": done, "left-eject-gone": "gone",
        "signout": "0", "signout-closed": r"done, asked by sign_out, power on; " + safe + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat closed",
        "signout-file": "gone", "signout-data": r"60 of 60 MB whole.*", "signout-bob-eject": off,
        # Each text file, with it and without it.
        "right-bus-with": "0 objects", "right-bus-without": r"[1-9]\d* objects",
        "right-polkit-with": r"ok: .*", "right-polkit-without": refused,
        "right-options-with": r"OptionNotPermitted: .*", "right-options-without": r"ok: .*",
        "right-udev-with": "512; new; 0", "right-udev-with-device": "root rouge-disks 640", "right-udev-without": "0; the same; 1",
        # What the service's user may do beyond what the service does.
        "internal-open": refused, "internal-format": refused, "form-internal": refused, "form-format": r"AccessDenied: .*",
        "form-person-open": r"AccessDenied: .*", "form-options": r".*noexec.*; Ann's True, folder 700, file 600", "form-run": r"126: .*Permission denied",
        "form-raw-read": "512", "form-raw-write": r".*Permission denied.*", "form-raw-internal": r"(?!512).*Permission denied.*",
        **{f"{x}-{k}": w for x in ("sleep", "swap") for k, w in {
            "slept": "1", "disk": r"a new attachment; .*", "file": r"was open True, was writing not_known, during a sleep True", "folder": "gone",
            "held": r"who.txt from the held folder: (?!AAA01|BBB01).*", "eject": off}.items()},
        "asked-disk": "write through", "asked-errors": r"3, [1-9]\d*", "asked-eject": off, "asked-eject-file": done,
        "asked-memory-disk": "write back", "asked-memory-errors": r"3, [1-9]\d*", "asked-memory-eject": r"NotEjected failed .*",
        "asked-memory-eject-file": r"failed, asked by person, power -; " + unsure + r"p1 SAME \d+ vfat closed",
        "asked-bad-write": "errors", "asked-bad-eject": r"NotEjected failed .*",
        "asked-bad-eject-file": r"failed, asked by person, power -; " + unsure + r"p1 BAD \d+ exfat closed",
        "word-slept": "over",
        **{f"{x}-{k}": w for x, slept in (("word", ", after a sleep"), ("no-word", "")) for k, w in {
            "errors": "1", "eject": r"NotEjected failed .*", "eject-file": rf"failed{slept}, asked by person, power -; " + unsure + r"p1 SAME \d+ vfat closed",
            "again-eject": off, "again-eject-file": done}.items()},
        # A card in the computer's own reader, which was empty when the service started.
        "card-made": "0", "card-without-driver": "not loaded, not loaded", "card-without": r"(NotOpened|Refused gone) .*",
        "card-with-driver": "not loaded, loaded", "card-again": "done", "card-blank-file": r"card, [^;]* \d+, safe; p0 - \d+ - not_readable",
        # One reading each: at no moment something else.
        **{f"card-{x}file": r"card, [^;]* \d+, safe; p1 EOS \d+ vfat closed" for x in ("without-", "", "again-")}, "card-open": r"ok /run/media/ann/\S+ \(.*",
        "card-reads": "0: EOS01-1 / wrote", "card-limit": r"1 \d\d? MiB", "card-eject": r"ok on .*", "card-eject-file": r"done, asked by person, power on; card, .*, safe; p1 EOS \d+ vfat closed",
        "card-together": "no end and not_safe, then done and safe",
        # And the file of whoever asked says it each time.
        **{f"{x}-eject{y}-file": done for x, y in (("back", ""), ("same", "-a"), ("same", "-b"), ("stale", "-b"), ("readonly", ""), ("odd", ""),
                                                   ("plain", ""), ("signout-bob", ""), ("sleep", ""), ("swap", ""))},
        "killed-again-file": r"failed, asked by person, power -; " + unsure + r"p1 DATA \d+ vfat closed; p2 MORE \d+ exfat closed", "killed-anew-eject-file": done, "handed-with-file": done, "disc-eject-file": r"done, asked by person, power on; .*",
        **{f"alone-{kind}-{k}": w for kind in ("vfat", "exfat", "ext4", "ntfs") for k, w in {
            "word": r'\["ok", \{"is_soon": true\}\]', "safe": "safe, not mounted", "after": r"([4-9]|[12]\d)\.\d", "check": "0 ?",
            "whole": r"(\d+) of \1 MB whole.*", "eject": off}.items()},
        **{f"held-{kind}-{k}": w for kind in ("vfat", "exfat") for k, w in {
            "idle": "nothing", "kept": "1", "whole": r"1 of 1 MB whole.*", "eject": off}.items()},
        "end-unit": "active, started again 4 times", "end-views": "0 running, 0 failed", "end-memory": r"\d+ [1-3]?\d", "end-names": "0",
    }
    wrong = [f"{k}: {said.get(k)!r}, not {w}" for k, w in want.items() if not re.fullmatch(w, said.get(k) or "", re.S)]
    wrong += [f"{k}: {x}" for k, x in said.items() if k.startswith("broken ")]
    # Then the lines of that disk say nothing about the service.
    wrong += [f"THE TEST'S OWN DISK is another one than it should be: the machine reads {said.get(k)!r} from it, not {want[k]!r}. So the lines {k[:-5]}-* say nothing about the service"
              for k in ("asked-disk", "asked-memory-disk") if said.get(k) != want[k]]
    record("G29", title, crit, not wrong and not ended,
           "\n".join(["not as wanted: " + w for w in wrong] or ["every answer as wanted"])
           + f"\n--- G29 took {time.time() - t0:.0f} s\n{ended}\n" + "\n".join(order))


def t_two_people():
    """G27 (task T1980; D252): two people signed in at once, in a VM with a
    virtio display that shows the sign-in screen. Both sign in through the
    account service (G20's stand-in plays the screen); their desktops are the
    image's own. Checked: a terminal for each session, held by root's
    rouge-terminal@N, the sign-in screen at the end of the session in front,
    nothing at the end of one behind, and no way for a person to change what
    is in front (os/tests/two-people-guest.py). Last, the account service's
    change from one to the other, with a stand-in for both desktops
    (os/tests/change-guest.py, T1940): it says what that does not show."""
    title = "Two people signed in at once: a terminal for each, and the account service alone changes who is in front"
    crit = ("Two people who sign in at the sign-in screen have their sessions on terminals 8 and 9, each told so, and "
            "each terminal is root's once the desktop is up and held by rouge-terminal@N from before the compositor's start, "
            "also after a restart, kept by it after the session, and started anew for another person's; every way to change the front (chvt, the login service's "
            "switch methods, the kernel's VT_ACTIVATE) is refused to both; a compositor that dies behind starts again "
            "behind; the session in front, locked through the login service, is marked locked there, and the mark goes "
            "with the session of a compositor that is killed; one that dies in front starts again in front, and past its limit the sign-in screen comes; the end of a session behind changes nothing and frees its terminal; the end of the one in front "
            "brings the sign-in screen and leaves the other behind it; a terminal with a text login is skipped and the "
            "login left; a machine with no developer's key has no rule that lets anybody switch. PLAYED BY THE TEST: "
            "the word that a frame is shown (T1934) and, where no session has ended, the sign-in screen coming forward. "
            "The account service's change between the two (T1940; as the TEST image switches it on): the other comes "
            "forward and `done` is heard, there and back; one behind is refused; the other drawing nothing, showing "
            "nothing, or its session ending or being signed out leaves or brings back the one who asked; a sleep in the middle gives the "
            "change up before the computer sleeps. PLAYED BY THE TEST there: BOTH "
            "desktops, so it is no proof that the locked screen is what is seen, of the time to a real first frame, or "
            "of where the keys go")
    here = os.path.dirname(os.path.abspath(__file__))
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
            # With the sign-in screen (os/tools/vmtest.py).
            *smbios_cred("rouge.test.greeter", "1")]
    # No account and no developer's key: it would show the first start's setup.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g27", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G27"), "G27", memory=6144, extra_args=args)

    def phase(name, script="two-people-guest.py"):
        rc, out = v.run(f"python3 -I /run/g27/{script} {name} 2>&1", timeout=600)
        heard(name, out, rc)

    def heard(name, out, rc=0):
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        if rc != 0 or not re.search(rf"^end {name}$", out, re.M):
            checks[f"the guest ran to its end: {name}"] = False
        ev.append(f"--- {name}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)

    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/system/rouge-greeter.service")[0] != 0:
            v.poweroff()
            record("G27", title, crit, "recorded", "this image has no sign-in screen")
            return
        v.run("mkdir -p /run/g27 && chmod 755 /run/g27", check=True)
        for name in ("two-people-guest.py", "greeter-guest.py", "change-guest.py"):
            push_file(v, os.path.join(here, name), f"/run/g27/{name}")
        v.run("chmod 644 /run/g27/*.py", check=True)
        for name in ("setup", "both", "refusals", "restart-behind", "locked-mark", "crash-front", "end-behind", "end-front",
                     "text-login", "another", "hang-front"):
            phase(name)
        # The change's part ends with a sleep: a key on the serial port ends it.
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup", check=True)
        mark = v.mark()
        v.send("\npython3 -I /run/g27/change-guest.py change 2>&1\n")
        end = time.time() + 600
        while not v.wait([r"end change"], 20, since=mark)[0] and time.time() < end and v.alive():
            v.send("\n")
        heard("change", v.text(mark))
        checks["ran to its end"] = True
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    head = [f"--- G27 took {time.time() - t0:.0f} s"]
    record("G27", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(head + ev))


def t_reauth():
    """G49 (task T2530, D475): "is it really you?" from a sandboxed app to the
    person's desktop and back (os/tests/reauth-guest.py), with a stand-in for
    the desktop: it says what that does not show."""
    title = "A sandboxed app asks whether it is you: the person's desktop is asked, and the app hears yes or no"
    crit = ("A person is signed in; polkit's agent of theirs stands, with no capability. An app in its sandbox, which "
            "the person allowed to ask, calls CheckAuthorization on itself: the desktop is asked for the person's own "
            "password and is told the app's id; the right one gives the app yes, once; a no, and a name that the list "
            "keeps for another app, give no; a wrong password gives nothing until the right one; an app that goes away "
            "takes its question with it; a no given in Settings while the app runs counts for its next question; an "
            "administrator's question ends the app's, which the desktop hears first, but waits for a yes that is on its "
            "way; a person's program registers no agent; polkit starting again takes a standing question back and the "
            "next one works; a call taken back at once leaves none; many calls at once, and a second person's behind, "
            "do not stop the person's in front; signed out and in again, the agent stands for the new session; with the image's own desktop as the image ships, the app hears a plain no at once and no desktop is asked; with the switch on, that desktop shows the app's question, says that the name is only what the app calls itself and answers nothing by itself; after a press on it the right password gives the app yes and Escape a plain no; an administrator's question is shown there, lets the caller through on the right password, and not on a cancel or a lock; the agent ends with the session; the "
            "password is in no line of the journal. PLAYED BY THE TEST: the desktop, up to the part with the image's own, "
            "and the dialog that asks for the permission")
    here = os.path.dirname(os.path.abspath(__file__))
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", *smbios_cred("rouge.test.greeter", "1")]
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g49", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G49"), "G49", memory=6144, extra_args=args)
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g27 && chmod 755 /run/g27", check=True)
        for name in ("reauth-guest.py", "change-guest.py", "two-people-guest.py", "greeter-guest.py", "system-menu-guest.py", "flatpak-repo.sh"):
            push_file(v, os.path.join(here, name), f"/run/g27/{name}")
        v.run("chmod 644 /run/g27/*.py /run/g27/flatpak-repo.sh", check=True)
        rc, out = v.run("python3 -I /run/g27/reauth-guest.py run 2>&1", timeout=1500)
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        checks["the guest ran to its end"] = rc == 0 and bool(re.search(r"^end run$", out, re.M))
        import base64
        for name in re.findall(r"^fact reauth: picture (g49-[a-z-]+)\.png", out, re.M):
            _, png = v.run(f"base64 -w 1000 /run/g27/{name}.png", timeout=120)
            with contextlib.suppress(ValueError):
                data = base64.b64decode("".join(re.findall(r"^[A-Za-z0-9+/]+={0,2}\r?$", png, re.M)).replace("\r", ""), validate=True)
                if data.startswith(b"\x89PNG"):
                    with open(os.path.join(A.out, f"G49-{name[4:]}.png"), "wb") as f:
                        f.write(data)
        ev.append(out[-12000:])
        print(ev[-1], flush=True)
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["the guest ran to its end"] = False
    finally:
        v.stop()
    head = [f"--- G49 took {time.time() - t0:.0f} s"]
    record("G49", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(head + ev))


def person_net_parts(v, parts, checks, ev):
    """Runs parts of person-net-guest.py in the guest (G35, G41)."""
    t0 = time.time()
    for part in parts:
        rc, out = v.run(f"python3 -I /run/g35/person-net-guest.py {part} 2>&1", timeout=1800)
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        if rc != 0 or not re.search(rf"^end {part}$", out, re.M):
            checks[f"the guest ran to its end: {part}"] = False
        ev.append(f"--- {part}  [{time.time() - t0:.0f} s]\n{out[-12000:]}")
        print(ev[-1], flush=True)


def t_person_net():
    """G35 (task T2143): the network of a signed-in person's apps and
    containers (os/tests/person-net-guest.py)."""
    title = "A person's apps and containers have a network of their own"
    crit = ("Two signed-in people each have one. From a sandboxed app with the right to use the network: outside is "
            "reached over IPv4 and IPv6, TCP and UDP, by a datagram larger than a packet too; no address of this computer is, nor the other person's "
            "listeners, over TCP, UDP (alone or to many) or by an echo, and nothing sent to many leaves by the line; two apps of one person reach each other; names "
            "the computer knows are answered, and by the forwarder over UDP and TCP one that only a resolver outside "
            "knows; one app runs across the network's coming, going and changing, with a long transfer unchanged; neither the "
            "app nor a child it has made by the portal's Spawn can change an address, a route or a rule. A container "
            "of Podman's service is in the same network and reaches nothing of the computer either. The holder ended, "
            "an app and a container that run keep their network; stopped by hand, it makes a new one, which the helper "
            "takes up. The computer starting with no network, the helper or pasta alone ended, the computer's rules "
            "flushed, a helper without either of its restrictions (tried again once a second), no holder or one that does not answer, and every "
            "fault of the launcher's file end in no network or no start, never in the computer's network, and no "
            "start waits longer than its bound. A person without subordinate numbers has a network. With IPv6 alone an IPv4 "
            "connection fails at once")
    here = os.path.dirname(os.path.abspath(__file__))
    ev, checks = [], {}
    v = vm(overlay("G35"), "G35", memory=4096)
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g35 && chmod 755 /run/g35", check=True)
        for name, there in (("person-net-guest.py",) * 2, ("person-net-probe.py",) * 2, ("flatpak-repo.sh",) * 2,
                            ("flatpak-guest.py", "fg.py")):  # its allow(), for the first start's question
            push_file(v, os.path.join(here, name), f"/run/g35/{there}")
        v.run("chmod 644 /run/g35/*.py /run/g35/*.sh", check=True)
        person_net_parts(v, ("setup", "look", "broken", "containers", "ipv6"), checks, ev)
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    record("G35", title, crit, bool(checks) and all(checks.values()),
           f"checks: {checks}\n" + "\n".join(ev))


def t_home_devices():
    """G41 (task T2333): what an app finds on the home network
    (os/tests/person-net-guest.py home, os/tests/home-device.py)."""
    title = "An app finds the devices of the home network, and only through the relay"
    crit = ("The computer has a cable to a network with a device on it: two cards of the machine on one wire. A sandboxed "
            "app with the right to use the network finds the device by mDNS, SSDP and WS-Discovery, over IPv4 and IPv6, "
            "by the device's own address, and reaches it at the first of the two it gives. Each question leaves once, "
            "from this computer's address, with nothing of the app's own in it. An mDNS answer from another port than 5353 "
            "is dropped. Two apps on one port both hear an answer that is for all, and what the device says to all; so "
            "does the other person's app, which hears no question. A "
            "program on this computer that listens and speaks on the same groups and to the relay's ports hears no "
            "question and reaches no app. A question that is open when the network goes gets no answer, and the next "
            "one does. A question from an address that the app's network got later is asked too. Of 60 questions at once "
            "40 leave, and the journal says how many were dropped and nothing of who asked. The helper started anew, "
            "or ended by itself, starts another relay, which finds the device; a relay that ends is back by itself. "
            "A server in an app is reached from the device only after the person's yes for that app, sees the device's "
            "address, and no other app or person is reached by it; turned off, the open connection ends (T2334)")
    here = os.path.dirname(os.path.abspath(__file__))
    wire = [x for end in "ab" for x in ("-netdev", f"hubport,id=g41{end},hubid=41",
                                        "-device", f"virtio-net-pci,netdev=g41{end},mac=52:54:00:41:00:0{end}")]
    ev, checks = [], {}
    v = vm(overlay("G41"), "G41", memory=4096, extra_args=wire)
    try:
        v.start()
        v.login(300)
        v.run("mkdir -p /run/g35 && chmod 755 /run/g35", check=True)
        for name, there in (("person-net-guest.py",) * 2, ("person-net-probe.py",) * 2, ("home-device.py",) * 2,
                            ("flatpak-repo.sh",) * 2, ("flatpak-guest.py", "fg.py")):  # as in G35
            push_file(v, os.path.join(here, name), f"/run/g35/{there}")
        v.run("chmod 644 /run/g35/*.py /run/g35/*.sh", check=True)
        person_net_parts(v, ("setup", "home", "reached"), checks, ev)
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    record("G41", title, crit, bool(checks) and all(checks.values()),
           f"checks: {checks}\n" + "\n".join(ev))


def t_system_menu():
    """G43 (task T2200): the desktop's system menu with nobody at the computer
    (os/tests/system-menu-guest.py, which the lab's computer runs too), then
    Restart, Sleep and Shut Down, each chosen in it."""
    title = "The system menu: its rows do what they say, by the keys and by the pointer, and a screen reader is told of each"
    crit = ("In one session by the keys and in one by the pointer: a screen reader finds the menu's rows by their names and "
            "is told of each in turn; Settings opens with the keyboard; Lock Screen locks and the password opens it; with work "
            "under way Sign Out asks, and Cancel leaves the session, its windows and the work; with none it signs out with no "
            "question and the person's folder is closed. Escape gives the keyboard back. The mark says that it opens something and "
            "whether it is open, and the question tells which control has the focus, where Tab reaches Cancel. Then by the keys: Restart, and the computer "
            "starts again; Sleep, and after it the screen is locked and the password opens it; Shut Down, and the computer is off. "
            "For the desktop's 65th build and later")
    here = os.path.dirname(os.path.abspath(__file__))
    # A place that a restart leaves: /var is in memory (E1).
    user, password, folder = "g43", f"g43-{os.urandom(6).hex()}", "/var/lib/rouge/machine/g43"
    ended, boot = r"G43-ended", "cat /proc/sys/kernel/random/boot_id"
    ev, checks, up = [], {}, False
    t0 = time.time()
    v = vm(overlay("G43"), "G43", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"])

    def trial(flags, to=f">> {folder}/said 2>&1"):
        mark = v.mark()
        v.send(f"\nprintf '%s\\n%s\\n' {user} {password} | python3 -I {folder}/system-menu-guest.py {flags} {to}; echo G43-\"ended\"\n")
        return mark

    def heard(out):
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        ev.append(out[-12000:])
        return out

    try:
        v.start()
        v.login(300)
        v.run(f"mkdir -m 700 {folder}", check=True)
        push_file(v, os.path.join(here, "system-menu-guest.py"), f"{folder}/system-menu-guest.py")
        v.run(f"NEWPASSWORD={password} rouge-accounts create {user} --size 1G", check=True)
        _, was = v.run(boot)
        mark = trial("--restart")
        # The computer goes, or the program ends without having chosen Restart.
        p, _ = v.wait([LOGIN, ended], 600, since=mark)
        up = p == LOGIN and relogin(v, mark)
        _, now = v.run(boot)
        checks["Restart, chosen in the menu, starts the computer again"] = up and now.strip() != was.strip()
        # A key on the serial port ends a sleep here (SR1). Where it comes too early it is an empty line.
        v.run("echo enabled > /sys/class/tty/ttyS0/power/wakeup")
        mark = trial("--alone --sleep")
        for _ in range(8):
            if v.wait([ended], 20, since=mark)[0]:
                break
            v.send("\n")
        out = heard(v.run(f"cat {folder}/said")[1])
        checks["Restart was chosen"] = "restart: chosen" in out
        checks["Sleep was tried"] = "keys: Sleep puts the computer to sleep, and it wakes" in checks
        _, said = v.run(f"journalctl -b {'-1' if up else '0'} -o short-monotonic --no-pager -u 'rouge-session@*' -u rouge-leave | tail -40 | cut -c1-240")
        ev.append(f"--- the journal of the two sessions\n{said}")
        # Its words come on the console: nobody reads the disk after it.
        mark = trial("--alone --shut-down", to="2>&1")
        end = time.time() + 180
        while v.alive() and time.time() < end and not v.wait([ended], 5, since=mark)[0]:
            pass
        checks["Shut Down, chosen in the menu, turns the computer off"] = not v.alive()
        with v.lock:
            out = v.buf[mark:].decode("utf-8", "replace")
        heard(out.replace(password, "(the password)")[-3000:])
        checks["ran to its end"] = True
        if v.alive():
            v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError, OSError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}".replace(password, "(the password)"))
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G43 took {time.time() - t0:.0f} s")
    record("G43", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def t_app_view():
    """G28 (task T1983): with two people signed in as in G27, what an app of one
    can learn about the other's programs, and a dev environment's container too
    (os/tests/app-view-guest.py)."""
    title = "Two people signed in at once: an app of one learns nothing about the other's programs"
    crit = ("A sandboxed app with the permissions of an ordinary app but the right to use the network, and a container "
            "without a network, of one of two signed-in people: neither sees anything of the other person's programs or "
            "of the system's services that is not in its list, and nor does an app with the right to use the network, "
            "which is in its person's own network (T2143). The same look finds the other's program where nothing hides it and for root, and "
            "is red for an app once the image's permission ceiling gives it the system bus")
    here = os.path.dirname(os.path.abspath(__file__))
    args = ["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800", *smbios_cred("rouge.test.greeter", "1")]
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        args += smbios_cred(f"systemd.unit-dropin.{unit}~90-g28", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    ev, checks = [], {}
    t0 = time.time()
    v = vm(overlay("G28"), "G28", memory=6144, extra_args=args)

    def phase(script, word):
        rc, out = v.run(f"python3 -I /run/g27/{script} {word} 2>&1", timeout=1800)
        out = out.replace("\r", "")
        for n, ok in re.findall(r"^check (.+?): (True|False)", out, re.M):
            checks[n] = ok == "True" and checks.get(n, True)
        if rc != 0 or not re.search(rf"^end {word}$", out, re.M):
            checks[f"the guest ran to its end: {word}"] = False
        ev.append(f"--- {word}  [{time.time() - t0:.0f} s]\n{out[-6000:]}")
        print(ev[-1], flush=True)

    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/system/rouge-greeter.service")[0] != 0:
            v.poweroff()
            record("G28", title, crit, "recorded", "this image has no sign-in screen")
            return
        v.run("mkdir -p /run/g27 && chmod 755 /run/g27", check=True)
        for name in ("app-view-guest.py", "app-view-look.sh", "two-people-guest.py", "greeter-guest.py",
                     "flatpak-repo.sh"):
            push_file(v, os.path.join(here, name), f"/run/g27/{name}")
        v.run("chmod 644 /run/g27/*.py /run/g27/*.sh", check=True)
        phase("two-people-guest.py", "setup")
        phase("two-people-guest.py", "both")
        phase("app-view-guest.py", "view")
        checks["ran to its end"] = True
        v.poweroff()
    except (vmtest.Timeout, RuntimeError, IndexError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    head = [f"--- G28 took {time.time() - t0:.0f} s"]
    record("G28", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(head + ev))
