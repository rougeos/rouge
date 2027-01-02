"""integrity_play.py: the play set and the sign-in screen. Part of integrity.py, which lists its files."""
import contextlib
import json
import os
import re
import tarfile
import tempfile
import time
import traceback

from integrity_lib import *  # noqa: E402,F401,F403
import vmtest  # noqa: E402
import published_desktop  # noqa: E402
import person_times  # noqa: E402
from integrity_links import crit46, g46_links, title46  # noqa: E402


def network_rights(out):
    """G16's checks, by name, from what network-rights-guest.py printed."""
    try:
        r = json.loads(out.strip().splitlines()[-1])
        root, ears = r["root"], r["heard"]
        checks = {"root is given all of it, the password too": (
                      bool(r["radio"]) and all(x["rc"] == 0 for x in root.values())
                      and '"wrong horse battery staple"' in root["password"]["out"] and root["supplicant"]["out"].startswith("ao ")),
                  "the network was there until root removed it": r["still"] is True and r["deleted"] is True,
                  "root hears the radio go off and on, and the person, who listens too, nothing": (
                      ears["root"]["messages"] >= 2 and ears["person"]["messages"] == 0
                      and any(" is owned by " in x for x in ears["person"]["first"]))}
        for who in ("person", "administrator"):
            x = r[who]
            asked = {k: x[k] for k in ("state", "password", "switch", "scan", "delete", "supplicant")}
            checks[f"{who}: another program's right is asked for" + (", and given" if who == "administrator" else "")] = (
                x["control"]["questions"] >= 1 and (x["control"]["rc"] == 0) == (who == "administrator"))
            checks[f"{who}: the bus refuses each request at once, with no question"] = all(
                y["rc"] == 1 and y["out"].endswith("Access denied") and y["questions"] == 0 and y["seconds"] < 5 for y in asked.values())
            checks[f"{who}: polkit refuses each right at once, with no question"] = (
                x["rights"]["asked"] >= 10 and x["rights"]["given"] == [] and x["rights"]["questions"] == 0
                and x["rights"]["answers"] == ["Not authorized."] and x["rights"]["slowest"] < 5)
            checks[f"{who}: the network's file is closed"] = x["file"] == "Permission denied"
        return checks
    except (ValueError, IndexError, KeyError, TypeError, AttributeError) as e:
        return {f"an answer from the guest ({e!r})": False}


def cover_parts(lit, w, h):
    """The lit pixels of the sign-in screen's cover (desktop/compositor/src/lock.rs) by where they stand: the lock's sign
    in the middle; under it the chosen person's sign-in name (letters 12 points apart, up to 35 with the marks beside it,
    rows 29 to 46) and the password's field (240 x 36 points). And the rest, which is none of the cover's."""
    parts = {"middle": 0, "name": 0, "field": 0, "rest": 0}
    for x, y in lit:
        across, down = abs(x - w // 2), y - h // 2
        parts["middle" if across < 40 and abs(down) < 29 else "name" if across <= 212 and 28 <= down <= 48 else
              "field" if across <= 121 and 55 <= down <= 93 else "middle" if across < 40 and abs(down) < 40 else "rest"] += 1
    return parts


def t_greeter():
    """G20 (task T1306): the TEST image's sign-in screen and the base's half of
    it, in a VM with a virtio display that asks for it: the greeter is what the
    start shows, it comes back, a session's end and a sign-out bring it back, and its
    helper signs in and undoes what does not come to a frame: for that os/tests/greeter-guest.py plays the
    compositor, and a person's session with it, `shown N` included. Then two people sign in with the machine's
    keyboard, with nothing played (T2326). Then a VM with only the firmware's framebuffer."""
    title = "The sign-in screen: what the start shows, how it comes back, and its helper (TEST image)"
    crit = ("Where the credential rouge.test.greeter asks for it, the sign-in screen is on terminal 1, "
            "in a greeter's session of a user with no capability, with no text login; it comes back after six kills "
            "in a row within 12 s each; a session that ends, one killed past its limit and a sign-out each leave it in front; "
            "a sign-out waits 2 s more at most with the screen's unit hanging; its helper answers its compositor "
            "alone, signs in up to a shown frame, and leaves no folder, session or permission where it fails. "
            "With the keyboard, the image's own sign-in screen on its plain cover, service and session: the chosen person's name stands "
            "over the field; a wrong password is told; the right one brings that person's desktop, in a session that starts "
            "locked and is opened by the sign-in; Right chooses the next person, who signs in too.")
    qsock = os.path.join(tempfile.mkdtemp(prefix="g20-"), "qmp.sock")
    guest = os.path.join(os.path.dirname(os.path.abspath(__file__)), "greeter-guest.py")
    qmp = ["-qmp", f"unix:{qsock},server=on,wait=off"]
    # The TEST image shows the sign-in screen only where it is asked for.
    qmp += ["-smbios", "type=11,value=io.systemd.credential:rouge.test.greeter=1"]
    # This computer has no account and no developer's key, so it would show the
    # first start's setup (G26): these drop-ins turn that off.
    for unit in ("rouge-screen.service", "rouge-screen@.service", "rouge-screen-late.service",
                 "rouge-screen-ended.service"):
        qmp += smbios_cred(f"systemd.unit-dropin.{unit}~90-g20", "[Service]\nEnvironment=ROUGE_SETUP_UNLESS=/usr\n")
    # The sign-in as images for people make it: the TEST image has changes between
    # people switched on (T1940), where a desktop is told to open and no file says so.
    qmp += smbios_cred("systemd.unit-dropin.rouge-accounts.service~90-g20", "[Service]\nEnvironment=ROUGE_BETWEEN_PEOPLE=off\n")
    # The plain cover alone, as an image without the program that draws the look (os/files/product-absent) has it: an
    # empty file in the machine's folder takes that piece out. The look over it is G44's.
    plain = smbios_cred("tmpfiles.extra", "d /etc/rouge 0755 root root -\nd /etc/rouge/shell.d 0755 root root -\n"
                                          "f /etc/rouge/shell.d/lock.shell 0644 root root -\n")
    ev, checks = [], {}
    t0 = time.time()

    def cover(name, limit, has_look=False):
        """Whether the screen is the sign-in screen's cover: one dark ground
        with the lock's sign in its middle and nothing else lit, but for the
        chosen person's name and the password's field under it. With
        `has_look`: the look over it, whose time stands elsewhere."""
        end = time.time() + limit
        while True:
            w, h, px = screendump(qsock, name)
            lit = [(i % w, i // w) for i in range(w * h) if px[3 * i + 1] > 0x80]
            parts = cover_parts(lit, w, h)
            if parts["rest"] > 1000 if has_look else parts["middle"] > 100 and not parts["rest"]:
                return True
            if time.time() > end:
                ev.append(f"--- {name}: {w}x{h}, lit pixels {parts}")
                return False
            time.sleep(1)

    def phase(v, name):
        rc, out = v.run(f"python3 /run/g20/greeter-guest.py {name}", timeout=600)
        got = re.findall(r"^check (.+?): (True|False) ?(.*)$", out.replace("\r", ""), re.M)
        for n, ok, _ in got:
            checks[n] = ok == "True"
        # The guest's program leaves by its end alone, with 0, or by a fault.
        checks[f"{name}: its checks ran to their end"] = rc == 0 and bool(got)
        ev.append(f"--- {name}\n{out[-5000:]}")

    d = overlay("G20")
    v = vm(d, "G20", extra_args=["-vga", "none", "-device", "virtio-vga,xres=1280,yres=800"] + qmp + plain)
    try:
        v.start()
        v.login(300)
        if v.run("test -e /usr/lib/systemd/system/rouge-greeter.service")[0] != 0:
            v.poweroff()
            record("G20", title, crit, "recorded", "this image has no sign-in screen")
            return
        v.run("mkdir -p /run/g20 && chmod 755 /run/g20", check=True)
        push_file(v, guest, "/run/g20/greeter-guest.py")
        v.run("chmod 644 /run/g20/greeter-guest.py", check=True)
        phase(v, "start")
        checks["the screen shows it"] = cover("G20-start", 10)
        for name in ("kills", "leaving", "failing", "helper"):
            phase(v, name)
        ev.append("--- the word `shown N` of the helper's checks is played: the session there is a stand-in "
                  "(greeter-guest.py), no compositor runs it")
        checks["the screen shows it at the end"] = cover("G20-end", 10)

        # Sign-ins with the machine's keyboard (T2326).
        def typed(text):
            for ch in text:
                press_key(qsock, "minus" if ch == "-" else ch)

        def seen(name, what, limit=10):
            """Whether `what(the cover's parts, pixel(x, y), the height)` holds of the screen within `limit` seconds."""
            end = time.time() + limit
            while True:
                w, h, px = screendump(qsock, name)
                parts = cover_parts([(i % w, i // w) for i in range(w * h) if px[3 * i + 1] > 0x80], w, h)
                if what(parts, lambda x, y: tuple(px[(y * w + x) * 3:(y * w + x) * 3 + 3]), h):
                    return True
                if time.time() > end:
                    ev.append(f"--- {name}: lit pixels {parts}")
                    return False
                time.sleep(1)

        def is_desktop(parts, pixel, h):
            # The wallpaper at the left edge; the cover is under 20 in each channel.
            return min(pixel(4, h * 6 // 10)) > 40

        phase(v, "people")
        checks["keyboard: the chosen person's name stands on the screen"] = seen(
            "G20-name", lambda parts, _, h: parts["name"] > 100 and parts["middle"] > 100 and not parts["rest"])
        typed("wrong-one-12")
        checks["keyboard: what is typed stands in the field as dots"] = seen(
            "G20-typed", lambda parts, _, h: parts["field"] > 100 and not parts["rest"])
        press_key(qsock, "ret")
        phase(v, "wrong")
        typed("g20-trial-12345")
        press_key(qsock, "ret")
        phase(v, "first")
        checks["keyboard: the first person's desktop is on the screen"] = seen("G20-first", is_desktop, 30)
        phase(v, "left")
        checks["keyboard: the sign-in screen is on the screen again"] = cover("G20-left", 10)
        press_key(qsock, "right")
        typed("g20-trial-12345")
        press_key(qsock, "ret")
        phase(v, "second")
        v.poweroff()

        # A computer whose card has no driver: the firmware's framebuffer.
        v = vm(overlay("G20-fb"), "G20-fb", extra_args=["-vga", "none", "-device", "ramfb"] + qmp)
        v.start()
        v.login(300)
        checks["firmware framebuffer only: the sign-in screen within the timer's time and 10 s"] = \
            v.run("(for i in $(seq 100); do systemctl -q is-active rouge-greeter && exit 0; sleep 0.2; done; exit 1)",
                  timeout=60)[0] == 0
        checks["firmware framebuffer only: the screen shows it, with its look"] = cover("G20-fb", 30, has_look=True)
        _, out = v.run("journalctl -b -u rouge-screen-late -u rouge-greeter -o short-monotonic --no-pager | tail -15")
        ev.append(f"--- firmware framebuffer\n{out}")
        v.poweroff()
    except (vmtest.Timeout, RuntimeError) as e:
        ev.append(f"--- the test ended early: {type(e).__name__}: {e}\n{tail(v)}")
        checks["ran to its end"] = False
    finally:
        v.stop()
    ev.insert(0, f"--- G20 took {time.time() - t0:.0f} s")
    record("G20", title, crit, bool(checks) and all(checks.values()), f"checks: {checks}\n" + "\n".join(ev))


def zones_at_top(log):
    """The pieces of the shell that reserve space, from the compositor's
    "a layer surface committed" lines in order: name to True when the usable
    area's top moved down with the piece's zone, so that it lies along the top."""
    at_top, y = {}, 0
    for m in re.finditer(r"shell process `([^`]+)`: a layer surface committed \(.*?exclusive zone Some\((\w+)(?:\((\d+)\))?\)\); "
                         r"usable area -?\d+,(-?\d+) ", log):
        name, kind, size, top = m[1], m[2], int(m[3] or 0), int(m[4])
        if kind == "Exclusive" and size > 0:
            at_top[name] = at_top.get(name, False) or top > y
        y = top
    return at_top


def strip_in(pixel, height):
    """The development strip's colour and the row of its top line, from a picture's `pixel(x, y)`: up from the bottom at
    x 5 (inside its padding, under no window: it is above them) to the first light rows, then while the colour stays.
    Dark rows under it are passed over: the desktop's rounded corner is black there (T431), and the dock, which may lie
    under the strip (T780), leaves the wallpaper beside it, which is under 130. No light row in the lower half: `height`."""
    y = height - 2
    while y > height // 2 and sum(pixel(5, y)) / 3 < 150:
        y -= 1
    if y <= height // 2:
        return pixel(5, height - 2), height
    # Past the soft edge of the corner's curve, inside the strip's 33 rows.
    top = y - 4
    colour = pixel(5, top)
    while top > height // 2 and all(abs(a - b) <= 6 for a, b in zip(pixel(5, top - 1), colour)):
        top -= 1
    return colour, top - 1


# What the compositor's control socket says about the windows, read as the
# session's user (desktop/compositor/README.md, "control"): one JSON line.
# `windows.py` prints the control socket's windows as a JSON list, [] when
# it cannot read them (G7's checks read windows that are there). With the
# argument `checked` (G8, T519) it prints {"ok": ..., "error": ..., "windows":
# [...]} instead, ok true only for a reply of ours with its list, so that an
# empty list is told apart from a reading that failed.
G7_WINDOWS = """import json, os, socket, sys
def read():
    rt = os.environ["XDG_RUNTIME_DIR"]
    names = sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))
    if not names:
        return False, "no control socket in " + rt, []
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(os.path.join(rt, names[0]))
    s.sendall(b'{"cmd":"windows"}\\n')
    d = b""
    while not d.endswith(b"\\n"):
        c = s.recv(65536)
        if not c:
            break
        d += c
    r = json.loads(d)
    if isinstance(r, dict) and r.get("ok") is True and isinstance(r.get("windows"), list):
        return True, "", r["windows"]
    ws = r.get("windows", []) if isinstance(r, dict) else r
    return False, "the reply holds no list of windows: " + d.decode("utf-8", "replace")[:200], ws if isinstance(ws, list) else []
checked = sys.argv[1:] == ["checked"]
try:
    ok, error, ws = read()
except Exception as e:  # noqa: BLE001
    ok, error, ws = False, f"{type(e).__name__}: {e}", []
ws = [{k: w.get(k) for k in ("id", "app_id", "title", "x", "y", "width", "height", "frame", "focused", "mapped", "sandbox")}
      for w in ws if isinstance(w, dict)]
print(json.dumps({"ok": ok, "error": error, "windows": ws} if checked else ws))
"""

# G8 (task T519, os/docs/apps.md): what apps/files.bst and apps/system-apps.bst
# install, read as root before the session starts. The three session files
# and the icon are compared, byte for byte, with what the image's own copy of the
# framework's command (kit-react.mjs service-files, the launcher's bundle of
# the same commit) writes for the installed app now, from its declaration
# and its installed icon (the app's folder has no drawing in it); then their modes and
# owners, the drop-in and the link that start Files at sign-in, the list of
# system apps, and the desktop entry's validation. key=value lines.
G8_FILES_STATIC = r"""a=/usr/lib/rouge/apps/files; u=/usr/lib/systemd/user; id=com.rougeos.Files; unit=app-$id.service
icon=/usr/share/icons/hicolor/scalable/apps/$id.svg
out=/run/g7/service-files; src=/run/g7/files-app; rm -rf "$out" "$src"; mkdir -p "$out" "$src"
cp "$a/package.json" "$src/"; cp "$icon" "$src/icon.svg"
( cd "$src" && env -i PATH=/usr/bin:/bin /usr/bin/node /usr/lib/rouge/kit/kit-react.mjs service-files \
    --installed "$a" --out "$out" ) > /run/g7/service-files.log 2>&1; echo "generated=$?"
echo "generated_files=$(cd "$out" && find . -type f | sort | tr '\n' ' ')"
same() { cmp -s "$out/$1" "$2" && echo yes || echo no; }
echo "same_desktop=$(same applications/$id.desktop /usr/share/applications/$id.desktop)"
echo "same_bus=$(same dbus-1/services/$id.service /usr/share/dbus-1/services/$id.service)"
echo "same_unit=$(same systemd/user/$unit $u/$unit)"
echo "same_icon=$(same icons/hicolor/scalable/apps/$id.svg "$icon")"
echo "mode_desktop=$(stat -c '%a %U:%G' /usr/share/applications/$id.desktop 2>&1)"
echo "mode_bus=$(stat -c '%a %U:%G' /usr/share/dbus-1/services/$id.service 2>&1)"
echo "mode_unit=$(stat -c '%a %U:%G' $u/$unit 2>&1)"
echo "mode_icon=$(stat -c '%a %U:%G' "$icon" 2>&1)"
echo "dropins=$(ls $u/$unit.d 2>/dev/null | tr '\n' ' ')"
echo "follows=$(grep -c -x -e After=graphical-session.target -e PartOf=graphical-session.target $u/$unit)"
echo "wants=$(readlink $u/graphical-session.target.wants/$unit 2>&1)"
echo "app=$(ls "$a" "$a/dist" 2>&1 | tr '\n' ' ')"
echo "list=$(grep -v '^#' /usr/lib/rouge/system-apps.list 2>&1 | grep -v '^$' | tr '\n' ' ')"
echo "mode_list=$(stat -c '%a %U:%G' /usr/lib/rouge/system-apps.list 2>&1)"
v=$(desktop-file-validate /usr/share/applications/$id.desktop 2>&1); echo "validate=$? $(printf '%s' "$v" | tr '\n' ' ' | cut -c1-300)"
echo "--- the generator's output"; cut -c1-200 /run/g7/service-files.log | head -5
for f in /usr/share/applications/$id.desktop /usr/share/dbus-1/services/$id.service $u/$unit; do
  echo "--- $f"; cut -c1-200 "$f" 2>&1 | grep -v '^#'
done
"""

# G8's temporary folders (T657, files/presets/50-rouge-app-tmp.conf), as the
# user: two apps more, one whose name holds an escaped "-" and one that the
# first starts through the user's manager; then, for each app-*.service, a
# line `unit|NAME|PrivateTmp|its main process's TMPDIR|that folder's mode,
# owner and type`; then the two stopped, and what is left of their folders.
# And what a start of the second one does besides its program, as
# `start|Restart|ExecCondition, ExecStartPre and ExecStartPost`: nothing in
# the image may add to it, or the document an app is opened with is opened
# twice (kit T625, which starts apps under such names).
G8_TMP = r"""T=$XDG_RUNTIME_DIR/app-tmp
systemd-run --user --quiet --collect --slice=app.slice --unit='app-org.example.t\x2dmp@1.service' \
  sh -c 'systemd-run --user --quiet --collect --slice=app.slice --unit=app-org.example.kid@1.service sleep 120; exec sleep 120'
sleep 2
systemctl --user list-units --plain --no-legend --state=active 'app-*.service' | awk '{print $1}' | while read -r n; do
  p=$(systemctl --user show -P MainPID "$n")
  d=$(tr '\0' '\n' < "/proc/$p/environ" | sed -n 's/^TMPDIR=//p')
  printf 'unit|%s|%s|%s|%s\n' "$n" "$(systemctl --user show -P PrivateTmp "$n")" "$d" "$(stat -c '%a %U %F' "$d" 2>&1)"
done
k=app-org.example.kid@1.service
printf 'start|%s|%s\n' "$(systemctl --user show -P Restart $k)" \
  "$(systemctl --user show -P ExecCondition -P ExecStartPre -P ExecStartPost $k | tr -d '\n')"
systemctl --user stop 'app-org.example.t\x2dmp@1.service' app-org.example.kid@1.service
echo "left=$(ls -A "$T" | grep -c '^app-org[.]example[.]')"
"""

# G8's opens (apps T557, T576): Files' saved windows, read from its own
# database (apps/files/src/windowState.ts at the pin: the table open_windows,
# one row a window, its folder `path` relative to Files' Home, $HOME/files)
# with Node's SQLite, as the user. A running app keeps the file for itself
# (T1694), so a copy is read: the log first, so that what goes from it into
# the database meanwhile is in one of the two. One JSON line: {"ok": true,
# "rows": [{"key", "path"}]}, or {"ok": false, "error"}.
G8_ROWS = r"""import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
const into = mkdtempSync(join(tmpdir(), "g8-rows-"));
try {
  const [from, copy] = [process.argv[2], join(into, "windows.sqlite")];
  if (existsSync(`${from}-wal`)) copyFileSync(`${from}-wal`, `${copy}-wal`);
  copyFileSync(from, copy);
  const db = new DatabaseSync(copy);
  const rows = db.prepare("SELECT window_key AS key, path, selected FROM open_windows ORDER BY rowid").all();
  db.close();
  console.log(JSON.stringify({ ok: true, rows: rows.map(r => ({ key: String(r.key), path: String(r.path), selected: String(r.selected) })) }));
} catch (e) {
  console.log(JSON.stringify({ ok: false, error: String((e && e.message) || e).slice(0, 300) }));
}
rmSync(into, { recursive: true, force: true });
"""


def g8_folders(v, u, checks, ev, modes=("launcher", "session")):
    """G8's part on the folders of an app of the image (T756), all of it in
    os/tests/app-folders-guest.py: the launcher alone, then the session's apps;
    and, when asked, the reserved folder with the account full (T2062)."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "app-folders-guest.py"), "/run/g7/app-folders-guest.py")
    for mode in modes:
        t0 = time.time()
        _, o = v.run(f"python3 -I /run/g7/app-folders-guest.py {mode} {u} 2>&1 | tail -1", timeout=600 if mode == "full" else 300)
        try:
            r = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            r = {"checks": {}, "seen": o[-1500:]}
        checks[f"app folders, {mode}: the guest script answered"] = bool(r["checks"])
        checks.update({f"app folders: {k}": ok for k, ok in r["checks"].items()})
        ev.append(f"--- app folders, {mode}, in {round(time.time() - t0, 1)} s\n{json.dumps(r['seen'], indent=1)}")


def g8_gio_mime(out, kind):
    """`gio mime KIND`, as glib 2.88's gio/gio-tool-mime.c prints it: with a
    default, `Default application for “KIND”: ID`, then `Registered
    applications:` and a tab-indented ID a line (or `No registered
    applications`), then the same for `Recommended applications:`; with none,
    the one line `No default applications for “KIND”`. Returns (the default's
    id, the registered ids), or (None, None) for any other text."""
    lines = out.splitlines()
    m = re.fullmatch(r"Default application for “" + re.escape(kind) + r"”: (\S+)", lines[0]) if lines else None
    if not m:
        return None, None
    rest, registered = lines[1:], []
    if rest[:1] == ["Registered applications:"]:
        rest = rest[1:]
        while rest and rest[0].startswith("\t") and rest[0].strip():
            registered.append(rest.pop(0).strip())
    elif rest[:1] == ["No registered applications"]:
        rest = rest[1:]
    else:
        return None, None
    if not rest or rest[0] not in ("Recommended applications:", "No recommended applications"):
        return None, None
    return m.group(1), registered


# G10 (task T591, kit T584): a sandboxed app's launch to an app of ours is
# refused. Run by bash inside the tests' own Flatpak app (flatpak-repo.sh's
# org.rouge.Test.Wayland, whose runtime holds bash and gdbus), its script
# on standard input: the session bus policy its /.flatpak-info holds, one
# `policy: ` line each, then gdbus's call of Activate on com.rougeos.Files
# with an empty platform-data dictionary (typed, so that gdbus needs no
# introspection to build it), its output, and `gdbus=<status>`.
G10_SANDBOX = r"""p=
while IFS= read -r l; do
  case "$l" in "[Session Bus Policy]") p=1; continue ;; "["*) p= ;; esac
  [ -n "$p" ] && [ -n "$l" ] && echo "policy: $l"
done < /.flatpak-info
gdbus call --session --timeout 20 --dest com.rougeos.Files --object-path /com/rougeos/Files \
  --method org.freedesktop.Application.Activate '@a{sv} {}' 2>&1
echo "gdbus=$?"
"""


def g12_opens(v, mgr, rcrun, checks, ev):
    """G12's rows for a file opened as Files opens it (open-read-only-guest.py): a viewer and an editor."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "open-read-only-guest.py"), "/run/g7/open-read-only-guest.py")
    rc, o = rcrun(f"chmod 644 /run/g7/open-read-only-guest.py; {mgr} systemd-run --user --wait --pipe --quiet --collect "
                  f"--slice=app.slice --unit=app-org.example.opener@2.service python3 -I /run/g7/open-read-only-guest.py "
                  f"> /run/g7/open-read-only.json", timeout=900)
    _, said = v.run("tail -n 1 /run/g7/open-read-only.json", timeout=60)
    try:
        got = json.loads(said.strip().splitlines()[-1])
        checks.update(got["checks"])
        ev.append(f"--- a viewer and an editor (rc {rc}), in {round(time.time() - t0, 1)} s\n{json.dumps(got['seen'])}")
    except (ValueError, IndexError, KeyError):
        checks["a viewer and an editor were opened"] = False
        ev.append(f"--- a viewer and an editor (rc {rc}): no answer\n{o}\n{said[-1500:]}")


def g12_starts(v, uid, mgr, rcrun, checks, ev):
    """G12's first step: G12_OPENER, and what it said."""
    t0 = time.time()
    with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
        t.write(G12_OPENER)
    push_file(v, t.name, "/run/g7/g12-opener.sh")
    os.unlink(t.name)
    rc, o = rcrun(f"chmod 644 /run/g7/g12-opener.sh; {mgr} systemd-run --user --wait --pipe --quiet --collect "
                  f"--slice=app.slice --unit=app-org.example.opener@1.service bash /run/g7/g12-opener.sh", timeout=240, lines=40)
    ev.append(f"--- the opener (rc {rc}), in {round(time.time() - t0, 1)} s\n{o}")
    f = dict(re.findall(r"^(\w+)=(.*)$", o, re.M))
    checks["it is as an app of the image is"] = f.get("group", "").endswith("/app-org.example.opener@1.service")
    checks["a Flatpak app started from it: a scope of its own, and the permission it asks for"] = (
        re.search(r"/app-flatpak-org\.rouge\.Test\.Wayland-\d+\.scope$", f.get("inside", "")) is not None
        and "wayland" in f.get("sockets", "").split(";") and "Nothing is granted" not in o)
    checks["a file in its TMPDIR, handed to that app, is read there"] = (
        re.fullmatch(rf"/run/user/{uid}/doc/[^/]+/note\.txt", f.get("given", "")) is not None and f.get("read") == "the-note")
    checks["our own services know it for the person's program"] = f.get("service") == f"{uid} user"
    checks["Podman has the person's id and range, from it and outside it"] = (
        f.get("podman_in_app") == "2" and f.get("podman_outside") == "2")


def g14_picture(v, user, checks, ev, asked_to_crash):
    """G14: os/tests/now-playing-guest.py, with the tests' Flatpak app that G10 installed."""
    t0 = time.time()
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "now-playing-guest.py"), "/run/g7/now-playing-guest.py")
    _, o = v.run(f"python3 -I /run/g7/now-playing-guest.py {user} org.rouge.Test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
        asked_to_crash.update(r["seen"].get("a crash", {}).get("killed", []))
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g18_awake(v, user, checks, ev):
    """G18: os/tests/awake-guest.py, with the tests' Flatpak app that G10 installed. The piece of
    the shell that it reads was put in the machine's folder before the session."""
    t0 = time.time()
    _, o = v.run(f"python3 -I /run/g7/awake-guest.py {user} org.rouge.Test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g19_compositor(v, user, checks, ev):
    """G19: os/tests/compositor-guest.py, beside now-playing-guest.py that G14 put there, with the
    tests' Flatpak app that G10 installed."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "compositor-guest.py"), "/run/g7/compositor-guest.py")
    t0 = time.time()
    _, o = v.run(f"python3 -I /run/g7/compositor-guest.py {user} org.rouge.Test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g21_offered(v, user, checks, ev):
    """G21: os/tests/offered-guest.py, with the list and what it reads beside what G14 and G19 put there."""
    here = os.path.dirname(os.path.abspath(__file__))
    for name in ("offered-guest.py", "offered_globals.py", "offered-globals"):
        push_file(v, os.path.join(here, name), f"/run/g7/{name}")
    t0 = time.time()
    _, o = v.run(f"python3 -I /run/g7/offered-guest.py {user} org.rouge.Test.Wayland 2>&1 | tail -1", timeout=300)
    try:
        r = json.loads(o.strip().splitlines()[-1])
        checks.update({str(k): x is True for k, x in r["checks"].items()})
        ev.append(f"in {round(time.time() - t0, 1)} s\n" + json.dumps(r["seen"], indent=1)[:20000])
    except (ValueError, IndexError, KeyError, TypeError, AttributeError):
        ev.append(f"no result from the guest:\n{o[-3000:]}")


def g10_answer(out):
    """What gdbus said of the sandboxed call (G10): (its status, the D-Bus
    error's name, its message, the policy lines). gdbus prints a call's
    error as `Error: GDBus.Error:NAME: MESSAGE`; any other shape, or more
    than one such line, gives no name."""
    status = re.findall(r"^gdbus=(\d+)$", out, re.M)
    errors = re.findall(r"^Error: GDBus\.Error:([A-Za-z_][A-Za-z0-9_.]*): (.*)$", out, re.M)
    policy = re.findall(r"^policy: (.*)$", out, re.M)
    name, message = errors[0] if len(errors) == 1 else (None, None)
    return (int(status[0]) if len(status) == 1 else None), name, message, policy


# G12 (task T657): what an app of the image can start. Run as the user in a
# unit with an app's name, so with the image's drop-in for apps
# (files/presets/50-rouge-app-tmp.conf): the tests' Flatpak app and the
# permission it asks for, a temporary file handed to it through the document
# portal, the example service's word on who calls, and Podman's ids. With
# PrivateTmp=yes in that drop-in the first and the last of these fail (seen
# in base run 51312656938).
G12_OPENER = r"""app=org.rouge.Test.Wayland
echo "group=$(cut -d: -f3 /proc/self/cgroup)"
flatpak run --command=bash $app -c 'echo "inside=$(</proc/self/cgroup)"
while IFS= read -r l; do case "$l" in sockets=*) echo "$l" ;; esac; done < /.flatpak-info' 2>&1
echo the-note > "$TMPDIR/note.txt"
flatpak run --file-forwarding --command=bash $app -c 'echo "given=$1"; read -r l < "$1"; echo "read=$l"' sh @@ "$TMPDIR/note.txt" @@ 2>&1
python3 - <<'P'
import json, socket
s = socket.socket(socket.AF_UNIX); s.settimeout(15); s.connect("/run/rouge-example/socket")
s.sendall(b'{"method":"org.rouge.Example.Count","parameters":{}}\0')
b = b""
while not b.endswith(b"\0"):
    d = s.recv(4096)
    if not d: break
    b += d
r = json.loads(b[:-1] or b"{}").get("parameters", {})
print(f"service={r.get('uid')} {r.get('class')}")
P
ranges() { t=$(cat); echo "$t" >&2; echo "$t" | grep -cE '^ *[0-9]+ +[0-9]+ +[0-9]+$'; }
echo "podman_in_app=$(podman unshare cat /proc/self/uid_map 2>&1 | ranges)"
echo "podman_outside=$(systemd-run --user --wait --pipe --quiet --collect --unit=g12-outside.service podman unshare cat /proc/self/uid_map 2>&1 | ranges)"
"""


G10_SANDBOXED = ("com.rougeos.Launch.Sandboxed",
                 "a sandboxed app cannot launch another app this way; it opens files through the portal")


# G9 (task T571): the framework's helper for system values, kit-system
# (kit/system.bst; desktop/system/README.md). `system.py static`, as root: where
# the launcher's KIT_ADDON puts the native module (read from /usr/bin/kit-react
# itself), the helper beside it, its mode and owner, its file capabilities
# (the xattr, and getcap with /usr/bin/newuidmap, which has one, so that an
# empty answer is a reading), what it links (ldd), and the sound server's
# two tools it runs. `system.py run FAMILY HELPER`, as the user: the helper
# started on pipes, its input held open, its first two lines with the
# seconds each came after the start (read for at most 5 s), then its input
# closed and its end waited for 3 s. With no FAMILY it is a program that says
# one line by itself (rouge-menus, T2454). One line of JSON each.
G9_SYSTEM = r"""import errno, json, os, re, select, stat, subprocess, sys, time


def static():
    r = {}
    try:
        text = open("/usr/bin/kit-react").read()
    except OSError as e:
        print(json.dumps({"error": f"/usr/bin/kit-react: {e}"}))
        return
    r["kit"] = re.findall(r'^KIT=(/\S+)$', text, re.M)
    r["addon"] = re.findall(r'^export KIT_ADDON="\$KIT/([^"/]+)"$', text, re.M)
    if len(r["kit"]) != 1 or len(r["addon"]) != 1:
        print(json.dumps(r))
        return
    h = r["helper"] = os.path.join(r["kit"][0], "kit-system")
    r["module_there"] = os.path.isfile(os.path.join(r["kit"][0], r["addon"][0]))
    try:
        st = os.lstat(h)
        r["regular"] = stat.S_ISREG(st.st_mode)
        r["mode"] = oct(st.st_mode & 0o7777)
        r["owner"] = [st.st_uid, st.st_gid]
        r["size"] = st.st_size
    except OSError as e:
        r["stat_error"] = str(e)
    try:
        os.getxattr(h, "security.capability", follow_symlinks=False)
        r["xattr_caps"] = "present"
    except OSError as e:
        r["xattr_caps"] = "none" if e.errno == errno.ENODATA else f"error: {e}"
    for key, cmd in (("getcap", ["getcap", h, "/usr/bin/newuidmap"]), ("ldd", ["ldd", h])):
        try:
            p = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
            r[key] = [p.returncode, p.stdout[-2000:], p.stderr[-300:]]
        except (OSError, subprocess.SubprocessError) as e:
            r[key] = [-1, "", str(e)]
    r["tools"] = {t: os.path.isfile(t) and os.access(t, os.X_OK) for t in ("/usr/bin/pw-dump", "/usr/bin/wpctl")}
    # The reader of the apps' menus beside it (T2454).
    try:
        m = os.path.join(r["kit"][0], "rouge-menus")
        st = os.lstat(m)
        r["menus"] = [stat.S_ISREG(st.st_mode), oct(st.st_mode & 0o7777), st.st_uid, st.st_gid, "security.capability" in os.listxattr(m)]
    except OSError as e:
        r["menus"] = str(e)
    print(json.dumps(r))


def run(family, helper):
    t0 = time.monotonic()
    try:
        p = subprocess.Popen([helper, family] if family else [helper], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    except OSError as e:
        print(json.dumps({"error": str(e)}))
        return
    buf, lines, times = b"", [], []
    fd = p.stdout.fileno()
    most = 2 if family else 1
    while len(lines) < most:
        left = t0 + 5 - time.monotonic()
        if left <= 0 or not select.select([fd], [], [], left)[0]:
            break
        chunk = os.read(fd, 65536)
        if not chunk:
            break
        buf += chunk
        while b"\n" in buf and len(lines) < most:
            line, buf = buf.split(b"\n", 1)
            lines.append(line.decode("utf-8", "replace")[:2000])
            times.append(round(time.monotonic() - t0, 3))
    p.stdin.close()
    try:
        rc, ended = p.wait(timeout=3), True
    except subprocess.TimeoutExpired:
        p.kill()
        rc, ended = p.wait(), False
    err = p.stderr.read().decode("utf-8", "replace")[-600:]
    print(json.dumps({"lines": lines, "times": times, "rc": rc, "ended": ended, "stderr": err}))


if sys.argv[1] == "static":
    static()
else:
    run(sys.argv[2], sys.argv[3])
"""

# What kit-system may link (G9): glibc's libc, libm and loader, the kernel's
# vDSO, and GCC's unwinder (libgcc_s, which Rust's standard library links,
# as the native module does). No libdbus, nothing of PipeWire's.
G9_LINKS = {"linux-vdso.so.1", "libc.so.6", "libm.so.6", "libgcc_s.so.1",
            "ld-linux-x86-64.so.2", "ld-linux-aarch64.so.1"}
G9_TIMES = ("timeToEmpty", "timeToFull", "health", "chargeCycles")


def g9_links(ldd_out):
    """The libraries ldd names (the loader by its file name), or None for a
    reading that is not one: no output, or a library not found."""
    names = []
    for line in ldd_out.splitlines():
        line = line.strip()
        if not line:
            continue
        if "not found" in line:
            return None
        names.append(os.path.basename(line.split()[0]))
    return names or None


def g9_first(lines, family):
    """The helper's protocol line, exactly."""
    try:
        o = json.loads(lines[0]) if lines else None
    except ValueError:
        return False
    # The integer 1 as the helper prints it. Python holds true and 1.0 equal
    # to it: true fails the package's strict comparison, and 1.0 is refused
    # here as a line the helper never writes (the package would take it).
    return (isinstance(o, dict) and set(o) == {"protocol", "family"} and type(o["protocol"]) is int
            and o["protocol"] == 1 and o["family"] == family)


def g9_battery(line):
    """'none' for the no-battery line, 'battery' for a battery's line of the
    right shape, else '' (noService, unknown, or anything malformed)."""
    try:
        o = json.loads(line)
    except (TypeError, ValueError):
        return ""
    if not isinstance(o, dict) or set(o) != {"source", "state", "value"} or o["source"] != "power.battery" \
            or o["state"] != "value" or not isinstance(o["value"], dict):
        return ""
    val = o["value"]
    if set(val) != {"isPresent", "percentage", "state", "warning", *G9_TIMES}:
        return ""

    def num(x):
        return x is None or (isinstance(x, (int, float)) and not isinstance(x, bool) and x > 0)
    if val["isPresent"] is False:
        return "none" if all(val[k] is None for k in ("percentage", "state", "warning", *G9_TIMES)) else ""
    pc = val["percentage"]
    if (val["isPresent"] is True and (pc is None or (isinstance(pc, (int, float)) and not isinstance(pc, bool) and 0 <= pc <= 100))
            and val["state"] in (None, "charging", "discharging", "empty", "full", "notCharging")
            and val["warning"] in (None, "none", "low", "critical", "action")
            and all(num(val[k]) for k in G9_TIMES)):
        return "battery"
    return ""


def g9_sound(line):
    """'noService', 'none' (no default output), 'output' (the default
    output's values, each of its type or null), else ''."""
    try:
        o = json.loads(line)
    except (TypeError, ValueError):
        return ""
    if not isinstance(o, dict) or o.get("source") != "sound.output":
        return ""
    if o == {"source": "sound.output", "state": "noService"}:
        return "noService"
    if set(o) != {"source", "state", "value"} or o["state"] != "value" or not isinstance(o["value"], dict):
        return ""
    val = o["value"]
    if set(val) != {"isPresent", "name", "kind", "number", "volume", "isMuted"}:
        return ""
    if val["isPresent"] is False:
        return "none" if all(val[k] is None for k in ("name", "kind", "number", "volume", "isMuted")) else ""
    vol = val["volume"]
    if (val["isPresent"] is True and all(val[k] is None or isinstance(val[k], str) for k in ("name", "kind"))
            and (val["number"] is None or type(val["number"]) is int and val["number"] >= 0)
            and (vol is None or (isinstance(vol, (int, float)) and not isinstance(vol, bool) and vol >= 0))
            and (val["isMuted"] is None or isinstance(val["isMuted"], bool))):
        return "output"
    return ""

# The design's window radius in points (T450): a framed window's corners,
# which G7 reads from the screen at the second demo window's lower corners.
# Before T450 the compositor's frame used 10, and no picture showed it.
G7_FRAME_RADIUS = 18

# Ours' control socket for the console switch (T443): `return.py frames`:
# the frame log's drawn and flips, or the error, asked with a 5 s limit;
# `return.py picture OUT`: the socket's picture (PNG, RGBA) written to OUT;
# `return.py compare A B RECTS`: the two pictures' mean difference of RGB in
# the rectangles (a JSON list of [x, y, w, h]), and the share of their pixels
# that differ by more than 24 in a channel.
G7_RETURN = """import json, os, socket, struct, sys, zlib
rt = os.environ.get("XDG_RUNTIME_DIR", "")
def ask(cmd, timeout):
    names = sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(timeout)
    s.connect(os.path.join(rt, names[0]))
    s.sendall(json.dumps({"cmd": cmd}).encode() + b"\\n")
    d = b""
    while b"\\n" not in d:
        c = s.recv(65536)
        if not c:
            break
        d += c
    head, _, rest = d.partition(b"\\n")
    r = json.loads(head)
    n = r.get("bytes") if isinstance(r, dict) else None
    while n and len(rest) < n:
        c = s.recv(1 << 20)
        if not c:
            break
        rest += c
    return r, rest
def load(path):
    d = open(path, "rb").read()
    i, idat = 8, b""
    while i < len(d):
        n, t = struct.unpack(">I4s", d[i:i + 8])
        c = d[i + 8:i + 8 + n]
        i += 12 + n
        if t == b"IHDR":
            w, h = struct.unpack(">II", c[:8])
        elif t == b"IDAT":
            idat += c
    raw, bpp = zlib.decompress(idat), 4
    stride, out, prev, o = w * bpp, bytearray(), bytearray(w * bpp), 0
    for _ in range(h):
        f, line = raw[o], bytearray(raw[o + 1:o + 1 + stride])
        o += 1 + stride
        if f == 2:
            line = bytearray((a + b) & 255 for a, b in zip(line, prev))
        elif f in (1, 3, 4):
            for x in range(stride):
                a = line[x - bpp] if x >= bpp else 0
                b = prev[x]
                if f == 1:
                    line[x] = (line[x] + a) & 255
                elif f == 3:
                    line[x] = (line[x] + (a + b) // 2) & 255
                else:
                    c = prev[x - bpp] if x >= bpp else 0
                    pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                    line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        out += line
        prev = line
    return w, h, out
try:
    if sys.argv[1] == "frames":
        r, _ = ask("frames", 5)
        f = r.get("frames", {}) if isinstance(r, dict) else {}
        print(json.dumps({"drawn": f.get("drawn"), "flips": f.get("flips")} if r.get("ok") else {"error": r.get("error")}))
    elif sys.argv[1] == "picture":
        r, png = ask("picture", 20)
        if r.get("ok"):
            open(sys.argv[2], "wb").write(png[:r["bytes"]])
        print(json.dumps({k: r.get(k) for k in ("ok", "width", "height", "bytes", "error")}))
    else:
        (wa, ha, a), (wb, hb, b) = load(sys.argv[2]), load(sys.argv[3])
        tot = n = far = 0
        for x0, y0, rw, rh in json.loads(sys.argv[4]):
            for y in range(y0, min(y0 + rh, ha, hb)):
                for x in range(x0, min(x0 + rw, wa, wb)):
                    i, j = (y * wa + x) * 4, (y * wb + x) * 4
                    ds = [abs(a[i + k] - b[j + k]) for k in range(3)]
                    tot += sum(ds)
                    n += 1
                    far += max(ds) > 24
        print(json.dumps({"size": [wa, ha, wb, hb], "pixels": n, "mean": round(tot / 3 / n, 2) if n else None,
                          "far": round(far / n, 4) if n else None}))
except Exception as e:  # noqa: BLE001
    print(json.dumps({"error": repr(e)[:300]}))
"""

# An app's inspect interface (kit/docs/backend.md, "The inspect interface").
# `spelling.py SOCK marks`: the text fields that hold words marked as
# misspelled; `SOCK node ID`: one node of the tree (role, value, bounds in
# window points); `SOCK window`: what draws the window (drawnOn: on, gpu,
# why; T042). `SOCK rows PREFIX`: the id and name of each node whose id starts so;
# `SOCK states ID`: one node's states ([] when it has none) and value, null when
# there is no such node; `SOCK act ID press|focus`.
G7_SPELLING = """import json, socket, sys
def ask(op):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(sys.argv[1])
    s.sendall(json.dumps(op).encode() + b"\\n")
    d = b""
    while not d.endswith(b"\\n"):
        c = s.recv(65536)
        if not c:
            break
        d += c
    return json.loads(d).get("ok")
out = []
def walk(n, keep):
    if isinstance(n, dict):
        if keep(n):
            out.append({k: n.get(k) for k in ("id", "role", "value", "bounds", "misspelled")})
        for c in n.get("children") or []:
            walk(c, keep)
    elif isinstance(n, list):
        for c in n:
            walk(c, keep)
if sys.argv[2] == "window":
    print(json.dumps((ask({"op": "window"}) or {}).get("drawnOn")))
    sys.exit(0)
if sys.argv[2] == "hide":
    print(json.dumps(ask({"op": "override", "id": sys.argv[3], "style": {"hidden": True}}) is not None))
    sys.exit(0)
if sys.argv[2] == "act":
    print(json.dumps(ask({"op": "act", "id": sys.argv[3], "action": sys.argv[4]}) is not None))
    sys.exit(0)
if sys.argv[2] == "rows":
    def rows(n):
        if isinstance(n, dict):
            if str(n.get("id")).startswith(sys.argv[3]):
                out.append([n.get("id"), n.get("label")])
            rows(n.get("children") or [])
        elif isinstance(n, list):
            for c in n:
                rows(c)
    rows(ask({"op": "tree"}))
    print(json.dumps(out))
    sys.exit(0)
if sys.argv[2] == "states":
    def find(n):
        if isinstance(n, list):
            return next((f for f in map(find, n) if f), None)
        if not isinstance(n, dict):
            return None
        return n if n.get("id") == sys.argv[3] else find(n.get("children") or [])
    n = find(ask({"op": "tree"}))
    print(json.dumps(n and {"states": n.get("states") or [], "value": n.get("value"), "label": n.get("label")}))
    sys.exit(0)
if sys.argv[2] == "node":
    walk(ask({"op": "tree"}), lambda n: n.get("id") == sys.argv[3])
elif sys.argv[2] == "textboxes":
    walk(ask({"op": "tree"}), lambda n: n.get("role") == "textbox")
else:
    walk(ask({"op": "tree"}), lambda n: bool(n.get("misspelled")))
print(json.dumps(out))
"""


def g7_figures(label):
    """(per cent, bytes) in the name of a row of Task Manager's table, None
    where it has none."""
    got = [re.search(rf"([0-9]+(?:\.[0-9]+)?)\s*{unit}", str(label)) for unit in ("%", "MB")]
    return [float(m.group(1)) * scale if m else None for m, scale in zip(got, (1, 1e6))]


def g7_figures_agree(label, cpu, memory):
    """Whether a row's figures are these: per cent of a processor and bytes."""
    got = g7_figures(label)
    return None not in got and abs(got[0] - cpu) <= 8 and abs(got[1] - memory) <= 0.15 * memory


def g7_two_launches(rows, units):
    """Whether `rows`, (id, name) of the rows under an app's row, are two rows of
    two ids, each with a start time (no dash), that match the two `units`, each
    (per cent, bytes), one to one in either order."""
    if len(rows) != 2 or len(units) != 2 or rows[0][0] == rows[1][0] or any("\u2014" in str(n) for _, n in rows):
        return False
    return any(g7_figures_agree(rows[0][1], *a) and g7_figures_agree(rows[1][1], *b)
               for a, b in (units, units[::-1]))


def launcher_steps(state, press, shot, app, name):
    """G7's step on the launcher (T972), its keys pressed on the machine's own
    keyboard. `state` reads os/tests/launcher-guest.py, `press` takes key
    names in order, True down and False up, `shot` takes a picture's name.
    `app`, found by typing `name`, runs with no window. Then the tests' Flatpak
    app, installed for the person and not running (T1284). Returns the checks,
    the evidence, and the times from the key to the panel's first frame."""
    checks, seen = {}, []

    def until(ok, seconds=15):
        end = time.time() + seconds
        while True:
            s = state()
            with contextlib.suppress(KeyError, TypeError):
                if ok(s):
                    return s, True
            if time.time() >= end:
                return s, False
            time.sleep(0.25)

    def ids(s):
        return sorted(w["id"] for w in s.get("windows") or [])

    def keyboard(s):
        return [w["id"] for w in s.get("windows") or [] if w["focused"]]

    def times(s):
        return (s.get("launcher") or {}).get("shown_us") or []

    def strokes(*names):
        press([(n, down) for n in names for down in (True, False)])

    def the_key():
        press([("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False)])

    def is_kept(s):
        """Off the screen, with a picture, and no press waits for it."""
        now = s["launcher"]
        return now["surface"] and now["ready"] and not now["open"] and not now["waits"]

    def note(what, s):
        seen.append(f"{what}: {json.dumps(s)}")

    first, ok = until(is_kept, 60)
    checks["the launcher's panel is kept ready, off the screen, before its key"] = ok
    note("before the key", first)
    if not ok:
        # The key would go to a window, and the name after it.
        return checks, seen, []
    count = len(times(first))

    the_key()
    s, ok = until(lambda s: s["launcher"]["open"] and len(times(s)) == count + 1 and not keyboard(s))
    checks["Command-Space opens the launcher: its picture on the screen, and no window has the keyboard"] = ok
    note("Command-Space", s)
    shot("G7-launcher")
    strokes("esc")
    s, ok = until(lambda s: is_kept(s) and keyboard(s) == keyboard(first))
    checks["Escape closes it: the same windows, and the keyboard where it was"] = ok and ids(s) == ids(first)
    note("Escape", s)

    the_key()
    s, ok = until(lambda s: s["launcher"]["open"] and len(times(s)) == count + 2)
    strokes(*name)
    time.sleep(1)
    shot("G7-launcher-typed")
    strokes("ret")
    s, opened = until(lambda s: is_kept(s) and any(w["app_id"] == app and w["focused"] for w in s["windows"]), 60)
    checks["a name typed and Return: that app's window opens with the keyboard, and the panel is gone"] = ok and opened
    note(f"{name!r} typed and Return", s)

    the_key()
    s2, ok = until(lambda n: n["launcher"]["open"] and len(times(n)) == count + 3 and not keyboard(n))
    the_key()
    s2, closed = until(lambda n: is_kept(n) and keyboard(n) == keyboard(s))
    checks["Command-Space again closes it, with nothing left over"] = ok and closed and ids(s2) == ids(s) and bool(keyboard(s))
    note("Command-Space twice", s2)

    def is_sandboxed(w):
        return (w["sandbox"] or {}).get("app") == "org.rouge.Test.Wayland"

    def started(name, opening):
        """The launcher opened, `name` typed there and Return; the reading in
        which the panel is gone and a new window of the Flatpak app is there."""
        the_key()
        was, ok = until(lambda s: s["launcher"]["open"] and len(times(s)) == count + opening)
        before = set(ids(was))
        strokes(*name)
        time.sleep(1)
        shot(f"G7-launcher-{name}")
        entered = time.time()
        strokes("ret")

        def new(n):
            return [w for w in n.get("windows") or [] if is_sandboxed(w) and w["id"] not in before]
        n, opened = until(lambda n: is_kept(n) and new(n), 60)
        note(f"{name!r} typed and Return, {round(time.time() - entered, 2)} s after that Return", n)
        return n, ok and opened, new, entered

    # An app that does nothing with its token: no window has the keyboard until
    # the compositor's wait for one is over (desktop/compositor/src/opening.rs,
    # OPENING, 5 s); then the window that had it has it again.
    n, opened, new, entered = started("quagga", 4)
    checks["an installed Flatpak app's name typed and Return: a window of that app opens from its sandbox, and the panel is gone"] = opened

    def is_given_back(n):
        had = [w for w in n["windows"] if w["focused"] and w["active"]]
        return len(had) == 1 and had[0]["app_id"] == app and bool(new(n))
    s4, back = until(is_given_back, max(0, entered + 8 - time.time()))
    checks["an app that ignores its token: within 8 s of that Return the window that had the keyboard has it again, and the new one has not"] = opened and back
    note(f"{round(time.time() - entered, 2)} s after that Return", s4)

    # One that presents it, as GTK, Qt and the browsers do: its window has the
    # keyboard as it opens.
    n, opened, new, _ = started("zebra", 5)

    def has_it(n):
        had = [w["id"] for w in n["windows"] if w["focused"] and w["active"]]
        return len(had) == 1 and had == [w["id"] for w in new(n)]
    s5, has = until(lambda n: has_it(n), 1)
    checks["an app that presents its token: its window has the keyboard as it opens"] = opened and has
    note("within 1 s of its window", s5)
    if (s2.get("launcher") or {}).get("open"):
        strokes("esc", "esc")
    return checks, seen, [round(t / 1000) for t in times(s2)[count:]]


# X1 to X3, recorded from G7's machine at the end of G8's second session (task T919): the ID, its
# title and its pass criterion. os/tests/x11-guest.py holds the checks.
X11_TESTS = {
    "X1": ("Two X11 apps at once, each on a server of its own, see neither each other's windows nor keys",
           "Two stand-ins for Flatpak each make a security context and a scope and start their socket. No server before "
           "the first connection; then each has its own Xwayland and satellite and its window is the app's to the "
           "compositor. A key on the machine's keyboard reaches the one in front only, neither server lists the other's "
           "window, a key faked on the one without the keyboard is not on the other; the two share no namespace, and "
           "each program sees no file, process or control group but its own, under no-new-privileges and a filter, "
           "with /run read-only; folders 0700, socket 0600; no abstract socket, no authority file."),
    "X2": ("Ending an app's scope leaves no X server behind",
           "The app's scope ends: its satellite, Xwayland, socket, folder and units are gone within 10 s, none of them "
           "as failed, and the other app's server goes on; after the second, no X process is left. A server killed under "
           "its app is not started again by a new connection, its socket goes and the other app's server is untouched. A "
           "scope that ends before anything connected leaves nothing."),
    "X3": ("Without the app's security context no X server starts",
           "With no app asking there is no process and no socket, and no DISPLAY in the session. Without the context's "
           "socket, or with no scope, the socket does not start; with the session's own socket in its place the check "
           "refuses and no server starts; a start's folder that is there already is left as it is. Each case on its own "
           "instance, what it leaves looked at before the next."),
}


def last_words(v, unit):
    """What a program of the session that ended too early leaves to read (T1583,
    T863). `unit` is its service in the user's manager, or the start of its
    name for one with an instance. Of each such service: its core dumps (when,
    by which signal, as what; their stacks are `crashes`') and the last lines of the processes that dumped;
    then its own lines among the manager's, which say its result and its exit
    status (none of an end means status 0), and those of the session's unit."""
    _, t = v.run("n=0; for u in $(for f in USER_UNIT _SYSTEMD_USER_UNIT COREDUMP_USER_UNIT; do journalctl -q -F $f; done | "
                 f"sort -u | awk -v u='{unit}' 'index($0, u) == 1' | head -4); do n=1; echo \"-- $u\"; "
                 "journalctl -b -q COREDUMP_USER_UNIT=$u --no-pager -o verbose | grep -a -E "
                 "'^[A-Z][a-z]{2} 2|COREDUMP_(PID|SIGNAL_NAME|TIMESTAMP|CMDLINE|INVOCATION_ID)=' | cut -c1-240 | head -60; "
                 "for p in $(journalctl -b -q COREDUMP_USER_UNIT=$u -o cat --output-fields=COREDUMP_PID | head -3); do "
                 "echo \"-- last lines of $p\"; journalctl -b -q _PID=$p --no-pager -o short-precise | tail -15 | cut -c1-300; done; "
                 "echo '-- the unit and the session then'; journalctl -b -q --no-pager -o short-precise USER_UNIT=$u "
                 "+ _SYSTEMD_USER_UNIT=$u + UNIT=rouge-session@s1.service | tail -40 | cut -c1-300; done; "
                 f"[ $n = 1 ] || echo 'the journal has no unit {unit}'", timeout=60)
    return t.strip()


def cores_drive():
    """An empty drive for the cores of a machine's crashed programs: its file
    and QEMU's arguments for it."""
    path = os.path.join(A.work, "cores.raw")
    with open(path, "wb") as f:
        f.truncate(384 << 20)
    return path, ["-drive", f"file={path},format=raw,if=none,id=cores",
                  "-device", "virtio-blk-pci,drive=cores,serial=cores"]


# systemd-coredump may still be at work on the last one.
CORES_WRITTEN = ("for i in $(seq 60); do systemctl list-units -q --plain --state=activating,active "
                 "'systemd-coredump@*' | grep -q . || break; sleep 1; done")


def crashes(v, drive, asked, checks):
    """What the people's programs that crashed in this boot leave (task
    T1888): the text for the report, "none" with no crash, the cores of ours
    in OUT/cores (os/tests/crash-guest.py, which says which), and the check
    that none of ours crashed but those a test `asked` for, by process ID."""
    _, out = v.run(f"{CORES_WRITTEN}; journalctl -b -q -o cat "
                   "--output-fields=COREDUMP_PID MESSAGE_ID=fc2e22bc6ee647b6b90729ab34a250b1 | head -1", timeout=90)
    if not out.strip():
        checks["none of our programs crashed"] = True
        return "none"
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "crash-guest.py"), "/run/crash-guest.py")
    spared = " ".join(sorted(p for p in asked if p and p.isdigit()))
    _, out = v.run(f"python3 -I /run/crash-guest.py /dev/disk/by-id/virtio-cores {spared} 2>&1", timeout=300)
    with contextlib.suppress(tarfile.ReadError), tarfile.open(drive) as tar:
        for m in tar:
            if m.isfile() and re.fullmatch(r"core-\d+\.zst", m.name):
                tar.extract(m, os.path.join(A.out, "cores"), filter="data")
    checks["none of our programs crashed"] = set(re.findall(r"^ours: (\d+)$", out, re.M)) <= asked
    return out


# `scale.py VALUE` asks the compositor for that scale, or "default", as the
# signed-in user (T361).
G7_SCALE = """import json, os, socket, sys
rt = os.environ["XDG_RUNTIME_DIR"]
s = socket.socket(socket.AF_UNIX)
s.settimeout(10)
s.connect(os.path.join(rt, sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))[0]))
value = sys.argv[1] if sys.argv[1] == "default" else float(sys.argv[1])
s.sendall(json.dumps({"cmd": "set_scale", "scale": value}).encode() + b"\\n")
print(s.makefile().readline().strip())
"""


# `lock.py PHASE [PID]`, as the signed-in user: the locked screen on the
# compositor's control socket (T2296). The program that draws it
# (desktop/apps/lock) is told the state and says what it has drawn; `shown` is on
# how many screens it is seen, 0 where the compositor's plain cover is. PHASE
# `up` waits for it, open and drawn; `lock` locks; `ended` kills it (process
# PID) and follows it until the next one is seen; `unlock` opens, which the
# TEST image's session, started open, lets the tool do. Prints one JSON line:
# whether what the phase waits for came, and the answers it saw.
G7_LOCK = """import json, os, signal, socket, sys, time
def ask(cmd):
    rt = os.environ["XDG_RUNTIME_DIR"]
    name = sorted(n for n in os.listdir(rt) if n.startswith("wayland-") and n.endswith(".control"))[0]
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(10)
    s.connect(os.path.join(rt, name))
    s.sendall(json.dumps({"cmd": cmd}).encode() + bytes([10]))
    r = json.loads(s.makefile().readline())
    s.close()
    if r.get("ok") is not True:
        raise RuntimeError(f"{cmd}: {r}")
    return r
def state():
    r = ask("lock_state")
    p = r["program"]
    return {"stage": r["lock"]["stage"], **{k: p[k] for k in ("runs", "shown", "told", "drawn", "late", "aside")}}
seen = []
def until(want, seconds, every=0.2):
    start = time.monotonic()
    while True:
        now = state()
        if not seen or seen[-1][1] != now:
            seen.append((round(time.monotonic() - start, 2), now))
        if want(now):
            return True
        if time.monotonic() - start > seconds:
            return False
        time.sleep(every)
def has_drawn(x):
    return x["runs"] and x["drawn"] is not None and x["drawn"] == x["told"] and x["drawn"] >= 1
ok, error = False, ""
try:
    phase = sys.argv[1]
    if phase == "up":
        ok = until(lambda x: x["stage"] == "open" and has_drawn(x) and x["shown"] == 0, 30)
    elif phase == "lock":
        ask("lock")
        ok = until(lambda x: x["stage"] == "locked" and x["runs"] and x["shown"] == 1, 30)
    elif phase == "ended":
        os.kill(int(sys.argv[2]), signal.SIGKILL)
        # Asked often: the cover is seen only until the next one has drawn.
        cover = until(lambda x: x["stage"] != "locked" or x["shown"] == 0, 30, 0.02)
        again = until(lambda x: x["stage"] != "locked" or x["runs"] and x["shown"] == 1, 60, 0.05)
        ok = cover and again and all(x["stage"] == "locked" for _, x in seen)
    elif phase == "unlock":
        ask("unlock")
        ok = until(lambda x: x["stage"] == "open" and x["shown"] == 0, 30)
except Exception as e:  # noqa: BLE001
    error = f"{type(e).__name__}: {e}"
print(json.dumps({"ok": ok, "error": error, "seen": seen[-12:]}))
"""


def g7_lock(v, mgr, piece, journal, picture, checks, ev):
    """T2296, in the signed-in user's session: the program that draws the
    locked screen. `piece` reads a piece of the shell, `journal` is the
    command that prints the user's journal, `picture` takes the screen's."""
    with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
        t.write(G7_LOCK)
    push_file(v, t.name, "/run/g7/lock.py")
    os.unlink(t.name)
    v.run("chmod 644 /run/g7/lock.py", check=True)

    def phase(*args):
        _, out = v.run(f"{mgr} python3 -I /run/g7/lock.py {' '.join(args)} 2>&1 | tail -1", timeout=150)
        ev.append(f"--- the lock, {args[0]}: {out.strip()[-3000:]}")
        try:
            return json.loads(out.strip().splitlines()[-1])["ok"] is True
        except (ValueError, IndexError, KeyError, TypeError):
            return False

    before = piece("lock")
    checks["the locked screen's program, a piece of the shell"] = (
        bool(before.get("pid")) and before.get("parent_is_ours") == "yes")
    checks["it runs and has drawn, and is not seen while the screen is open"] = phase("up")
    try:
        checks["locked, the screen is drawn by the program"] = phase("lock")
        picture()
        ended = bool(before.get("pid")) and phase("ended", before["pid"])
        after = piece("lock")
        checks["with the program ended the screen stays locked under the cover, then the program draws it again"] = (
            ended and after.get("pid") not in (None, "", before.get("pid")) and after.get("parent_is_ours") == "yes")
    finally:
        checks["unlocked, the screen is open again"] = phase("unlock")
    _, said = v.run(f"{journal} | grep -a -E 'locked screen|shell process .lock.' | cut -c1-300 | tail -12", timeout=60)
    ev.append(f"--- the locked screen's program {before}, then {after}; ours' journal on it\n{said}")


def g7_scale_and_back(windows, scale, checks, ev):
    """T361, on the windows that are up: at 1.5 one that no longer fits is
    fitted, and back at the screen's own scale each is where and as large as it
    was. `windows` lists them and `scale` asks for one."""
    def places():
        return {w["id"]: (w.get("x"), w.get("y"), w.get("width"), w.get("height")) for w in windows() if w.get("mapped")}

    def rest(want=None, seconds=30):
        """The places once two readings are the same, and equal `want` when it is given."""
        end, last = time.time() + seconds, None
        while True:
            time.sleep(2)
            now = places()
            if now and now == last and want in (None, now):
                return now
            last = now
            if time.time() >= end:
                return now

    before = rest()
    rc_up, up = scale("1.5")
    at_15 = rest()
    rc_down, down = scale("default")
    after = rest(before)
    ev.append(f"--- a change of scale to 1.5 and back (T361): before {before}; at 1.5 {at_15} (rc {rc_up}) {up[-300:]}; "
              f"back {after} (rc {rc_down}) {down[-300:]}")
    # Said, not judged: two windows side by side can still overlap by a pixel (T361, its second part).
    ev.append(f"--- places at 1.5 in the screen's pixels: {[(x * 1.5, y * 1.5) for x, y, _, _ in at_15.values() if x is not None]}")
    checks["a change of scale to 1.5 fits a window that no longer fits (T361)"] = (
        rc_up == 0 and '"ok":true' in up.replace(" ", "") and set(at_15) == set(before) and at_15 != before)
    checks["and back at the screen's own scale every window is where and as large as it was (T361)"] = (
        rc_down == 0 and bool(before) and after == before)


def t_play():
    """G7 (task T299): the dev/TEST image's play set (kit/play.bst) and the
    desktop's painter (kit/painter.bst) in a user's session with ours. The
    session opens no window of Tasks or of the demo by itself (T3105), and
    the opener opens one of each; the development strip and the painter are
    pieces of the shell, started by ours; the opener the strip uses opens
    the Messages prototype and GTK's dialog, each as
    app-<id>@<random>.service in app.slice, and Files, the image's app,
    whose start hands its launch to the image's unit (G8, recorded from the
    same machine: Files started at sign-in with no window, and launches
    that reach it, task T519); a window taller than the screen
    is fitted above the strip (the compositor's placement, T120), with a
    shadow (T329); the strip is light beside light windows (T330); a
    misspelled word typed in a text field is marked (T317), and the keys
    typed are read back as its value; a window started with the GPU asked
    for is drawn on a GPU, a software one counting (drawnOn, T042), and
    what the shipped setting draws on is recorded; a double-click on Japanese
    words selects one word, through the system's ICU (T042); a framed
    window's lower corners have the design's radius (T450); the pointer
    shows our resize shape over a window's edge and the arrow over nothing
    (T312); our cursors are installed as the default Xcursor theme and
    named in the session's environment, and ours reads them to recognize a
    program's cursor pictures (T106); the menu bar is a piece of the shell
    along the top, and the session's first windows lie under it (T430); and the two windows the session opens by itself lie above the
    strip once its zone is in (T351: the strip's piece file says it
    reserves space; ours reports the session ready once that space counts
    in the layout, or at its bound, and a window placed before the space
    came is placed again when it does); and after a switch to the text
    console and back, ours answers, draws and flips again, and the screen
    shows the desktop again, not the console (T443; sleep is not covered).
    G9, from the same session (T571): the framework's helper for system
    values, kit-system, beside the native module with no privilege, linking
    glibc only, and answering for power and sound as the user. Then a second
    session of the account, for G8 and what follows. Moving,
    resizing, maximizing and fullscreen are looked at by hand (T299's log),
    not here."""
    import random
    title = "The play set of the dev/TEST image: no window of it opens by itself, and its windows open from the strip's opener, framed by the painter"
    crit = ("Software, typed in the launcher, opens from the image's own installation, shows an app of a fetched catalogue with "
            "its icon read from the screen, and has no right of its own to install (task T2397). "
            "Cosmos, typed in the launcher, opens from the image and loads a page that the test serves: its title on the tab and its "
            "color on the screen; with no network the same app does not get a second page, which it gets with it again (task T2731). "
            "No program of ours (the compositor, the framework's and the apps') crashes in the machine, but those the "
            "tests end themselves (G14's, and at the end Files, whose report must then hold a stack with a frame in node and "
            "one in kit_node_host.node, and whose core is beside the results; os/tests/crash-guest.py). While Files and a GTK window "
            "are up, a change of scale to 1.5 moves or resizes what no longer fits, and back at the screen's own scale every "
            "window is where and as large as it was (T361). The development strip, which the image does not start (T2744), is brought "
            "back by a copy of /usr/share/rouge/dev/dev-strip.shell in /etc/rouge/shell.d, made before the session. "
            "`rouge-session start USER` succeeds; for 30 s after it our control socket, answering, lists no window of com.rougeos.Tasks or "
            "com.rougeos.Demo, and the user's manager has no unit app-<either id>@* (T3105); then, each opened as the user by "
            "/usr/libexec/rouge-dev/rouge-dev-app (tasks, demo), which exits 0, within 120 s the socket lists a window of com.rougeos.Tasks and "
            "one of com.rougeos.Demo, each with its picture and run by an app-<its id>@<hex>.service of the user's manager in app.slice; once ours' journal says the usable area is less than the "
            "whole output at both its top and its bottom (the menu bar's zone and the strip's are in, within 60 s) and the two windows have stayed still for 2 s, both their bottoms are at or above the "
            "strip's top line (read from G7-play.png), the strip's piece declaring that it reserves space (T351). The menu bar "
            "(a part of the desktop's one program, kit-react start --app /usr/lib/rouge/apps/shell, T430, T809) runs as the user, ours' child; in G7-play.png the "
            "column at a quarter of the screen's width is black from the top for 20 to 40 rows (the bar's bottom), and both windows' tops are at "
            "or under that bottom. Exactly one piece of shell.d reserves space along the top (ours' line for each piece's zone, "
            "read with the usable area it leaves), and every piece whose file says `reserves = yes` got its zone. "
            "The development strip (kit-react start --app "
            "/usr/lib/rouge/apps/dev-strip) and the painter (--app /usr/lib/rouge/apps/painter) run as the user, each "
            "ours' child, and ours' journal says it switched to the painter's set. Our cursor theme is there "
            "(/usr/share/icons/rouge, with its default cursor), /usr/share/icons/default/index.theme says Inherits=rouge, and "
            "the user's manager has XCURSOR_THEME=rouge and XCURSOR_SIZE=24, and ours' journal says 'cursor pictures: N frames of M "
            "cursors from /usr/share/icons/rouge' with N and M at least 1 (T106). A Messages window started as the "
            "user asking 980x1400 on the 1280x800 screen is listed within 60 s shorter than 1400, its top at or below "
            "0 and its bottom at or above the strip's top line (read from G7-play.png); with it open, the 8 by 20 pixels "
            "just right of its edge at 40% of its height are darker by at least 4% (mean of RGB, at most 0.96 of its value in G7-before-tall.png, "
            "dumped with Tasks and the demo closed just before the window opened: the same pixels without it), and "
            "ours' journal has no 'could not paint' line. The strip's colour is light (mean of RGB at least 150) and "
            "within 40 of Tasks' sidebar (the same chrome tone) in G7-play.png. Messages started as the user with its "
            "inspect interface and 'the wrnog word' typed on the VM's keyboard, with no press or focus given first (its field "
            "takes the focus as the window appears, T353): within 20 s its tree has a text field whose value reads "
            "'the wrong word' with no misspelled word (a text area corrects a typing slip as its word ends, kit T343); "
            "then ' qzxv end' is typed, and within 20 s one field's misspelled words are exactly ['qzxv'], with en_US, "
            "and its value reads 'the wrong word qzxv end' (what draws it under "
            "the shipped painter setting is recorded). The session's demo is closed and a second demo window opened (DEMO_TAB=text, framed by ours, its inspect interface, and "
            "RUNE_CPU_FIRST=off: the GPU asked for from the first frame, as kit's drawn-on.gpu check does) is listed within "
            "60 s; within 30 s its inspect window request's drawnOn reads gpu or gpu-software with the adapter named (T042); and after a click on its field ja-field (東京 five "
            "times), a double-click on the field's third ideograph and x typed on the VM's keyboard, the field reads 東京 "
            "five times with exactly one 東京 replaced by x, within 10 s (the system's ICU; T042). That window is 1000x680, so its "
            "lower edge lies above the strip: in G7-japanese.png each of its lower corners with no other window within 24 points "
            "reads a radius within 3 of G7_FRAME_RADIUS (18, T450), fitted to how far the outline is cut in its 10 lowest rows. With the pointer moved by the VM's USB tablet, the pixels "
            "that differ around it from a dump with the pointer far away (Tasks closed first, so that the screen has an empty "
            "place) read as the arrow (its hot spot near the top "
            "left) over the empty desktop, and as a resize shape of the edge's direction 2 points outside a framed window's edge "
            "(the band runs 4 outside to 3 inside the visible edge, T448); at the middle of the framed demo's right side, "
            "2 points inside its last pixel reads a resize shape and 5 points outside reads the arrow, "
            "with still no 'could not paint' line. The opener run as the user "
            "(/usr/libexec/rouge-dev/rouge-dev-app files, messages, gtk) exits 0 each time and, within 120 s, the "
            "control socket lists com.rougeos.Files, com.rougeos.prototypes.Messages and a window titled "
            "'A GTK 3 window'; Files is the image's unit app-com.rougeos.Files.service, active in app.slice (its start "
            "from the opener hands the launch to it: G8), the other two run by app-com.rougeos.prototypes.Messages@... and "
            "app-org.gnome.Zenity@... in app.slice. Then chvt 1, 2 s, chvt back to the session's VT, 3 s (T443): ours' control "
            "socket answers frames within 5 s, and 1 s later drawn and flips have both grown since before the switch; its "
            "picture matches the one before in the still areas (16 by 16 cells 40 points clear of every window, and the "
            "strip's row: mean difference of RGB at most 4, at most 2% of the pixels differing by more than 24 in a channel); "
            "QEMU's screendump of the scanout (G7-return.png) matches G7-opened.png in the same areas by the same measure, "
            "with under half of their pixels near black (the console's text screen is); and ours' journal has 'session "
            "taken back' and 'the first frame after the session's return is on the screen', and no 'page flip lost'. A second session of the account then starts: `rouge-session start` "
            "succeeds, and ours and graphical-session.target are active. In that session "
            "the launcher (T972): its panel is kept off the screen with a picture; Command-Space on the VM's keyboard puts it on the "
            "screen (ours counts its first frame) with the keyboard in no window, and Escape takes it away; 'files' typed there "
            "and Return opens a window of Files, which has the keyboard; Command-Space twice opens and closes it, with the same windows "
            "and the keyboard in the same one; 'quagga' typed there and Return opens a window of the tests' Flatpak app, installed for the person "
            "and not running, from its sandbox, by an entry whose client does nothing with its activation token: within 8 s of that Return "
            "the window of Files has the keyboard and is drawn active again, and the new one has not (T455); 'zebra' typed there, the "
            "same app by the entry whose client presents its token (T1397): its new window has the keyboard within 1 s of being there; "
            "with no variable naming Flatpak's folders (XDG_DATA_DIRS, FLATPAK_*) in any of the shell's programs (T1284); "
            "the shell's piece file has a `questions = ` line, for the system's questions (T1734); stop "
            "and sign-out exit 0. Before that sign-out Files is closed, the tests' Flatpak app started and in sight, then Files opened and pressed; after it the person "
            "signs in again and the session is started: within 90 s, with nothing pressed, that app "
            "has one window again and Files one, in front of it and with the keyboard (T1806); then Control with W closes "
            "Files' window (T1796). A sandboxed app is given our emoji font for emoji, at its version; Files on a folder and a GTK window each stand with a line with an emoji and one without, pictured in G7-emoji.png (Files) and, once Files' window is closed, in G7-emoji-gtk.png (the tests' app ended too), to be looked at (T131). "
            "Preview (T2995) is the default for JPEG, PNG and PDF; a picture and a PDF made for the test, opened as Files opens "
            "them, are drawn, and from Preview's sandbox neither can be changed (G7-preview-*.png); pressed, each comes to the front, and the "
            "desktop's menu bar has Preview's name, File and View, each as something that opens, and after its end no longer its name. "
            "Then Settings (T2387), typed in the launcher and later called by its name on the session bus, opens one window "
            "each time, its unit app-com.rougeos.Settings.service active in app.slice and its main process "
            "owning its name: from the launcher with the keyboard, by its name without it, as no press of a person's came with "
            "the call, until its title bar is pressed. It asks for this machine's power readings (kit-system power among the "
            "unit's processes) and Control with W leaves neither window nor process, both times. Task Manager (T853), typed in the launcher, opens one window the same way and leaves neither with Control and W (G7-task-manager.png). A test app of two units, opened in it again, is one row of two processes that opens to two start times, with processor and memory figures that agree with the service manager's for those units (G7-task-manager-two.png). Last, in Settings again, the person changes their own password (T2447, G7-password.png): two new ones that differ and a wrong current one are each told at their field; the right change says so and empties the fields; after a sign-out the old password opens nothing, the recovery key still opens the account, and the new password opens it and the file from before in its folder (G7-password-*.png). G7-settings.png is kept, to be looked at: the machine has no "
            "battery, so its page is titled Power and says 'No battery detected', with no charge level and no made-up "
            "reading. Recorded: the time from that key to the panel's first frame; pictures G7-launcher.png, G7-launcher-typed.png, G7-launcher-quagga.png, G7-launcher-zebra.png, G7-play.png, G7-fitted.png, G7-spelling.png, G7-japanese.png, G7-before-tall.png, G7-cursor-*.png, G7-opened.png and G7-return.png, the journal's 'could not paint' lines, and "
            "ours' lines on the session's pause and return. The locked screen's program (desktop/apps/lock, T2296) is a piece "
            "of the shell, ours' child; on the control socket it runs and has drawn, and is seen on no screen while the "
            "screen is open; after `lock` it is seen on the one screen (G7-locked.png); ended, the screen stays locked "
            "under the cover until the next one is seen; after `unlock` the screen is open")
    # G8, recorded from the same machine and session (task T519, D225,
    # os/docs/apps.md): Files, the first app of ours in the image.
    title8 = "Files, an app of the image: its generated files, its start at sign-in with no window, and launches that reach it"
    crit8 = ("Before the session, as root: the image's own framework command (node /usr/lib/rouge/kit/kit-react.mjs "
             "service-files --installed /usr/lib/rouge/apps/files, run in a folder with that app's package.json and its "
             "installed icon) exits 0 and writes exactly four "
             "files, each byte for byte the installed /usr/share/applications/com.rougeos.Files.desktop, "
             "/usr/share/dbus-1/services/com.rougeos.Files.service, /usr/lib/systemd/user/app-com.rougeos.Files.service "
             "and /usr/share/icons/hicolor/scalable/apps/com.rougeos.Files.svg, "
             "each root's and 644; the unit itself says After= and PartOf= graphical-session.target (T574), with no "
             "drop-in of the image's for it; "
             "graphical-session.target.wants/app-com.rougeos.Files.service links to ../app-com.rougeos.Files.service; "
             "/usr/lib/rouge/system-apps.list (root's, 644) names com.rougeos.Files and nothing else; "
             "desktop-file-validate accepts the desktop entry. After `rouge-session start`, within 60 s: "
             "app-com.rougeos.Files.service is active (running) in app.slice, its control group "
             ".../app.slice/app-com.rougeos.Files.service, not restarted, After= and PartOf= graphical-session.target and "
             "wanted by it; its main process runs kit-react.mjs start --app /usr/lib/rouge/apps/files with --windowless "
             "and owns com.rougeos.Files on the session bus (GetConnectionUnixProcessID), and no window of "
             "com.rougeos.Files is listed (every window reading G8 judges is one the control socket answered with its "
             "list, and a reading of no Files window also lists another window of the session, Tasks or the demo). Later in the session, still the same process and no window: an Activate "
             "(org.freedesktop.Application at /com/rougeos/Files, busctl, as the user) is answered, and within 30 s one "
             "window of com.rougeos.Files is listed while the bus owner and the unit's main process are still that "
             "process, the only one running Files; a second Activate is answered and leaves that one window, the same "
             "process; the strip's opener (rouge-dev-app files, a start that hands its launch to the unit) exits 0 and "
             "leaves the same. Before those launches, as the user: `gio mime inode/directory` exits 0 and prints, as "
             "glib's gio-tool-mime.c does, 'Default application for “inode/directory”: com.rougeos.Files.desktop', then "
             "'Registered applications:' with com.rougeos.Files.desktop among its tab-indented lines, then the "
             "recommended applications' heading (any other text fails); and `gio open /usr`, a folder outside Files' "
             "Home ($HOME/files), is refused by the framework (kit.opensWithin, T630): gio prints that "
             "this app opens only what is in Files and exits 2; read every 2 s for 10 s, "
             "no window of com.rougeos.Files is listed (each a checked reading that lists another window) while the "
             "same single process keeps the unit and the name. "
             "$HOME/apps/com.rougeos.Files/data is then the user's, mode 700. Its window is pressed, so that it has the "
             "keyboard. After `rouge-session stop`, within 15 s no Files process runs and its unit is neither active nor failed. In the next session "
             "(the account's second), once Files' unit is active, running and its main process owns the "
             "name (within 60 s): the window that was open at the first session's end is back within 60 s (T426), the only one of "
             "com.rougeos.Files, with the same row in Files' database and the keyboard; a press on its close button "
             "closes it, its row goes, and the same process goes on. Then a new folder $HOME/files/g8-open-<hex> made as the user; a checked reading lists no "
             "window of com.rougeos.Files; `gio open` of that folder exits 0, and within 30 s one window of "
             "com.rougeos.Files is listed, "
             "with the same main process owning the name, the only one running Files, and its restart count unchanged; "
             "and Files' database ($HOME/apps/com.rougeos.Files/data/windows.sqlite, table open_windows, a copy read with "
             "Node's SQLite as the user) holds exactly one row it did not hold before, whose path is g8-open-<hex>. "
             "The window's title is recorded, not judged. With that window there (T1326), one Open over the bus, by gdbus, "
             "of another new folder of Home and /usr together is answered com.rougeos.Launch.NotInHome, and 10 s later the "
             "same window, process and saved rows (path and selection) are there; an Open of that folder alone then succeeds, "
             "and the same window's row has its path. Temporary folders (T657), in the first session before the "
             "launches: the main process of every active app-*.service of the user (Files', the demo's, a "
             "transient one whose name holds an escaped '-', and one that this one starts with systemd-run) has TMPDIR "
             "$XDG_RUNTIME_DIR/app-tmp/<its own unit's name without .service>, or for Files and the demo, which the image "
             "gives folders of their own, $HOME/apps/<id>/tmp, a directory of the user's, mode 700, and "
             "PrivateTmp=no; the two transient ones stopped, their folders are gone; and in the next session Files' is "
             "there before its unit is stopped and gone after. "
             "The folders of an app of the image (T756), in that second session, by os/tests/app-folders-guest.py: with a "
             "program in node's place, in a home made for it, the launcher gives two apps their own data, cache, tmp and reserved "
             "(700, the user's, cache, tmp and reserved btrfs subvolumes, reserved marked no-copy-on-write), names them in XDG_DATA_HOME, XDG_CACHE_HOME, TMPDIR and ROUGE_RESERVED_DIR, "
             "and the session's values in HOST_XDG_DATA_HOME, HOST_XDG_CACHE_HOME and first in XDG_DATA_DIRS, and starts a "
             "piece of the desktop as before; also for twenty first starts at once, in a restored snapshot, over plain "
             "folders and after a start that was cut off; where a folder cannot be had, or a link is in its place, the app "
             "starts without it, the journal says so, and nothing is followed or deleted; and a font the user added is "
             "found. At the end of that session, with the account filled to its last byte and another program still filling (T2062): "
             "the launcher's reserved folder takes 200 of 200 small changes of a database set up before, in the running "
             "program and after a new start; a snapshot of ~/apps holds nothing of it; an app that never ran starts; the "
             "other folders are unchanged. Then with the apps that run: Files (its unit), the demo (the opener's unit) and Messages (as from a "
             "terminal) have those folders and values; Files started again has the same cache; a snapshot of ~/apps holds "
             "windows.sqlite and nothing of cache, tmp and reserved; what the user's manager runs at the first sign-in after a restart empties tmp and leaves "
             "the cache; and a folder opened by the framework's opener with Files' own variables goes to the program the "
             "user chose for folders, not to Files, which has the session's folders and none of Files', as has a sandboxed "
             "app that it starts. Recorded: the launcher's time with and without the folders. "
             "At the end of that second session (after G10), a cold start: with "
             "KIT_TRACE_LAUNCH=1 set in the user's manager (systemctl --user set-environment, unset after), Files' unit "
             "stopped (within 15 s no owner of the name, no process, inactive), then the session's Activate (busctl as "
             "the user, 30 s timeout), for which the bus starts the unit, exits 0, and within 30 s one window of "
             "com.rougeos.Files is listed, its unit active and a new main process owning the name, the only one running "
             "Files. Recorded, not judged: that start's trace-launch lines from the unit's journal, waited for up to "
             "30 s, first-commit and first-frame with their ms from the launcher's start ('not seen' for a line that "
             "did not come), and the first frame of as many starts more as fit in two minutes, with the median, the worst and each traced step's median, beside as many of the Files that main last published, taking turns on the same machine (os/tests/first-frame-guest.py); a median over 1.10 times main's is written as a finding. "
             "And (T1032, os/tests/follows-session-guest.py), with the compositor's start limit lifted "
             "for this step: the compositor killed four times within a minute, Files stops and is back each time, "
             "by the session's target (its unit counts no restart of its own), and an Activate then opens its window; with "
             "a copy of its unit that lacks After= and PartOf= the session's target, one kill does not read the same; that "
             "kill is made with a window open, and Files, which nothing then stops, ends by itself with status 1 and its "
             "line in the journal, and no Files process of this boot has left a core dump (T1522). "
             "Recorded: the unit's journal, the installed files, the data folder")
    checks8, ev8 = {}, []
    # G9, recorded from the same machine and session (task T571, D228,
    # kit/system.bst): the framework's helper for system values.
    title9 = "The framework's helper for system values (kit-system): installed beside the native module, with no privilege, answering for power and sound"
    crit9 = ("As root: /usr/bin/kit-react sets KIT=<folder> and KIT_ADDON=\"$KIT/<module>\", one line each, and the module "
             "is a file there; <folder>/kit-system is a regular file, root's (0:0), mode exactly 0755 (so neither setuid nor "
             "setgid), with no security.capability attribute (reading it gives ENODATA) and nothing from `getcap` for it, "
             "where the same getcap call prints /usr/bin/newuidmap's cap_setuid (so that its answer is a reading); `ldd` "
             "exits 0 and names only linux-vdso.so.1, libc.so.6, libm.so.6, libgcc_s.so.1 and the loader, libc.so.6 among "
             "them, none not found; <folder>/rouge-menus is a regular file, root's, mode exactly 0755, with no security.capability "
             "attribute; /usr/bin/pw-dump and /usr/bin/wpctl are executable files. After `rouge-session start`, "
             "as the signed-in user, with its input held open: `kit-system power` prints {\"protocol\":1,\"family\":\"power\"} "
             "and then, within 1 s of its start, the no-battery line (source power.battery, state value, isPresent false, "
             "percentage, state, warning, timeToEmpty, timeToFull, health and chargeCycles null, and no other key: the VM has no "
             "battery, and upower.service runs); `kit-system sound` prints {\"protocol\":1,\"family\":\"sound\"} and then, "
             "within 1 s, either {\"source\":\"sound.output\",\"state\":\"noService\"} or a value with exactly isPresent, "
             "name, kind, number, volume and isMuted (false and five nulls, or true with a string or null for the first two, a whole "
             "number or null, a number of at least 0 or null, and a boolean or null); a line of another shape, unknown, or no line fails. Each helper ends with exit "
             "status 0 within 3 s of its input being closed; so does <folder>/rouge-menus, started the same way, whose first "
             "line is {\"family\":\"menus\",\"protocol\":1}. Recorded: the lines, their times, the helpers' standard error, "
             "the binary's size, and the state of upower.service and the user's pipewire and wireplumber units")
    checks9, ev9 = {}, []
    # G10, recorded from the same machine, in G8's second session (task T591,
    # kit T584): a sandboxed app's launch to Files is refused, running or not.
    title10 = "A sandboxed app's launch to an app of ours is refused, whether the app runs or the bus starts it"
    crit10 = ("In the second session, before it, as root: the tests' Flatpak repository (flatpak-repo.sh, with its Wayland "
              "app) is made and org.rouge.Test.Wayland installed for the user, and for this run only a grant file "
              "/var/lib/rouge/flatpak/grants/org.rouge.Test.Wayland (root's, 644: 'rouge-flatpak-grant 1', 'talk "
              "com.rougeos.Files') lets the image's permission ceiling pass the talk that `flatpak run "
              "--talk-name=com.rougeos.Files` asks; the file is removed at the end. Files running (started at sign-in, its "
              "main process owning com.rougeos.Files, no window of it in a checked reading of the control socket): inside "
              "the sandbox (flatpak run --command=bash, through a service of the user's manager), its /.flatpak-info's "
              "session bus policy names com.rougeos.Files=talk, and `gdbus call` of "
              "org.freedesktop.Application.Activate on com.rougeos.Files at /com/rougeos/Files with an empty a{sv} exits "
              "1 with exactly one error line, 'Error: GDBus.Error:com.rougeos.Launch.Sandboxed: a sandboxed app cannot "
              "launch another app this way; it opens files through the portal'; then, read every 2 s for 10 s, each a "
              "checked reading, no window of com.rougeos.Files, and the same main process owning the name, the only one "
              "running Files, its restart count unchanged. Files not running (its unit stopped as the user, then within "
              "15 s no owner of the name and no process): the same call, the same exit and error line; within 10 s the "
              "unit is active and a new main process owns the name (the bus started it for that call); read every 2 s "
              "for 10 s, no window of com.rougeos.Files. Then, 75 s after that refusal, the session's own Activate "
              "(busctl as the user, as G8) exits 0 with an empty reply, and within 30 s one window of com.rougeos.Files "
              "is listed and the unit's main process owns the name. Recorded, not judged: the unit's state at 15 s "
              "and 75 s after the refusal (the framework ends a bus start whose calls were all refused after 60 s "
              "with none taken), Files' journal lines of the refusals, and every reading")
    checks10, ev10 = {}, []
    # G11, recorded from the same machine, in G7's first session (task T675,
    # os/docs/picture-helper.md): os/tests/picture-guest.py holds the checks.
    title11 = "A picture decoded with the picture helper: the right pixels, from a decoder that reaches nothing of the user's"
    crit11 = ("os/tests/picture-guest.py, as root in the signed-in user's session, runs /usr/libexec/rouge/picture-helper as that user. "
              "Pictures: a JPEG (also smaller, filling a square, from a camera on its side, and in CMYK), a PNG, an AVIF in Display P3, a WebP, a GIF, "
              "a JPEG XL, a BMP, a TIFF, an SVG, two pages of a PDF and one whose title is longer than 64 KiB give exactly the line, the size and the number of bytes asked for, with the colors of their four "
              "quarters within 6 of 255; --facts gives the facts alone; a page that is not there (of a PDF, a JPEG and a PNG), a file that is no picture, a kind left out of --kinds, "
              "a source over --max-source, a JPEG, a PNG and a PDF cut short, a PDF with a password, a pipe and a file open for writing each give their own error, exit "
              "status 1 and no pixels. Limits of the caller's that are lower than the helper's own are no fault. Confinement: a probe mounted over the JPEG decoder, over the picture library's loader and over pdftoppm "
              "reaches none of a file of the user's, the home folder, the session bus, the system bus, a TCP port of the machine, a file to write in the user's "
              "runtime folder, one in memory (/dev/shm or /), other processes and the user's environment, and the last two places can start no process and name none to change its limits; the same probe run plainly by "
              "the user reaches all of them. The JPEG decoder, stopped before it reads the file, has Seccomp 2, NoNewPrivs 1 and 1 GiB of address space. "
              "In the loader's place 64 threads with memory of their own leave 700 MiB of that, and it is told of four processors, whatever the machine has. "
              "A decoder that answers a size that was not asked for, a wrong count of pages, a page missing that is there, or a word that is not a decoder's gives failed. "
              "With --in-flatpak, in a sandbox like Flatpak's, a JPEG, a PNG and an SVG give a picture; in the same with Landlock's first call refused, and outside of "
              "any, cannotConfine and no pixels. "
              "A PDF's decoder finds an ordinary file as /document, which it cannot write to, and nothing of its own name or folder; a sealed memory file, "
              "a file with no name left and one that cannot be mounted come as a stream; a file changed for another at its path after the caller opened it is "
              "not read. --sizes gives the size of each page as it is seen, the first 10,000 of 12,000, in page order, and its errors, outOfTime and no list when stopped by --max-seconds; a decoder of sizes that lies is not believed. "
              "A page of a PDF of 500 MB takes at most 0.35 s and 64 MiB more than one of 10 MB; a reading of it canceled leaves no process; a file cut to 1,000 "
              "bytes while it is read ends in a picture or damaged or failed. "
              "In a unit of the user's manager the helper gives a picture; in one with RestrictNamespaces=yes it gives cannotConfine and no pixels "
              "for a JPEG, a PNG and a PDF. Ends: a decoder that never ends is stopped by --max-seconds 1 (outOfTime, in under 3 s), and within 1 s of that, "
              "of its reader closing the output while it decodes or after ten bytes of a 16 MB answer, and of its caller being killed (each with a pipe and with a "
              "pair of sockets), no process of the request is left; a file the caller had open is closed in the helper. The programs are root's, mode 0755, and the helper links glibc and libgcc_s only")
    # G12, recorded from the same machine, in G8's second session (T657).
    title12 = "What an app of the image starts: a Flatpak app with its permissions, a file handed to it, a viewer and an editor, Podman"
    crit12 = ("In the second session, from a unit with an app's name (app-org.example.opener@1.service in app.slice, so with "
              "the image's drop-in for apps): `flatpak run` starts the tests' app in a scope of its own, holding the Wayland "
              "socket its manifest asks for, with no word of the permission ceiling granting nothing; a file in the "
              "unit's TMPDIR handed to it (--file-forwarding) arrives as a path of the document portal and is read; the "
              "example service answers the unit as the user's own (class user); `podman unshare` shows two lines in "
              "uid_map, the person's id and their range, from the unit, which is the first in the session to call "
              "Podman, and then from an ordinary unit. Then, from a second such unit (os/tests/open-read-only-guest.py), the "
              "framework's opener, as Files calls it, gives a fresh file each to two tests' apps that ask for no folder and "
              "differ only in the tag opens-read-only (D239): the one with the tag reads its file and cannot write, shorten, "
              "replace or remove it, the one without saves it, and neither reads the file beside it. The same holds when "
              "`gio launch` runs the desktop entry that Flatpak exports, as `gio open` does, and for a file that the "
              "tagged app was let write before; judged from the apps' words and from the files in the person's folder")
    checks11, ev11 = {}, []
    # G13, recorded from the same machine and session (task T896).
    title13 = "The keyboard's light has one writer: UPower's own setter is refused, and the login service's works"
    crit13 = ("Each call is made on the system bus. UPower's SetBrightness (org.freedesktop.UPower.KbdBacklight) is refused by "
              "the bus ('Access denied') for the signed-in person at the screen, by its name and by its connection's own "
              "number, and for another account; reading the highest level still answers. The login service's SetBrightness "
              "on the person's session, called by them, turns a light of the seat on (the VM's keyboard has no light of its "
              "own to set, so it is the caps lock's), and is refused to another account")
    checks13, ev13 = {}, []
    checks12, ev12 = {}, []
    # G14, recorded from the same machine, in G8's second session (task T882,
    # os/services/now-playing): os/tests/now-playing-guest.py holds the checks.
    title14 = "The picture of the song that plays: from a sandboxed app's own files or its web address, never the person's, and no run past its limits"
    crit14 = ("os/tests/now-playing-guest.py, as root in the signed-in user's second session, with two made-up players on the session bus: one in a "
              "unit with an app's name, outside a sandbox, and one inside the tests' Flatpak app (this machine's Python, lent to it read-only by a grant "
              "for this run). Installed: the program root's, 0755, no capability, linked to glibc and libgcc_s only; the socket listening since the "
              "manager's start, the user's, 0600 in a folder of 0700. A program of the user's reaches it; the sandboxed app, "
              "also when it asks for its folder, reaches it at no path, while it reaches the bus. Pictures (128 by 128, the colors of the four quarters "
              "within 8 of 255): both players' inside their message; a song with artists, an album and an address; the sandboxed one's file in its /tmp, its data folder, its cache, its TMPDIR and its runtime folder. "
              "`none`: a file of the user's named by either player, a link to it in the app's data folder and in its runtime folder, a file in /tmp of the player outside; the sandboxed app's naming a file in the person's /tmp and in another app's. "
              "A web address, with a server and a name server of the test's in a network namespace, on addresses that read as public, "
              "behind a default route of the test's, and an authority added to the machine's trust for the time: `none` while the "
              "authority is unknown, the server seeing a connection and no request; then a sandboxed app with the network gets the "
              "picture, its name asked by way of systemd-resolved, its request naming the path and the host and nothing else but "
              "Accept. `none`, with nobody come to the server, which the test then reaches: a name that only /etc/hosts has (which "
              "resolved answers to others), a program outside every sandbox and an app without the network (no lookup either), "
              "http, http: and https: addresses of this machine by number and by name, an address of this machine, a private one "
              "and one of the local network that read as public or not (looked up, then refused). The web client, held while its "
              "server is slow: its own system-call filter beside the unit's, one thread, no new privileges, no capability, no "
              "core, no environment, / for its folder; a run that fetched has no line in the journal; a SIGABRT of the client "
              "gives `none` and no line, one of the run closes the connection; after both no core is kept and the crash handler, "
              "which wrote an entry for a program of the test's aborted then, has none of them. No line of the journal names a "
              "web address a player said. `changed`: a request for a song that is over. The framework's helper, "
              "watching player.artwork, gives the sandboxed app's picture. Limits: pictures of 4,096 by 4,096 are shown, with a fifth of the "
              "unit's memory and half of its tasks to spare; a loader that takes all the memory is slowed down until its time is over, the answer is `none` and the kernel has no line of it; a player's very "
              "large answer is refused (`none`, nothing ended by the kernel) or ends the run with no answer, and either way the bus stays the same process; an answer over the bus's 16 MiB gives `none`, closes only its player's connection and leaves the first player its picture; a JPEG decoder "
              "that never ends gives `none` in under 5 s; a run stopped by a signal is ended by the manager after 6 s; after each no process and no unit "
              "is left. A crash of the program, with no process of the run allowed a core file: the connection closes, no file is kept, and the base's handler, which hears a control, has no entry of the run. "
              "60 songs one after the other, as fast as they go and every second one left early: none is refused, and the 30 that were waited for all have their picture. The program itself has the unit's system-call filter, the manager's own namespaces, and no way to new privileges. A third connection at "
              "once is closed, and one that asks nothing after a second. 300 connections at once leave the socket listening and a picture is given "
              "within 30 s, where a socket with systemd's own limits is broken by them. The journal has no title, address or path of all this, and no line for any run, "
              "one that failed, ran out of time or was killed included, nor for a refused connection")
    checks14, ev14 = {}, []
    # G15, recorded from the same machine, at the end of G8's second session
    # (tasks T899, T1620, os/docs/power-modes.md): os/tests/power-modes-guest.py holds
    # the checks.
    title15 = "The person in front changes the power mode, nobody else does, and a machine with no modes says so at once"
    crit15 = ("os/tests/power-modes-guest.py, as root in the signed-in user's second session. The unit is wanted at every start and ordered "
              "before systemd-user-sessions.service. With its conditions met by nothing it does not run, and a question to "
              "org.freedesktop.UPower.PowerProfiles fails in under 2 s with ServiceUnknown. With an Intel processor's files made in memory "
              "(the test's drop-in binds made-up folders over the processors', /sys/class and /sys/firmware, the last two read-only; a virtual machine has none to drive), five "
              "starts are each followed by a first question that reads power-saver, balanced and performance. A program of the user's manager sets "
              "performance and power-saver, and the processor's file reads performance and power; another account is refused by polkit and the file "
              "stays, and root is not refused; the same user's program is refused while their session is in the background (chvt 1), and not once it "
              "is back. In the tests' Flatpak app, also started with --system-talk-name, the same call finds no bus to connect to and the file stays; "
              "outside it works. BatteryAware reads true and neither the person in front nor root can set it. HoldProfile, ReleaseProfile and "
              "SetActionEnabled are refused by the bus to root; the name from before 2024 is not there. With a battery and an "
              "unplugged charger made up, a reload of the unit writes balance_power, and plugged in again balance_performance; a reload with nothing changed writes nothing. A second "
              "processor that is gone is passed over, and takes the mode when it is back and the unit is reloaded. A restart of the service, and a kill, "
              "keep the mode. A change of the mode is signalled once. Asked to stop, it ends at once. A platform profile with low-power and balanced alone, "
              "as a read-only device behind a link under /sys/class that only the unit's own line opens, gives those two modes, "
              "power-saver writes low-power and performance is refused. With a stand-in that never takes the name and ignores the order to end, "
              "systemd-user-sessions.service, started after it, is up in 4 to 6 s. Recorded: the unit's state and "
              "the modes of the machine as it started")
    checks15, ev15 = {}, []
    checks_x, ev_x = {i: {} for i in X11_TESTS}, {i: [] for i in X11_TESTS}
    # G17, recorded from the same machine, just before G15 in G8's second
    # session (task T601, os/services/power/README.md): os/tests/power-guest.py
    # holds the checks for rouge-power (com.rougeos.Power).
    title17 = "rouge-power starts from shell.d, serves only the signed-in user, and rejects a second instance"
    crit17 = ("os/tests/power-guest.py, as root in the signed-in user's second session. rouge-power is started by rouge-compositor from "
              "/usr/share/rouge/shell.d/rouge-power.shell (root's, 644) and stays up with no backlight. Its Varlink socket is 0600 inside a "
              "0700 folder owned by the user. A program of the user's manager gets GetState; nobody is refused by permissions and root "
              "(bypassing permissions) is refused with com.rougeos.Power.NotAllowed. A second start of rouge-power exits non-zero by itself "
              "reporting the held lock ('another rouge-power instance already holds') without disturbing the running socket or PID.")
    checks17, ev17 = {}, []
    # G18, recorded from the same machine, in G8's second session (T1119,
    # desktop/portal/docs/screen-on.md): os/tests/awake-guest.py holds the checks.
    title18 = ("A sandboxed app keeps the screen on through the portal, not by the older name: the shell is told which app, while "
               "it runs with a window seen")
    crit18 = ("os/tests/awake-guest.py, as root in the signed-in user's second session. A piece of the shell, the test's own in "
              "/etc/rouge/shell.d (`awake = yes`), writes down what the compositor tells it. With a window of the tests' Flatpak app that "
              "asks for nothing, no app keeps the screen on. The app then calls org.freedesktop.portal.Inhibit with the flag idle "
              "from inside its sandbox and holds its connection: the portal takes it, and within 20 s the piece is told that app alone, by its sandbox's id, not "
              "stopped. After `flatpak kill` the list is empty within 20 s. Asked again with no window, the request is taken and "
              "the list stays empty. A program of the user's takes the older name, org.freedesktop.ScreenSaver: the app, started with "
              "--talk-name for it, is told that nobody has it (D451), and is told the truth once a grant file gives it the name")
    checks18, ev18 = {}, []
    checks46, ev46 = {}, []  # G46 (integrity_links.py)
    # G19, recorded from the same machine, in G8's second session (T426):
    # os/tests/compositor-guest.py holds the checks.
    title19 = "Our compositor offers every app its windows' session, and keeps their places in a folder of the person's own"
    crit19 = ("os/tests/compositor-guest.py, as root in the signed-in user's second session. The compositor's state folder "
              "~/config/xdg/state/rouge-compositor is a folder, the person's, mode 0700, and its unit sets none for it. A program of "
              "the user's manager and the tests' Flatpak app are each offered xdg_session_manager_v1 version 1, neither is offered "
              "zwlr_layer_shell_v1, and only the program is offered zxdg_importer_v2 (the control that the sandbox is known). A "
              "window that the program names and shows has its place in windows.json (mode 0600) within 20 s, which holds ids, "
              "names and numbers and not the window's title (its second version, T426: the setting, the open windows of apps and the "
              "places, with no other field), and beside it is guard.json alone (mode 0600), which holds two marks and times")
    checks19, ev19 = {}, []
    # G21, after it (T611, T699): os/tests/offered-guest.py holds the checks.
    title21 = "What our compositor offers a program and a sandboxed app is the list in the repository"
    crit21 = ("os/tests/offered-guest.py, as root in the signed-in user's second session, against os/tests/offered-globals. A "
              "program of the user's manager finds the list's names for programs and the tests' Flatpak app the list's names "
              "for apps: none more, none missing but those marked optional, none at a higher version. "
              "wp_security_context_manager_v1 is offered. The control socket gives a window of the app's, and one of a "
              "sub-sandbox the portal makes for it (--sandbox, with the display), as org.flatpak's with the app's id, the two "
              "instances different; the sub-sandbox finds the app's names. An override and `flatpak run --socket=` of "
              "inherit-wayland-socket give the app neither WAYLAND_SOCKET nor the descriptor it names, while another "
              "descriptor left open for the start is seen inside")
    checks21, ev21 = {}, []
    # G22 (T1692): os/tests/unit-locks-guest.py holds the check.
    title22 = "Our services, and the network's two, run with the locks that their unit files ask for"
    crit22 = ("os/tests/unit-locks-guest.py, as root in the signed-in user's second session, over our running services "
              "(rouge-*), the system's and the person's, and over NetworkManager and wpa_supplicant, which must be running: what `systemctl show` says the unit asks for (mounts, namespaces, "
              "no-new-privileges, capabilities, that there is a system call filter) is what the main process has. A "
              "difference fails, but for the units of os/tools/run-not-yet, and so does a line of that list that is no "
              "longer needed, and a look at fewer than nine in ten of those that have a process. Names units and locks only")
    checks22, ev22 = {}, []
    title34 = "The image's apps are there, sandboxed, and stored once"
    crit34 = ("In the signed-in user's session: `flatpak list` names com.rougeos.TestSample in the installation \"rouge\", the "
              "image's own (task T515); `flatpak info` finds it there and says its permissions; the apps service gives Cosmos and Software by those names (T2851); the user cannot remove it; the Platform's C library there and /usr's are one file "
              "(one inode), and every file of the installation reads, so composefs accepts it; `flatpak run` opens the "
              "app's window; inside it no font cache was built; its name typed in the launcher opens it again (G7-launcher-sample.png, for its icon). Recorded: how many of the installation's files and bytes "
              "are hard links. The step at sign-in (D403), with small stand-ins as an account's copies: an older copy goes, the image's runs and the data and permissions stay; a newer one and one of unknown age stay; "
              "with none nothing is started; it goes while the app is open; a held lock does not hold the sign-in; ten copies, both times said.")
    checks34, ev34 = {}, []
    # G16, recorded from the same machine and session (task T897).
    title16 = "Only the system changes the networks, and only the system hears of them"
    crit16 = ("Root saves a Wi-Fi network for the whole computer, with a virtual radio there. The person at the screen, and an "
              "administrator whose right password is typed at every question (polkit's own agent beside each request; a right "
              "of another program shows that it is asked and, for the administrator, given), ask NetworkManager for its state, "
              "the saved password, the radio's switch, a scan and the network's removal, and wpa_supplicant for its state: the "
              "bus refuses each at once, with no question. So does polkit each of NetworkManager's rights. The person listens "
              "for 5 s while root turns the radio off and on, and hears nothing; root hears it. The network's file is closed to "
              "both. Root is given all that they asked for. A sandboxed app that asks the portal hears that the computer is "
              "online, as there is a way out by the cable")
    checks16, ev16 = {}, []
    files_unit = "app-com.rougeos.Files.service"
    # Every process running Files, the start a launcher makes included
    # (rouge-dev-app's ends with the folder): pgrep's extended pattern.
    files_proc = "kit-react[.]mjs start --app /usr/lib/rouge/apps/files( |$)"
    u = "s1"
    pw = f"{u}-{random.getrandbits(32):08x}"
    password = pw  # `pw` is a picture's width further down
    ours = "/usr/libexec/rouge-compositor"
    opener = "/usr/libexec/rouge-dev/rouge-dev-app"
    tmp7 = tempfile.mkdtemp(prefix="g7-")
    qsock = os.path.join(tmp7, "qmp.sock")
    # Files and its framework as main last published them, on a disk of their
    # own, for G8's comparison. Without them G8 says so and starts ours alone.
    main_tar, main_disk = os.path.join(tmp7, "main.tar"), []
    try:
        main_was = published_desktop.fetch("arm64" if os.uname().machine in ("arm64", "aarch64") else "amd64", main_tar)
        main_disk = ["-drive", f"file={main_tar},format=raw,if=none,id=mainfiles,readonly=on",
                     "-device", "virtio-blk-pci,drive=mainfiles,serial=mainfiles"]
    except Exception as e:  # noqa: BLE001 - the registry's trouble is not the image's
        main_was = f"not fetched: {type(e).__name__}: {e}"
    d = overlay("G7")
    cores, cores_args = cores_drive()
    asked_to_crash = set()      # by process ID: G14's artwork program and, last, Files, both with SIGABRT
    v = vm(d, "G7", extra_args=[*cores_args, "-vga", "none", "-device", "virtio-vga,xres=1280,yres=800",
                                "-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet",
                                "-qmp", f"unix:{qsock},server=on,wait=off", *main_disk])
    ev, checks = [], {}
    uid = mgr = ""

    def rcrun(cmd, timeout=300, lines=8):
        _, out = v.run(f"{{ {cmd} ; }} > /run/g7/out 2>&1; echo rc=$?; cut -c1-300 /run/g7/out | tail -{lines}",
                       timeout=timeout)
        m = re.search(r"^rc=(\d+)$", out, re.M)
        return (int(m.group(1)) if m else -1), out

    def windows():
        _, out = v.run(f"{mgr} python3 /run/g7/windows.py 2>&1 | tail -1", timeout=60)
        try:
            return json.loads(out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return []

    def windows_checked():
        """G8: (ok, windows, error): ok only when the control socket answered
        with its list, so that no window is never read from a failed reading."""
        _, out = v.run(f"{mgr} python3 /run/g7/windows.py checked 2>&1 | tail -1", timeout=60)
        try:
            r = json.loads(out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return False, [], f"no reading: {out.strip()[-200:]}"
        if not isinstance(r, dict) or not isinstance(r.get("windows"), list):
            return False, [], f"no reading: {out.strip()[-200:]}"
        return r.get("ok") is True, r["windows"], r.get("error", "")

    def wait_windows(want, seconds=120):
        """Until every predicate in `want` (name -> test of a window) has a window."""
        end, ws = time.time() + seconds, []
        while time.time() < end:
            ws = windows()
            if all(any(t(w) for w in ws) for t in want.values()):
                break
            time.sleep(3)
        return {n: any(t(w) for w in ws) for n, t in want.items()}, ws

    def unit_of(appid):
        """The user's app-<appid>@*.service units: their names, states and slices."""
        _, out = v.run(f"for n in $({mgr} systemctl --user list-units --plain --no-legend 'app-{appid}@*.service' | "
                       f"awk '{{print $1}}'); do echo \"$n $({mgr} systemctl --user show -P ActiveState $n) "
                       f"$({mgr} systemctl --user show -P Slice $n)\"; done", timeout=60)
        return [line.split() for line in out.splitlines() if line.startswith(f"app-{appid}@")]

    def unit_ok(appid):
        us = unit_of(appid)
        return bool(us) and all(len(x) == 3 and re.fullmatch(rf"app-{re.escape(appid)}@[0-9a-f]+\.service", x[0])
                                and x[1] == "active" and x[2] == "app.slice" for x in us)

    def piece(app):
        """A piece of the shell from /usr/lib/rouge/apps/APP: its process, and whether ours is its parent."""
        _, out = v.run(
            f"pid=$(pgrep -u {uid} -f 'kit-react.mjs start --app /usr/lib/rouge/apps/{app} ' | head -1); echo pid=$pid; "
            f"[ -n \"$pid\" ] && echo parent_is_ours=$([ \"$(awk '/^PPid:/ {{print $2}}' /proc/$pid/status)\" = "
            f"\"$(pgrep -u {uid} -f '^{ours}' | head -1)\" ] && echo yes || echo no)")
        return dict(re.findall(r"^(\w+)=(.*)$", out, re.M))

    def files_state():
        """G8: Files' unit, as the user's manager shows it; the process
        that owns com.rougeos.Files on the session bus; the processes
        running Files; and its windows' ids."""
        _, out = v.run(
            f"{mgr} systemctl --user show -p ActiveState -p SubState -p Result -p Slice -p MainPID -p NRestarts "
            f"-p ControlGroup -p After -p PartOf -p WantedBy {files_unit} 2>&1 | cut -c1-400; "
            f"echo owner=$({mgr} busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus "
            f"GetConnectionUnixProcessID s com.rougeos.Files 2>&1 | cut -c1-200); "
            f"echo procs=$(pgrep -u {uid} -f '{files_proc}' | tr '\\n' ' '); "
            f"p=$({mgr} systemctl --user show -P MainPID {files_unit}); "
            f"[ \"${{p:-0}}\" != 0 ] && echo cmdline=$(tr '\\0' ' ' < /proc/$p/cmdline | cut -c1-300)", timeout=60)
        s = dict(re.findall(r"^(\w+)=(.*)$", out, re.M))
        m = re.fullmatch(r"u (\d+)", s.get("owner", "").strip())
        s["owner_pid"] = m.group(1) if m else ""
        # Files' windows, from a reading known to have succeeded
        # (windows_ok), with the other windows it lists as an anchor: a
        # reading that shows the session's other windows and none of Files.
        ok, ws, err = windows_checked()
        s["windows_ok"], s["windows_error"] = ok, err
        s["windows"] = [w.get("id") for w in ws if w.get("app_id") == "com.rougeos.Files"]
        s["others"] = sorted({w.get("app_id") for w in ws if w.get("app_id") != "com.rougeos.Files"})
        return s

    def files_no_window(s):
        """No window of Files, read from a reading that succeeded and lists
        another window of the session (Tasks or the demo, open then)."""
        return s.get("windows_ok") is True and s["windows"] == [] and bool(s["others"])

    def files_one_process(s, pid):
        """The unit's main process is `pid`, owns the name, and is the only
        process running Files; the unit was not restarted."""
        return (bool(pid) and s.get("ActiveState") == "active" and s.get("MainPID") == pid
                and s.get("owner_pid") == pid and s.get("procs", "").split() == [pid] and s.get("NRestarts") == "0")

    try:
        v.start()
        v.login(300)
        rc, out = v.run(f"command -v rouge-session && ls -l {ours} {opener} /usr/lib/rouge/dev/apps.list "
                        f"/usr/share/rouge/dev/dev-strip.shell /usr/share/rouge/shell.d/painter.shell")
        if rc != 0:
            v.poweroff()
            record("G7", title, crit, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G8", title8, crit8, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G9", title9, crit9, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G10", title10, crit10, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G11", title11, crit11, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G12", title12, crit12, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G13", title13, crit13, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G14", title14, crit14, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G15", title15, crit15, False, f"the TEST image lacks the play set or the painter:\n{out}")
            for i, (title_x, crit_x) in X11_TESTS.items():
                record(i, title_x, crit_x, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G17", title17, crit17, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G18", title18, crit18, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G46", title46, crit46, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G19", title19, crit19, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G21", title21, crit21, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G22", title22, crit22, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G34", title34, crit34, False, f"the TEST image lacks the play set or the painter:\n{out}")
            record("G16", title16, crit16, False, f"the TEST image lacks the play set or the painter:\n{out}")
            return
        v.run("mkdir -p /run/g7 && chmod 755 /run/g7", check=True)
        # A core is written unpacked before it is read and compressed, and /var here is a small one in memory:
        # a folder of the disk takes its place, before there is a session (T1888). In
        # the homes' subvolume: /home itself is 1 MiB of memory.
        _, o = v.run("install -d -m 755 /var/lib/rouge/homes/.test-cores && mount --bind /var/lib/rouge/homes/.test-cores /var/lib/systemd/coredump && "
                     "echo free=$(df -BM --output=avail /var/lib/systemd/coredump | tail -1 | tr -dc 0-9)", check=True)
        checks["cores are written to the disk, with 2 GB free"] = int(vmtest.Facts(o).get("free")) >= 2048
        ev.append(f"--- MiB free where cores are written: {vmtest.Facts(o).get('free')}")

        # G8: Files' installed files, before the session (as root).
        with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
            t.write(G8_FILES_STATIC)
        push_file(v, t.name, "/run/g7/files-static.sh")
        os.unlink(t.name)
        _, st = v.run("bash /run/g7/files-static.sh 2>&1", timeout=120)
        head = st.partition("--- ")[0]
        fs = dict(re.findall(r"^(\w+)=(.*)$", head, re.M))
        id8, unit8 = "com.rougeos.Files", files_unit
        checks8["the generated files are the installed ones, root's and 644"] = (
            fs.get("generated") == "0"
            and fs.get("generated_files", "").split() == sorted([f"./applications/{id8}.desktop",
                                                                 f"./dbus-1/services/{id8}.service",
                                                                 f"./icons/hicolor/scalable/apps/{id8}.svg",
                                                                 f"./systemd/user/{unit8}"])
            and all(fs.get(f"same_{k}") == "yes" for k in ("desktop", "bus", "unit", "icon"))
            and all(fs.get(f"mode_{k}") == "644 root:root" for k in ("desktop", "bus", "unit", "icon")))
        checks8["the unit follows the session by its own lines, with no drop-in"] = (
            fs.get("follows") == "2" and fs.get("dropins", "?").strip() == "")
        checks8["started at sign-in by the session's target"] = fs.get("wants") == f"../{unit8}"
        checks8["the list of system apps names Files alone"] = (
            fs.get("list", "").split() == [id8] and fs.get("mode_list") == "644 root:root")
        checks8["the desktop entry is valid"] = fs.get("validate", "").split()[:1] == ["0"]
        ev8.append(f"--- Files' installed files, as root before the session\n{st}")

        # G9: the helper for system values, as installed (as root).
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G9_SYSTEM)
        push_file(v, t.name, "/run/g7/system.py")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/system.py")
        _, o9 = v.run("python3 -I /run/g7/system.py static 2>&1 | tail -1", timeout=120)
        try:
            s9 = json.loads(o9.strip().splitlines()[-1])
        except (ValueError, IndexError):
            s9 = {}
        s9 = s9 if isinstance(s9, dict) else {}
        helper = s9.get("helper", "")
        gc = s9.get("getcap") or [-1, "", ""]
        gc_lines = [x for x in gc[1].splitlines() if x.strip()]
        links = g9_links((s9.get("ldd") or [-1, "", ""])[1])
        checks9["beside the native module the launcher names"] = (
            len(s9.get("kit", [])) == 1 and len(s9.get("addon", [])) == 1 and s9.get("module_there") is True
            and helper == os.path.join(s9["kit"][0], "kit-system") and s9.get("regular") is True)
        checks9["root's, mode 0755, no setuid"] = s9.get("mode") == "0o755" and s9.get("owner") == [0, 0]
        checks9["no file capabilities"] = (
            s9.get("xattr_caps") == "none" and gc[0] == 0 and len(gc_lines) == 1
            and gc_lines[0].startswith("/usr/bin/newuidmap") and "cap_setuid" in gc_lines[0])
        checks9["links glibc (and libgcc_s) only"] = (
            (s9.get("ldd") or [-1])[0] == 0 and links is not None and "libc.so.6" in links and set(links) <= G9_LINKS)
        checks9["the reader of the apps' menus beside it: root's, mode 0755, no file capabilities"] = s9.get("menus") == [True, "0o755", 0, 0, False]
        checks9["pw-dump and wpctl are there"] = s9.get("tools") == {"/usr/bin/pw-dump": True, "/usr/bin/wpctl": True}
        ev9.append(f"--- the helper as installed, as root\n{json.dumps(s9, indent=1)[:4000]}")

        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_WINDOWS)
        push_file(v, t.name, "/run/g7/windows.py")
        os.unlink(t.name)
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_SPELLING)
        push_file(v, t.name, "/run/g7/spelling.py")
        os.unlink(t.name)
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_RETURN)
        push_file(v, t.name, "/run/g7/return.py")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/windows.py /run/g7/spelling.py /run/g7/return.py")
        rc1, out1 = rcrun(f"NEWPASSWORD='{pw}' rouge-accounts create {u} --size 1G", lines=3)
        ev.append(f"--- create (rc {rc1})\n{out1}")
        recovery = (re.search(r'"recovery_key":"([a-z-]+)"', out1) or [None, ""])[1]
        _, o = v.run(f"id -u {u}; id -g {u}")
        uid, gid = o.split()[:2]
        mgr = (f"setpriv --reuid={uid} --regid={gid} --init-groups -- env -i PATH=/usr/bin:/bin "
               f"HOME=/home/{u} XDG_RUNTIME_DIR=/run/user/{uid} DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid}/bus "
               f"LANG=en_US.UTF-8")

        # The image starts no strip (T2744; G3 sees that): a copy of its
        # piece file in the machine's folder, made before the session, brings
        # it back. In the copy the command is prefixed by env with
        # KIT_SHELL_TRACE=1, so that the start of its surface (renderer,
        # layout, paint) is read on the image.
        v.run("mkdir -p /etc/rouge/shell.d && chmod 755 /etc/rouge /etc/rouge/shell.d && "
              "sed 's|^command = |command = /usr/bin/env KIT_SHELL_TRACE=1 |' /usr/share/rouge/dev/dev-strip.shell "
              "> /etc/rouge/shell.d/dev-strip.shell && chmod 644 /etc/rouge/shell.d/dev-strip.shell", check=True)
        # Signed in and the session started in one, timed to the desktop on
        # the screen (T1136): the first session of this boot.
        (rc2, out2), (rc, out) = sign_in_to_desktop(v, qsock, u, pw, "/run/g7")
        checks["created and signed in"] = rc1 == 0 and rc2 == 0
        ev.append(f"--- sign-in (rc {rc2})\n{out2}")
        checks["session starts"] = rc == 0
        ev.append(f"--- rouge-session start (rc {rc})\n{out}")

        # No window is there by itself (T3105): for 30 s after the session is
        # ready, which is far longer than an image that opened them at READY
        # took to start their units, no window of Tasks or of the demo is
        # listed and no unit of theirs is there. A reading that failed proves
        # nothing, so each of the two has to have answered.
        end, alone, answered = time.time() + 30, [], [False, False]
        while time.time() < end and not alone:
            ok, cur, _ = windows_checked()
            rc_l, units = v.run(f"{mgr} systemctl --user list-units --all --plain --no-legend "
                                "'app-com.rougeos.Tasks@*' 'app-com.rougeos.Demo@*' 2>&1", timeout=60)
            answered = [answered[0] or ok, answered[1] or rc_l == 0]
            alone = ([w.get("app_id") for w in cur if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo")]
                     + [line.split()[0] for line in units.splitlines() if line.startswith("app-com.rougeos.")])
            time.sleep(2)
        checks["no window of Tasks or the demo opens by itself at the session's start"] = all(answered) and not alone
        ev.append(f"--- Tasks and the demo, 30 s from the session's start: there by itself {alone}; "
                  f"the windows and the units were read {answered}")

        # The session's two first windows, opened as the person would from a
        # terminal. Where each stood, in the order seen: read every half
        # second from their start until both are in, then while the strip's
        # zone is waited for, so that a window placed again when the zone
        # comes (T351) shows its two places.
        places = {}

        def note_places(ws):
            for w in ws:
                if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo"):
                    r = w.get("frame") or w
                    p = (r.get("x"), r.get("y"), r.get("width"), r.get("height"))
                    seen_p = places.setdefault(w["app_id"], [])
                    if not seen_p or seen_p[-1] != p:
                        seen_p.append(p)
        first_rcs = {}
        for name in ("tasks", "demo"):
            first_rcs[name], o = rcrun(f"{mgr} {opener} {name}", timeout=60, lines=3)
            ev.append(f"--- {opener} {name} (rc {first_rcs[name]})\n{o}")
        # A window is in once it has its picture: it is listed before that,
        # with no place yet, and one whose app ends there never gets one.
        opened = {"tasks": lambda w: w.get("app_id") == "com.rougeos.Tasks" and w.get("mapped"),
                  "demo": lambda w: w.get("app_id") == "com.rougeos.Demo" and w.get("mapped")}
        end = time.time() + 120
        while time.time() < end:
            cur = windows()
            note_places(cur)
            if all(any(t(w) for w in cur) for t in opened.values()):
                break
            time.sleep(0.5)
        found, ws = wait_windows(opened)
        checks["Tasks and the demo open from the opener"] = (
            all(r == 0 for r in first_rcs.values()) and found["tasks"] and found["demo"]
            and unit_ok("com.rougeos.Tasks") and unit_ok("com.rougeos.Demo"))
        ev.append(f"--- the first windows: {ws}\n"
                  f"--- units: {unit_of('com.rougeos.Tasks')} {unit_of('com.rougeos.Demo')}")
        # One that is missing, now or once the desktop is still: why (T863).
        told = set()

        def tell_missing():
            there = {w.get("app_id") for w in windows()}
            for a in ("com.rougeos.Tasks", "com.rougeos.Demo"):
                if a not in told and not (a in there and unit_ok(a)):
                    told.add(a)
                    ev.append(f"--- {a} is missing:\n{last_words(v, f'app-{a}@')}")
        tell_missing()

        # No virtual keyboard for a program of the person's (T838), in a
        # session of theirs on the screen: the graphics card, which logind
        # gives them by the same mark (uaccess), shows that it has done so.
        _, o_k = v.run(f"{mgr} sh -c 'for d in /dev/uinput /dev/dri/card*; do test -w $d; echo \"$d=$?\"; done'; "
                       "ls /run/udev/static_node-tags/uaccess")
        checks["the signed-in person cannot make a virtual keyboard, and has the graphics card"] = (
            re.search(r"^/dev/uinput=1$", o_k, re.M) is not None
            and re.search(r"^/dev/dri/card\d+=0$", o_k, re.M) is not None
            and re.search(r"^uinput$", o_k, re.M) is None)
        ev.append(f"--- devices of the signed-in person\n{o_k}")
        # A controller is the person's to read; a keyboard is not, nor one that is both.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "input-rights-guest.py"), "/run/g7/input-rights.py")
        _, o_i = v.run(f"python3 -I /run/g7/input-rights.py {uid} 2>&1 | tail -1", timeout=90)
        try:
            devices = json.loads(o_i.strip().splitlines()[-1])
        except (ValueError, IndexError):
            devices = {}
        checks["the signed-in person may read a game controller, and no keyboard, also one that is both"] = devices == {
            "rouge-test-controller": {"kinds": ["JOYSTICK"], "given": True},
            "rouge-test-keyboard": {"kinds": ["KEYBOARD"], "given": False},
            "rouge-test-both": {"kinds": ["JOYSTICK", "KEYBOARD"], "given": False}}
        ev.append(f"--- input devices made for the test\n{o_i}")

        # G8: Files started at sign-in by graphical-session.target, with no
        # window, owning its name on the session bus (D225, point 1; T518).
        # The wait ends on the name's owner being the unit's main process and
        # the unit active and running: a Type=dbus unit is "activating" until
        # the name is owned, and the manager may record it just after.
        end, f8 = time.time() + 60, {}
        while time.time() < end:
            f8 = files_state()
            if (f8.get("owner_pid") and f8.get("owner_pid") == f8.get("MainPID")
                    and f8.get("ActiveState") == "active" and f8.get("SubState") == "running"):
                break
            time.sleep(3)
        files_pid = f8.get("MainPID", "")
        checks8["at sign-in: Files runs in its unit in app.slice, with no window, owning its name"] = (
            f8.get("ActiveState") == "active" and f8.get("SubState") == "running" and f8.get("Slice") == "app.slice"
            and f8.get("ControlGroup", "").endswith(f"/app.slice/{files_unit}")
            and "graphical-session.target" in f8.get("After", "").split()
            and "graphical-session.target" in f8.get("PartOf", "").split()
            and "graphical-session.target" in f8.get("WantedBy", "").split()
            and "kit-react.mjs start --app /usr/lib/rouge/apps/files " in f8.get("cmdline", "")
            and "--windowless" in f8.get("cmdline", "").split()
            and files_one_process(f8, files_pid) and files_no_window(f8))
        ev8.append(f"--- after sign-in: {f8}")

        # G9: the helper started as the signed-in user, as an app's package
        # starts it (its input a pipe held open), for each family.
        for fam, judge, want in (("power", g9_battery, ("none",)), ("sound", g9_sound, ("noService", "none", "output"))):
            _, o = v.run(f"{mgr} python3 -I /run/g7/system.py run {fam} '{helper or '/nonexistent'}' 2>&1 | tail -1",
                         timeout=60)
            try:
                r = json.loads(o.strip().splitlines()[-1])
            except (ValueError, IndexError):
                r = {}
            r = r if isinstance(r, dict) else {}
            lines, times = r.get("lines") or [], r.get("times") or []
            kind = judge(lines[1]) if len(lines) == 2 else ""
            checks9[f"{fam}: its protocol line, then its line within 1 s"] = (
                g9_first(lines, fam) and kind in want and len(times) == 2 and times[1] <= 1.0)
            checks9[f"{fam}: ends when its input is closed"] = r.get("ended") is True and r.get("rc") == 0
            ev9.append(f"--- kit-system {fam}, as the user: {kind or 'not a line it may print'}\n{json.dumps(r, indent=1)[:3000]}")
        # The reader of the apps' menus, by hand (T2454): the desktop starts its own for the first window that has
        # menus, and one that finds the name on the bus taken says its first line all the same.
        _, o = v.run(f"{mgr} python3 -I /run/g7/system.py run '' {os.path.join(os.path.dirname(helper), 'rouge-menus')} 2>&1 | tail -1", timeout=60)
        try:
            r = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            r = {}
        r = r if isinstance(r, dict) else {}
        checks9["rouge-menus: started in the session it says its first line, and ends when its input is closed"] = (
            len(r.get("lines") or []) == 1 and g9_first(r["lines"], "menus") and r.get("ended") is True and r.get("rc") == 0)
        ev9.append(f"--- rouge-menus, as the user\n{json.dumps(r, indent=1)[:2000]}")
        _, o = v.run(f"echo upower=$(systemctl is-active upower.service); "
                     f"echo pipewire=$({mgr} systemctl --user is-active pipewire.service pipewire.socket wireplumber.service "
                     f"| tr '\\n' ' ')", timeout=60)
        ev9.append(f"--- the services it reads (recorded)\n{o}")

        # G13: who may set the keyboard's light.
        kbd = "/org/freedesktop/UPower/KbdBacklight org.freedesktop.UPower.KbdBacklight"
        other = "setpriv --reuid=65534 --regid=65534 --clear-groups --"
        _, o = v.run(
            f"s=$(loginctl list-sessions --no-legend | awk '$3==\"{u}\" && $4==\"seat0\" {{print $1}}' | head -1); "
            "p=$(busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager GetSession s \"$s\" | cut -d'\"' -f2); "
            "l=$(ls /sys/class/leds | grep capslock | head -1); b=/sys/class/leds/$l/brightness; "
            "n=$(busctl call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus GetNameOwner s org.freedesktop.UPower | cut -d'\"' -f2); "
            "echo \"session $s $(loginctl show-session $s -P Active)\"; echo \"light $l $(cat $b)\"; "
            f"echo \"read $({mgr} busctl call org.freedesktop.UPower {kbd} GetMaxBrightness 2>&1)\"; "
            f"echo \"upower $({mgr} busctl call org.freedesktop.UPower {kbd} SetBrightness i 0 2>&1)\"; "
            f"echo \"upower-by-number $({mgr} busctl call $n {kbd} SetBrightness i 0 2>&1)\"; "
            f"echo \"upower-other $({other} busctl call org.freedesktop.UPower {kbd} SetBrightness i 0 2>&1)\"; "
            "echo 0 > $b; "
            f"echo \"login-other $({other} busctl call org.freedesktop.login1 $p org.freedesktop.login1.Session SetBrightness ssu leds $l 1 2>&1)\"; "
            "echo \"after-other $(cat $b)\"; "
            f"echo \"login $({mgr} busctl call org.freedesktop.login1 $p org.freedesktop.login1.Session SetBrightness ssu leds $l 1 2>&1)\"; "
            "echo \"after $(cat $b)\"; echo 0 > $b", timeout=90)
        f13 = esp_fields(o)
        checks13["UPower refuses the person at the screen, by name and by number"] = (
            "Access denied" in f13.get("upower", "") and "Access denied" in f13.get("upower-by-number", ""))
        checks13["UPower refuses another account"] = "Access denied" in f13.get("upower-other", "")
        # With no such light, as in this machine, UPower has no object for one
        # since 1.91.6, and says so itself: the bus let the question through.
        checks13["reading through UPower still answers"] = re.fullmatch(
            r"i \d+|Call failed: Object does not exist at path .*", f13.get("read", "")) is not None
        checks13["the login service sets a light for the person in front"] = (
            f13.get("session", "").endswith(" yes") and f13.get("login", "x") == "" and f13.get("after") == "1")
        checks13["the login service refuses another account"] = bool(f13.get("login-other")) and f13.get("after-other") == "0"
        ev13.append(o)

        # G16: the networks, asked for by this user, from a service of their
        # own manager, as an app of theirs would, and by an administrator.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "network-rights-guest.py"), "/run/g7/network-rights.py")
        _, o = v.run(f"chmod 644 /run/g7/network-rights.py; python3 -I /run/g7/network-rights.py {u} -- "
                     f"{mgr} systemd-run --user --quiet --collect --pipe --wait -- 2>&1 | tail -1", timeout=300)
        checks16.update(network_rights(o))
        ev16.append(o)

        # G11: the picture helper, in this user's session.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "picture-guest.py"), "/run/g7/picture-guest.py")
        _, o = v.run(f"python3 -I /run/g7/picture-guest.py {u} 2>&1 | tail -1", timeout=600)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks11 = {str(k): x is True for k, x in r["checks"].items()}
            ev11.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            ev11.append(f"no result from the guest:\n{o[-3000:]}")

        # The pieces of the shell: the strip and the painter.
        strip, painter = piece("dev-strip"), piece("painter")
        _, cj = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -c 'painter: switched to set '; "
                      f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'painter: switched to set ' | cut -c1-200 | tail -2; "
                      f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'could not paint' | cut -c1-200 | tail -5")
        cjl = cj.splitlines()
        checks["the strip and the painter, pieces of the shell"] = (
            bool(strip.get("pid")) and strip.get("parent_is_ours") == "yes"
            and bool(painter.get("pid")) and painter.get("parent_is_ours") == "yes"
            and bool(cjl) and cjl[0].strip().isdigit() and int(cjl[0]) >= 1)
        ev.append(f"--- strip {strip}; painter {painter}\n--- the count of 'painter: switched to set' lines and the last of them, then "
                  f"'could not paint' (recorded):\n{cj}")

        # Our cursors as an Xcursor theme (T106, D218): the theme, the
        # default theme naming it, the session's environment naming it and
        # its size for the toolkits that read them, and ours reading it to
        # recognize a program's cursor pictures (--cursor-theme, the
        # session's leader): its one line at start says how many frames.
        _, xc = v.run("test -f /usr/share/icons/rouge/index.theme && test -e /usr/share/icons/rouge/cursors/default "
                      "&& echo theme=yes; grep -x 'Inherits=rouge' /usr/share/icons/default/index.theme; "
                      f"{mgr} systemctl --user show-environment | grep -E '^XCURSOR_(THEME|SIZE)=' | sort; "
                      f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'cursor pictures: ' | cut -c1-200 | head -3", timeout=60)
        recognized = re.search(r"cursor pictures: ([1-9][0-9]*) frames of ([1-9][0-9]*) cursors from /usr/share/icons/rouge", xc)
        checks["our cursor theme, the default one and named in the session"] = (
            "theme=yes" in xc and "Inherits=rouge" in xc and "XCURSOR_THEME=rouge" in xc and "XCURSOR_SIZE=24" in xc)
        checks["ours reads our cursor theme to recognize a program's cursors"] = recognized is not None
        ev.append(f"--- the cursor theme (T106), and ours' 'cursor pictures' lines:\n{xc}")
        # The strip's zone is in before the picture and the first windows are
        # read: ours logs "the usable area is now ..." each time the layer
        # surfaces' zones change it; the strip's is the first that is less
        # than the whole 1280x800 output (a line for the whole output can come
        # first, when a layer surface that reserves nothing is in: seen in
        # run 50951162474, with the background program of that time). A window
        # placed before it is placed again once it comes (T351), so the
        # windows are then read
        # until they stay where they are for 2 s. Bounded, not timed: a slow
        # machine waits longer, a fast one not at all.
        has_dock = v.run("grep -q '^zones = .*[.]dock' /usr/share/rouge/shell.d/shell.shell", timeout=30)[0] == 0
        zone, end = "", time.time() + 60
        while time.time() < end:
            _, zl = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'the usable area is now' "
                          "| cut -c1-200 | head -20", timeout=30)
            # All zones: the menu bar's at the top (T430) and at the bottom
            # the strip's (33) and, where the desktop has it, the dock's
            # (T780, 88); each alone is a line of its own.
            zone = next((line for line in zl.splitlines()
                         if (zm_ := re.search(r"the usable area is now (\d+),(\d+) (\d+)x(\d+)", line))
                         and int(zm_.group(2)) > 0 and int(zm_.group(2)) + int(zm_.group(4)) < (700 if has_dock else 800)), "")
            if zone:
                break
            note_places(windows())
            time.sleep(1)
        last, still_since, end = None, time.time(), time.time() + 30
        while time.time() < end:
            cur = windows()
            note_places(cur)
            now = sorted((w.get("app_id"), json.dumps(w.get("frame") or w, sort_keys=True)) for w in cur
                         if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo"))
            if now != last:
                last, still_since = now, time.time()
            elif time.time() - still_since >= 2:
                break
            time.sleep(0.5)
        tell_missing()
        # How long after ours started the strip's zone came (T351: READY waits
        # for it up to 2 s), from the journal's monotonic clock.
        _, zt = v.run(f"echo start=$({comp_show(mgr, u, '-P ExecMainStartTimestampMonotonic')}); "
                      f"journalctl -b _UID={uid} --no-pager -o short-monotonic | grep -a 'the usable area is now' "
                      "| grep -a -v 'is now 0,0 1280x800 ' | head -1 | cut -c1-40", timeout=30)
        zm = re.search(r"start=(\d+)", zt)
        zz = re.search(r"\[\s*(\d+\.\d+)\]", zt)
        zone_after = round(float(zz.group(1)) * 1000 - int(zm.group(1)) / 1000) if zm and zz and int(zm.group(1)) else None
        ev.append(f"--- the first windows' places (x, y, width, height of the frame, else the window), in the order seen: {places}")
        ev.append(f"--- the strip's zone in: {zone.strip() or 'not seen in 60 s'}; "
                  f"{zone_after} ms after ours started" if zone_after is not None else f"--- the strip's zone in: "
                  f"{zone.strip() or 'not seen in 60 s'}; its time after ours started not read ({zt.strip()[-200:]})")
        pw, ph, ppx = screendump(qsock, "G7-play")

        # A window taller than the screen is fitted above the strip. The
        # strip's top is read from the picture (strip_in).
        def px(x, y):
            i = (y * pw + x) * 3
            return tuple(ppx[i:i + 3])
        strip_bg, strip_top = strip_in(px, ph)
        # Where the windows' area ends: the strip's top line, or the dock's
        # room where that lies above the strip. The two take the bottom in
        # the order they came.
        area_end = min(strip_top, int(zm_.group(2)) + int(zm_.group(4)) if zone else strip_top)
        # The menu bar's bottom (T430): down from the top row at a quarter of
        # the screen's width while the colour is the bar's black, to its first
        # row that is not. Not the middle: under the bar, in the middle 368
        # points, the bar's surface draws a black pill (up to 98 points) while
        # Caps Lock is on, a volume or brightness key was pressed or something
        # plays (T555). At a quarter the bar has no text (the app's name is
        # at its start, the status at its end) and draws nothing under its 28
        # points; what is under it there is the wallpaper's gradient (no
        # channel under 60) or a window's light top.
        bar_x = pw // 4
        bar_bottom = 0
        while bar_bottom < ph // 4 and max(px(bar_x, bar_bottom)) <= 16:
            bar_bottom += 1

        # The session's first windows lie above the strip (T351). The
        # strip's piece file says `reserves = yes` (kit/play.bst), and ours
        # holds READY=1 until one of the strip's layer surfaces holds its
        # exclusive zone in the layout, or its bound (2 s); a window placed
        # before the zone came is placed again when it does. So, read once
        # the zone is in and the windows are still (above), Tasks and the
        # demo lie above the strip. Before the fix (compositor at 16fe7d76,
        # run 50836546803) their bottoms were 794 and 792 against the
        # strip's top at 767; with READY alone and the strip later than the
        # bound on CI's VM (05105312, run 50917466374), the demo's was 794.
        def bottom(w):
            r = w.get("frame") if isinstance(w.get("frame"), dict) else w
            return r["y"] + r["height"] if all(isinstance(r.get(k), int) for k in ("y", "height")) else None
        firsts = [w for w in windows() if w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo")]
        bottoms = {w["app_id"]: bottom(w) for w in firsts}
        above = len(bottoms) == 2 and all(b is not None and b <= strip_top + 1 for b in bottoms.values())
        checks["the session's first windows lie above the strip"] = above
        # The menu bar (T430): a piece of the shell from launcher.bst, ours'
        # child, black along the top (28 points, so 20 to 40 rows), and the
        # first windows' tops at or under its bottom: it reserves its band.
        bar = piece("shell")

        def top_of(w):
            r = w.get("frame") if isinstance(w.get("frame"), dict) else w
            return r.get("y") if isinstance(r.get("y"), int) else None
        tops = {w["app_id"]: top_of(w) for w in firsts}
        checks["the menu bar, a piece of the shell along the top, and the first windows under it"] = (
            bool(bar.get("pid")) and bar.get("parent_is_ours") == "yes" and 20 <= bar_bottom <= 40
            and len(tops) == 2 and all(t is not None and t >= bar_bottom - 1 for t in tops.values()))
        # Exactly one piece reserves space along the top, so that two bars
        # never ship (T809). A piece's file says that it reserves space and
        # not at which edge; ours' line for its zone gives the usable area.
        _, o = v.run("grep -l '^reserves = yes$' /usr/share/rouge/shell.d/*.shell /etc/rouge/shell.d/*.shell | sed 's,.*/,,; s,[.]shell$,,'", timeout=30)
        _, zones = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'usable area' | cut -c1-300 | head -40", timeout=60)
        reserving, zoned = set(o.split()), zones_at_top(zones)
        checks["exactly one piece of the shell reserves space along the top"] = (
            [n for n, top in zoned.items() if top] == ["shell"] and set(zoned) == reserving)
        ev.append(f"--- the pieces whose file says that they reserve space: {sorted(reserving)}; "
                  f"whose zone came, and whether it is along the top: {zoned}\n{zones}")
        ev.append(f"--- the menu bar: {bar}; its bottom at row {bar_bottom} (the first row at x {bar_x} that is not "
                  f"black); the first windows' tops {tops}, bottoms {bottoms}")
        _, strip_file = v.run("cat /etc/rouge/shell.d/dev-strip.shell 2>&1 | cut -c1-300", timeout=30)
        _, ready = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -E "
                         "'session: (READY=1|shell process .* is in)' | cut -c1-300 | head -6", timeout=60)
        # The strip's start, in the journal's monotonic seconds beside ours'
        # start: ours' lines on the strip, the strip's surface traced
        # (KIT_SHELL_TRACE, wall clock ms), its first frame (T351, T390).
        _, strip_lines = v.run(f"echo ours started at $({comp_show(mgr, u, '-P ExecMainStartTimestampMonotonic')}) us; journalctl -b _UID={uid} --no-pager -o short-monotonic | "
                               "grep -a -E 'dev-strip|kit: shell trace|\"event\":\"first-frame\"|usable area|READY=1' "
                               "| cut -c1-260 | head -40", timeout=60)
        ev.append(f"--- the first windows' bottoms {bottoms}; the strip's top line {strip_top} of {ph}; "
                  f"{'above the strip' if above else 'behind the strip'}\n--- the strip's piece file\n{strip_file}"
                  f"\n--- ours' journal on READY and the usable area\n{ready}"
                  f"\n--- the strip's start (started with KIT_SHELL_TRACE=1 from /etc/rouge/shell.d), every first-frame "
                  f"line of the session's apps beside it:\n{strip_lines}")

        # The strip is light beside light windows (T330): its colour against
        # Tasks' sidebar, the same chrome tone, 8 by 8 pixels 16 points in
        # from the sidebar's start and 60 up from the window's bottom.
        tasks_w = next((w for w in windows() if w.get("app_id") == "com.rougeos.Tasks"), {})
        chrome = None
        if all(isinstance(tasks_w.get(k), int) for k in ("x", "y", "height")):
            cx, cy = tasks_w["x"] + 16, tasks_w["y"] + tasks_w["height"] - 60
            if 0 <= cx and cx + 8 <= pw and 0 <= cy and cy + 8 <= min(ph, strip_top):
                cs = [px(x, y) for y in range(cy, cy + 8) for x in range(cx, cx + 8)]
                chrome = tuple(round(sum(c[i] for c in cs) / len(cs)) for i in range(3))
        checks["the strip is light beside light windows"] = (
            sum(strip_bg) / 3 >= 150 and chrome is not None and max(abs(a - b) for a, b in zip(strip_bg, chrome)) <= 40)
        ev.append(f"--- the strip's colour {strip_bg}; Tasks' sidebar {chrome} (window {tasks_w})")

        # Tasks and the session's demo are closed before the tall window
        # opens: started here, by nobody's press, a window opens under the one
        # that has the keyboard and does not take it from it (T511, D225), and
        # the tall window is to be the active one, as Messages is to have the
        # keyboard in the spelling step after it. Nothing needs the session's
        # demo from here on: the Japanese step opens one of its own, which
        # stays for the steps after. Then the screen is dumped
        # (G7-before-tall): the shadow's reading compares the same pixels
        # with the window and without it. Read against G7-play, the spot lay
        # inside Tasks' own shadow, which moved with Tasks' place (0.943 and
        # 0.950 in runs 50973786937 and 50980325407, the reading with the
        # window being 90.8 in both).
        for row in unit_of("com.rougeos.Tasks") + unit_of("com.rougeos.Demo"):
            v.run(f"{mgr} systemctl --user stop {row[0]}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") in ("com.rougeos.Tasks", "com.rougeos.Demo") for w in windows()):
            time.sleep(2)
        time.sleep(2)
        bw, bh, bpx = screendump(qsock, "G7-before-tall")

        def fitted(w):
            return (w.get("app_id") == "com.rougeos.prototypes.Messages"
                    and all(isinstance(w.get(k), int) for k in ("y", "height"))
                    and w["y"] >= 0 and w["y"] + w["height"] <= strip_top + 1 and w["height"] < 1400)
        # The flag goes over the package's kit.size (980x640, kit T561); the
        # title bar is the package's (kit.titleBar hidden).
        tall_unit = "app-com.rougeos.prototypes.Messages@7a11.service"
        rc, out = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={tall_unit} "
                        f"/usr/bin/kit-react start --app /usr/lib/rouge/apps/messages --size 980x1400",
                        timeout=60, lines=3)
        found, ws = wait_windows({"tall": fitted}, seconds=60)
        checks["a window taller than the screen is fitted above the strip"] = rc == 0 and found["tall"]
        ev.append(f"--- the strip's top: row {strip_top} of {ph} (its colour {strip_bg}); a Messages window asked "
                  f"980x1400 (rc {rc})\n{out}\n--- windows: {ws}")
        time.sleep(3)
        fw, fh, fpx = screendump(qsock, "G7-fitted")

        # A shadow under the window (T329): the new window is the active one,
        # whose shadow reaches furthest. Just right of its edge, at 40% of its
        # height, 8 columns by 20 rows are darker than the same pixels in
        # G7-before-tall, before it opened (what is there does not move);
        # and the painter refused no piece. The darkening is
        # a ratio, since what lies under the window sets the value: over a
        # white window 255.0 became 240.2 (5.8% darker, run 50951162474), over
        # the desktop 96.3 became 90.8 (5.7%, run 50965668633); 4% is asked.
        tall = next((w for w in ws if fitted(w)), None)

        def mean(buf, w, x0, y0):
            vals = [buf[(y * w + x) * 3 + c] for y in range(y0, y0 + 20) for x in range(x0, x0 + 8) for c in range(3)]
            return sum(vals) / len(vals)
        before = after = None
        if tall and isinstance(tall.get("x"), int) and isinstance(tall.get("width"), int):
            sx, sy = tall["x"] + tall["width"] + 2, tall["y"] + int(tall["height"] * 0.4)
            if sx + 8 <= min(bw, fw) and sy + 20 <= min(bh, fh):
                before, after = round(mean(bpx, bw, sx, sy), 1), round(mean(fpx, fw, sx, sy), 1)
        _, refused = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -c 'could not paint'")
        checks["a shadow under the active window, and no piece refused"] = (
            before is not None and after <= before * 0.96 and refused.strip() == "0")
        ratio = round(after / before, 3) if before else None
        ev.append(f"--- right of the active window, mean of RGB before {before}, with it {after} (ratio {ratio}, at most 0.96 asked); "
                  f"'could not paint' lines: {refused.strip()}")
        v.run(f"{mgr} systemctl --user stop {tall_unit}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.prototypes.Messages" for w in windows()):
            time.sleep(2)

        # Spelling (T317): a misspelled word typed in a text field is marked,
        # with the image's en_US dictionary. Messages' field (messages-field)
        # takes the focus as its window appears (T353), the words are typed
        # on the VM's keyboard (QMP) with nothing pressed first, and the
        # field's marks are read from its inspect interface.
        def qmp_input(steps):
            """Sends input events to the VM (its USB keyboard and tablet):
            each step a list of events, then a pause of 40 ms."""
            import socket
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.settimeout(30)
            s.connect(qsock)
            f = s.makefile("rw")
            f.readline()

            def qmp(c, a=None):
                f.write(json.dumps({"execute": c, **({"arguments": a} if a else {})}) + "\n")
                f.flush()
                while True:
                    r = json.loads(f.readline())
                    if "return" in r or "error" in r:
                        return r
            qmp("qmp_capabilities")
            for events in steps:
                qmp("input-send-event", {"events": events})
                time.sleep(0.04)
            s.close()

        def type_keys(text):
            qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": "spc" if ch == " " else ch}}}]
                       for ch in text for down in (True, False)])

        def point_at(x, y):
            qmp_input([[{"type": "abs", "data": {"axis": "x", "value": round(x * 32767 / (pw - 1))}},
                        {"type": "abs", "data": {"axis": "y", "value": round(y * 32767 / (ph - 1))}}]])

        sp_sock = f"/run/user/{uid}/g7-inspect.sock"
        # Its size and title bar are its package's (kit.size 980x640,
        # kit.titleBar hidden; kit T561).
        sp_unit = "app-com.rougeos.prototypes.Messages@5be11.service"
        rc, out = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={sp_unit} "
                        f"--setenv=KIT_INSPECT={sp_sock} --setenv=LANG=en_US.UTF-8 --setenv=LANGUAGE=en_US "
                        f"/usr/bin/kit-react start --app /usr/lib/rouge/apps/messages",
                        timeout=60, lines=3)
        found, _ = wait_windows({"messages": lambda w: w.get("app_id") == "com.rougeos.prototypes.Messages"}, seconds=60)
        time.sleep(3)
        def sp_fields(which):
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {sp_sock} {which} 2>&1 | tail -1", timeout=60)
            try:
                r = json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return [t.strip()[-300:]]
            return r if isinstance(r, list) else [r]

        # A text area corrects a typing slip since kit T343 (the pin from
        # 3f948386 on): when the word ends, 'wrnog' becomes 'wrong', and no
        # mark is left. Then a word with no near correction, which is marked
        # and stays as typed.
        type_keys("the wrnog word")
        boxes, end = [], time.time() + 20
        while time.time() < end:
            boxes = sp_fields("textboxes")
            if any(isinstance(m, dict) and m.get("value") == "the wrong word" for m in boxes):
                break
            time.sleep(2)
        checks["a typing slip in a text area is corrected as its word ends"] = (
            rc == 0 and found["messages"]
            and any(isinstance(m, dict) and m.get("value") == "the wrong word" and not m.get("misspelled") for m in boxes))
        type_keys(" qzxv end")
        marked, end = [], time.time() + 20
        while time.time() < end:
            marked = sp_fields("marks")
            if any(isinstance(m, dict) and "qzxv" in (m.get("misspelled") or []) for m in marked):
                break
            time.sleep(2)
        checks["a misspelled word typed in a text field is marked"] = (
            rc == 0 and found["messages"]
            and any(isinstance(m, dict) and m.get("misspelled") == ["qzxv"] for m in marked))
        # The keys typed on the VM's keyboard are read back as the field's
        # value (the keymap through libxkbcommon, loaded by name; T042).
        checks["the keys typed are read back as the field's value"] = any(
            isinstance(m, dict) and m.get("value") == "the wrong word qzxv end" for m in marked)
        ev.append(f"--- Messages with its inspect interface (rc {rc})\n{out}\n--- 'the wrnog word' typed, nothing pressed first; "
                  f"its text fields then: {boxes}\n--- ' qzxv end' typed after it; fields with marks, and their values: {marked}\n"
                  f"--- every text field at the end (recorded): {sp_fields('textboxes')}")
        # What draws Messages' window under the shipped painter setting, and
        # the strip's, recorded and not judged. On a machine with no GPU the
        # shipped setting stays on the CPU painter, which is what is wanted
        # there (run 50965668633 read "cpu", with no GPU given up). What the
        # base must prove is that the GPU path loads when it is asked for:
        # that is judged on the demo window below, started as kit's
        # drawn-on.gpu check starts it. On a machine with a real GPU the
        # shipped setting must choose it; that is seen on the laptop today
        # and belongs to the lab machine's check when there is one.
        _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {sp_sock} window 2>&1 | tail -1", timeout=60)
        ev.append(f"--- what draws Messages' window under the shipped painter setting (drawnOn, recorded): {t.strip()[-300:]}")
        _, t = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a 'dev-strip.*the window is drawn on' | tail -3")
        ev.append(f"--- what draws the strip (its log, recorded): {t.strip()[-600:]}")
        screendump(qsock, "G7-spelling")
        v.run(f"{mgr} systemctl --user stop {sp_unit}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.prototypes.Messages" for w in windows()):
            time.sleep(2)

        # Japanese words (T042): the renderer finds their boundaries through
        # the system's ICU (libicuuc, loaded by name); without it each
        # ideograph is a word. A demo window of its own, with its inspect
        # interface, opens on its text screen, whose field ja-field holds
        # 東京 five times with no space: a click gives it the focus, a
        # double-click on its third character selects a word, and x typed
        # over it is read back from the tree. The field lies lower than the
        # window may be tall (the dock takes its room), and the screen does not
        # scroll: the two fields above it, which nothing here uses, are hidden
        # through the inspect interface, and its place is read again. A click at
        # a place outside the window would reach something else.
        # One 東京 replaced by x passes;
        # one ideograph replaced would be the fallback. The session's demo was
        # closed before the tall window; this one, framed by ours like it (a
        # title bar, no --title-bar hidden), stays open for the steps after: with
        # nothing under its lower corners but the desktop, they are read
        # below (T450). Opened with --title-bar hidden, a window has no
        # frame of ours, and square corners (run 51017273529).
        ja_sock = f"/run/user/{uid}/g7-ja.sock"
        ja_unit = "app-com.rougeos.Demo@7a9a1.service"
        before = {w.get("id") for w in windows() if w.get("app_id") == "com.rougeos.Demo"}
        rc, out = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={ja_unit} "
                        f"--setenv=KIT_INSPECT={ja_sock} --setenv=DEMO_TAB=text --setenv=DEMO_DB=/run/user/{uid}/g7-ja.db "
                        f"--setenv=RUNE_CPU_FIRST=off "
                        f"/usr/bin/kit-react start --app /usr/lib/rouge/apps/demo --size 1000x680",
                        timeout=60, lines=3)
        ja_win, field, ja_value, end = None, None, None, time.time() + 60
        while time.time() < end and not (ja_win and field):
            # A placed window only: listed before its first commit, it has no
            # place yet (x None, width 0; run 50995311478), and the clicks
            # would have nowhere to go.
            ja_win = next((w for w in windows() if w.get("app_id") == "com.rougeos.Demo" and w.get("id") not in before
                           and isinstance(w.get("x"), int) and isinstance(w.get("y"), int) and (w.get("width") or 0) > 0), None)
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} node ja-field 2>&1 | tail -1", timeout=60)
            try:
                field = (json.loads(t.strip().splitlines()[-1]) or [None])[0]
            except (ValueError, IndexError, AttributeError):
                field = None
            time.sleep(2)
        # What draws it (T042): on Linux the renderer draws through Vulkan,
        # loaded by name; the VM has no GPU, so Mesa's software Vulkan
        # (lavapipe) is the adapter and the reading is gpu-software. With
        # the GPU asked for, "pending" is waited out, bounded; "cpu" then
        # comes with the reason the GPU was given up.
        drawn, end = None, time.time() + 30
        while time.time() < end:
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} window 2>&1 | tail -1", timeout=60)
            try:
                drawn = json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                drawn = t.strip()[-300:]
            if isinstance(drawn, dict) and drawn.get("on") in ("gpu", "gpu-software"):
                break
            time.sleep(2)
        checks["the window is drawn on a GPU, a software one counting (drawnOn)"] = (
            isinstance(drawn, dict) and drawn.get("on") in ("gpu", "gpu-software") and bool(drawn.get("gpu")))
        ev.append(f"--- what draws the demo's window with the GPU asked for (RUNE_CPU_FIRST=off; drawnOn): {drawn}")
        def ja_inside(node):
            x, y, w, h = node["bounds"]
            return x >= 0 and y >= 0 and x + w <= ja_win["width"] and y + h <= ja_win["height"]
        ja_seen, hid = False, []
        if ja_win and field:
            time.sleep(2)
            for other in ("rtl-field", "ime-field"):
                _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} hide {other} 2>&1 | tail -1", timeout=60)
                hid.append(t.strip()[-200:])
            end = time.time() + 15
            while True:
                time.sleep(1)
                _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} node ja-field 2>&1 | tail -1", timeout=60)
                try:
                    field = (json.loads(t.strip().splitlines()[-1]) or [None])[0]
                except (ValueError, IndexError, AttributeError):
                    field = None
                ja_seen = bool(field) and ja_inside(field)
                if ja_seen or time.time() >= end:
                    break
        checks["the Japanese field is inside the window's visible part before it is clicked"] = ja_seen
        if ja_seen:
            fb = field["bounds"]
            # The third ideograph: the text starts 12 points in (the
            # field's padding) and an ideograph at its size is about 14
            # points wide; any but the first two would do.
            jx, jy = ja_win["x"] + fb[0] + 12 + 14 * 2.5, ja_win["y"] + fb[1] + fb[3] / 2
            click = [[{"type": "btn", "data": {"down": True, "button": "left"}}],
                     [{"type": "btn", "data": {"down": False, "button": "left"}}]]
            point_at(jx, jy)
            time.sleep(0.5)
            qmp_input(click)
            time.sleep(0.6)
            qmp_input(click + click)
            time.sleep(0.5)
            type_keys("x")
            end = time.time() + 10
            while time.time() < end:
                _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {ja_sock} node ja-field 2>&1 | tail -1", timeout=60)
                try:
                    ja_value = (json.loads(t.strip().splitlines()[-1]) or [{}])[0].get("value")
                except (ValueError, IndexError, AttributeError):
                    ja_value = t.strip()[-300:]
                if isinstance(ja_value, str) and "x" in ja_value:
                    break
                time.sleep(1)
        # Not judged when the field was never clicked: the check above says so.
        if ja_seen:
            checks["a double-click selects one Japanese word (the system's ICU)"] = (
                isinstance(ja_value, str) and ja_value.count("x") == 1 and ja_value.replace("x", "東京") == "東京" * 5)
        ev.append(f"--- the demo on its text screen (rc {rc}) {out}\n--- its window {ja_win and {k: ja_win.get(k) for k in ('x', 'y', 'width', 'height', 'frame')}}; "
                  f"ja-field {field} with the fields above it hidden ({hid}); after a click, a double-click on its third ideograph and x typed: {ja_value!r}")
        jw, jh, jpx = screendump(qsock, "G7-japanese")

        # A framed window's lower corners (T450): the window's content is 680
        # points tall, so its frame's lower edge lies above the strip, and
        # each lower corner with no other window within 24 points (the
        # radius and a margin) is read from G7-japanese.
        # Up from the edge, row by row (1 to 10), the first pixel in from the
        # side that has the window's own colour (within 20 of the colour 24
        # points inside the corner) gives how far the outline is cut there;
        # the radius is the one whose circle fits those cuts best (a quarter
        # circle, a half pixel of antialiasing). Judged against
        # G7_FRAME_RADIUS, within 3: before T450 it read 10.
        corners = {}
        jr = (ja_win or {}).get("frame") if isinstance((ja_win or {}).get("frame"), dict) else ja_win
        if jr and all(isinstance(jr.get(k), int) for k in ("x", "y", "width", "height")):
            fx, fy, fw_, fh_ = jr["x"], jr["y"], jr["width"], jr["height"]
            bottom = fy + fh_
            others = []
            for w in windows():
                if w.get("id") == ja_win.get("id"):
                    continue
                r = w.get("frame") if isinstance(w.get("frame"), dict) else w
                if all(isinstance(r.get(k), int) for k in ("x", "y", "width", "height")):
                    others.append((r["x"], r["y"], r["width"], r["height"]))

            def jpix(x, y):
                i = (y * jw + x) * 3
                return tuple(jpx[i:i + 3])
            for side in ("left", "right"):
                cx = fx if side == "left" else fx + fw_
                m = G7_FRAME_RADIUS + 6
                if any(ox < cx + m and cx - m < ox + ow_ and oy < bottom + m and bottom - m < oy + oh_
                       for ox, oy, ow_, oh_ in others) or not (0 <= fx and fx + fw_ <= jw and bottom <= strip_top + 1):
                    corners[side] = "covered, or off the screen: not read"
                    continue
                ix = fx + G7_FRAME_RADIUS + 24 if side == "left" else fx + fw_ - 1 - G7_FRAME_RADIUS - 24
                inner = jpix(ix, bottom - 3)
                cuts = []
                for d in range(1, 11):
                    for k in range(48):
                        x = fx + k if side == "left" else fx + fw_ - 1 - k
                        if max(abs(a - b) for a, b in zip(jpix(x, bottom - d), inner)) <= 20:
                            cuts.append((d, k))
                            break

                def model(r, d):
                    h = d - 0.5
                    return (r - (r * r - (r - h) ** 2) ** 0.5 if h < r else 0) + 0.5
                best = None
                if len(cuts) >= 5:
                    best = min((sum((k - model(r / 4, d)) ** 2 for d, k in cuts), r / 4) for r in range(8, 161))[1]
                corners[side] = {"inner colour": inner, "cuts (row, pixels in)": cuts, "radius": best}
        read = [c["radius"] for c in corners.values() if isinstance(c, dict) and c.get("radius") is not None]
        checks["a framed window's lower corners have the design's radius"] = (
            bool(read) and all(abs(r - G7_FRAME_RADIUS) <= 3 for r in read))
        ev.append(f"--- the second demo window's lower corners in G7-japanese (radius asked {G7_FRAME_RADIUS}, within 3): {corners}")

        # The pointer's cursor (T312): our set, drawn by the painter. Over a
        # frame's edge (4 points outside a framed window, in the band that
        # resizes, at a spot no other window covers, as far from the side's
        # ends as there is) a resize shape, over nothing the arrow. Each is
        # read from two screen dumps, the pointer at the spot and then far
        # away: what differs in 64 by 64 pixels around the spot is the
        # cursor. The arrow's hot spot is near its top left corner, a resize
        # shape's at its centre. Tasks is closed first: since the first
        # windows are placed again when the strip's zone comes (T351), Tasks
        # and the demo cover the screen to within 40 points of its sides, and
        # the check needs a place with nothing under the pointer, and one far
        # from the spot (seen in run 50951162474: no such place, no reading).
        for row in unit_of("com.rougeos.Tasks"):
            v.run(f"{mgr} systemctl --user stop {row[0]}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.Tasks" for w in windows()):
            time.sleep(2)
        ws = windows()
        rects = []
        for w in ws:
            r = w.get("frame") or w
            if all(isinstance(r.get(k), int) for k in ("x", "y", "width", "height")):
                rects.append((r["x"], r["y"], r["width"], r["height"]))

        def clear(x, y, margin, skip=None):
            return not any(rx - margin <= x < rx + rw + margin and ry - margin <= y < ry + rh + margin
                           for rx, ry, rw, rh in rects if (rx, ry, rw, rh) != skip)
        spots = []
        for w in ws:
            fr = w.get("frame") or {}
            if not all(isinstance(fr.get(k), int) for k in ("x", "y", "width", "height")):
                continue
            fx, fy, fw_, fh_ = fr["x"], fr["y"], fr["width"], fr["height"]
            me = (fx, fy, fw_, fh_)
            for side, n in (("left", fh_), ("right", fh_), ("bottom", fw_), ("top", fw_)):
                for t in range(4, n - 4, 4):
                    # 2 points outside the side's last pixel: the band runs
                    # 4 outside to 3 inside the visible edge (T448), and 4
                    # outside sat on its boundary.
                    sx, sy = {"left": (fx - 2, fy + t), "right": (fx + fw_ + 1, fy + t),
                              "bottom": (fx + t, fy + fh_ + 1), "top": (fx + t, fy - 2)}[side]
                    if 16 <= sx < pw - 16 and bar_bottom + 16 <= sy < area_end - 16 and clear(sx, sy, 12, me):
                        spots.append((min(t, n - t), w.get("app_id"), side, sx, sy))
        spots.sort(reverse=True)
        empty = next(((x, y) for y in range(60, max(61, area_end - 60), 40) for x in range(60, pw - 60, 40)
                      if clear(x, y, 40)), None)

        def away_from(x0, y0):
            return next(((x, y) for y in range(area_end - 60, 40, -40) for x in range(pw - 60, 40, -40)
                         if clear(x, y, 40) and abs(x - x0) + abs(y - y0) > 200), None)

        def cursor_box(name, x, y):
            """The box of what differs around (x, y) between a dump with the
            pointer there and one with it far away; "no place away" when no
            point 40 clear of every window is far enough (nothing dumped)."""
            far = away_from(x, y)
            if far is None:
                return "no place away"
            point_at(x, y)
            time.sleep(1.5)
            _, _, a = screendump(qsock, f"G7-cursor-{name}")
            point_at(*far)
            time.sleep(1.5)
            _, _, b = screendump(qsock, f"G7-cursor-{name}-away")
            xs, ys = [], []
            for yy in range(max(0, y - 32), min(ph, y + 32)):
                for xx in range(max(0, x - 32), min(pw, x + 32)):
                    i = (yy * pw + xx) * 3
                    if max(abs(a[i + k] - b[i + k]) for k in range(3)) > 40:
                        xs.append(xx - x)
                        ys.append(yy - y)
            return (min(xs), min(ys), max(xs), max(ys)) if xs else None

        def shape(box):
            if box is None or isinstance(box, str):
                return box or "none"
            x0, y0, x1, y1 = box
            if x0 >= -8 and y0 >= -6 and y1 >= 10 and x1 >= 6:
                return "arrow"
            if (x0 <= -6 and x1 >= 6) or (y0 <= -6 and y1 >= 6):
                return "resize"
            return "other"
        seen = {}
        if empty is not None:
            box = cursor_box("empty", *empty)
            seen["empty"] = (empty, box, shape(box))
        else:
            seen["empty"] = (None, None, "no empty place")
        if not spots:
            seen["edge"] = (None, None, None, None, "no edge 12 clear of other windows")
        for _, app, side, sx, sy in spots[:1]:
            box = cursor_box("edge", sx, sy)
            seen["edge"] = (app, side, (sx, sy), box, shape(box))
        # The band on both sides of the visible edge (T448): on the framed
        # demo, at the middle of its right side, the pointer 2 points inside
        # its last pixel reads a resize shape, and 5 points outside the arrow
        # (the band ends 4 outside).
        demo = next((w for w in ws if w.get("app_id") == "com.rougeos.Demo" and isinstance(w.get("frame"), dict)), None)
        band = {}
        if demo and all(isinstance(demo["frame"].get(k), int) for k in ("x", "y", "width", "height")):
            df = demo["frame"]
            ex, my = df["x"] + df["width"] - 1, df["y"] + df["height"] // 2
            for name, bx in (("inside", ex - 2), ("outside", ex + 5)):
                if 16 <= bx < pw - 16 and 16 <= my < area_end - 16 and clear(ex, my, 12, (df["x"], df["y"], df["width"], df["height"])):
                    box = cursor_box(f"band-{name}", bx, my)
                    band[name] = ((bx, my), box, shape(box))
                else:
                    band[name] = ((bx, my), None, "covered or off the screen")
        checks["a framed window's right edge: a resize shape 2 points inside it, the arrow 5 points outside"] = (
            band.get("inside", ("",))[-1] == "resize" and band.get("outside", ("",))[-1] == "arrow")
        ev.append(f"--- the resize band on the framed demo's right edge (4 outside to 3 inside its visible edge, T448): {band}")
        _, refused = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -c 'could not paint'")
        checks["the pointer shows a resize shape over a window's edge and the arrow over nothing"] = (
            seen.get("empty", ("",))[-1] == "arrow" and seen.get("edge", ("",))[-1] == "resize"
            and refused.strip() == "0")
        ev.append(f"--- cursors (the changed box from the hot spot, and its shape): {seen}; "
                  f"{len(spots)} edge spots; 'could not paint' lines {refused.strip()}\n--- windows then: "
                  f"{[(w.get('app_id'), (w.get('frame') or w).get('x'), (w.get('frame') or w).get('y'), (w.get('frame') or w).get('width'), (w.get('frame') or w).get('height')) for w in ws]}")

        # The locked screen's program (T2296), over the windows that are up,
        # which the lock leaves as they are.
        g7_lock(v, mgr, piece, f"journalctl -b _UID={uid} --no-pager -o cat",
                lambda: screendump(qsock, "G7-locked"), checks, ev)

        # G8: launches that reach the running Files (D225; app-lifetime.md,
        # sections 4 and 8). Files has had no window since sign-in: still
        # the same process. Then an Activate on the session bus, as a
        # launcher that knows the interface sends it, opens its window in
        # that process; a second one reaches the same process and leaves the
        # one window; and the strip's opener, a start of the app from outside
        # its unit, hands its launch to the unit and ends.
        f_before = files_state()
        checks8["still the same process, with no window, before any launch"] = (
            files_one_process(f_before, files_pid) and files_no_window(f_before))

        # G8, a temporary folder of its own for every app (T657), before the
        # launches below, which show that Files still answers with it.
        t_tmp = time.time()
        with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
            t.write(G8_TMP)
        push_file(v, t.name, "/run/g7/app-tmp.sh")
        os.unlink(t.name)
        _, o_t = v.run(f"chmod 644 /run/g7/app-tmp.sh; {mgr} bash /run/g7/app-tmp.sh 2>&1", timeout=90)
        tmp_units = {x[1]: x[2:] for x in (line.split("|") for line in o_t.splitlines()) if x[0] == "unit" and len(x) == 5}
        checks8["every app has a temporary folder of its own, named in TMPDIR, gone when it stops"] = (
            # Not Tasks: G7 has closed it by now.
            {files_unit, "app-org.example.t\\x2dmp@1.service", "app-org.example.kid@1.service"} <= set(tmp_units)
            and any(n.startswith("app-com.rougeos.Demo@") for n in tmp_units)
            and all(x == ["no", f"/home/{u}/apps/{app}/tmp" if app in ("com.rougeos.Files", "com.rougeos.Demo")
                          else f"/run/user/{uid}/app-tmp/{n.removesuffix('.service')}", f"700 {u} directory"]
                    for n, x in tmp_units.items() for app in [n[len("app-"):].removesuffix(".service").partition("@")[0]])
            and re.search(r"^left=0$", o_t, re.M) is not None)
        checks8["the image adds no restart and no command to the start of an app"] = (
            re.search(r"^start\|no\|$", o_t, re.M) is not None)
        ev8.append(f"--- temporary folders, in {round(time.time() - t_tmp, 1)} s\n{o_t}")

        # G8, its opens (apps T557, T576): Files declares inode/directory, and
        # the image's desktop entries' cache (T564) makes it GIO's default.
        rc_m, o_m = rcrun(f"{mgr} gio mime inode/directory", timeout=60, lines=40)
        # rcrun prints rc=N, then the command's output.
        m_body = o_m.partition(f"rc={rc_m}\n")[2] if f"rc={rc_m}\n" in o_m else ""
        m_default, m_registered = g8_gio_mime(m_body, "inode/directory")
        checks8["gio names Files the default for folders, and among the registered"] = (
            rc_m == 0 and m_default == "com.rougeos.Files.desktop" and "com.rougeos.Files.desktop" in (m_registered or []))
        ev8.append(f"--- gio mime inode/directory (rc {rc_m}): default {m_default}, registered {m_registered}\n{o_m}")
        # A folder outside Files' Home ($HOME/files), with no window open:
        # Files declares that it opens only what is in Files (kit.opensWithin,
        # T630), so the framework refuses the call before any of the app's
        # code runs and says why (com.rougeos.Launch.NotInHome), and gio
        # prints that and ends with 2 (T631). No window in 10 s, the same
        # process.
        rc_o1, o_o1 = rcrun(f"{mgr} gio open /usr", timeout=60, lines=4)
        end, f_o1, seen_o1 = time.time() + 10, {}, []
        while time.time() < end:
            f_o1 = files_state()
            seen_o1.append(files_no_window(f_o1))
            time.sleep(2)
        checks8["gio open /usr, outside Files' Home: refused with the reason, no window, the same process"] = (
            rc_o1 == 2 and "this app opens only what is in Files" in o_o1 and len(seen_o1) >= 3 and all(seen_o1) and files_one_process(f_o1, files_pid))
        ev8.append(f"--- gio open /usr (rc {rc_o1})\n{o_o1}\n--- then, every 2 s for 10 s, no Files window: {seen_o1}; "
                   f"last: {f_o1}")
        activate = (f"{mgr} busctl --user --timeout=10 call com.rougeos.Files /com/rougeos/Files "
                    f"org.freedesktop.Application Activate 'a{{sv}}' 0")
        rc_a1, o_a1 = rcrun(activate, timeout=60, lines=3)
        end, f_a1 = time.time() + 30, {}
        while time.time() < end:
            f_a1 = files_state()
            if f_a1["windows_ok"] and f_a1["windows"]:
                break
            time.sleep(2)
        checks8["an Activate opens one window, in the same process"] = (
            rc_a1 == 0 and f_a1["windows_ok"] and len(f_a1["windows"]) == 1 and files_one_process(f_a1, files_pid))
        rc_a2, o_a2 = rcrun(activate, timeout=60, lines=3)
        time.sleep(5)
        f_a2 = files_state()
        checks8["a second Activate reaches the same process, and the one window"] = (
            rc_a2 == 0 and f_a1["windows_ok"] and f_a2["windows_ok"] and len(f_a1["windows"]) == 1
            and f_a2["windows"] == f_a1["windows"] and files_one_process(f_a2, files_pid))
        _, data = v.run(f"stat -c '%a %U' /home/{u}/apps/com.rougeos.Files/data 2>&1; "
                        f"ls -la /home/{u}/apps/com.rougeos.Files/data 2>&1 | cut -c1-160 | head -8")
        checks8["its data folder is the user's, 700"] = data.splitlines()[:1] == [f"700 {u}"]
        ev8.append(f"--- before the launches: {f_before}\n--- Activate (rc {rc_a1})\n{o_a1}\n--- then: {f_a1}"
                   f"\n--- a second Activate (rc {rc_a2})\n{o_a2}\n--- then: {f_a2}\n--- the data folder\n{data}")

        # What the strip's buttons run: the opener, as the user. Its Files is
        # the running one (G8 above), whose window is open: the opener's
        # start hands it its launch and ends, so the window stays the one
        # window of the unit app-com.rougeos.Files.service, in app.slice.
        rcs = {}
        for name in ("files", "messages", "gtk"):
            rcs[name], o = rcrun(f"{mgr} {opener} {name}", timeout=60, lines=3)
            ev.append(f"--- {opener} {name} (rc {rcs[name]})\n{o}")
        found, ws = wait_windows({"files": lambda w: w.get("app_id") == "com.rougeos.Files",
                                  "messages": lambda w: w.get("app_id") == "com.rougeos.prototypes.Messages",
                                  "gtk": lambda w: w.get("title") == "A GTK 3 window"})
        time.sleep(3)
        f_op = files_state()
        checks["the opener opens Files, Messages and GTK's dialog"] = (
            all(r == 0 for r in rcs.values()) and all(found.values())
            and f_op.get("ActiveState") == "active" and f_op.get("Slice") == "app.slice"
            and unit_ok("com.rougeos.prototypes.Messages") and unit_ok("org.gnome.Zenity"))
        checks8["the strip's opener reaches the same process, and the one window"] = (
            rcs["files"] == 0 and f_a1["windows_ok"] and f_op["windows_ok"] and len(f_a1["windows"]) == 1
            and f_op["windows"] == f_a1["windows"] and files_one_process(f_op, files_pid))
        ev.append(f"--- windows after the opener: {ws}\n--- units: {files_unit} {f_op.get('ActiveState')} "
                  f"{f_op.get('Slice')} {unit_of('com.rougeos.prototypes.Messages')} {unit_of('org.gnome.Zenity')}")
        ev8.append(f"--- after the opener's start of Files (rc {rcs['files']}): {f_op}")
        time.sleep(5)
        ow, oh, opx = screendump(qsock, "G7-opened")

        # The session's return (T443): a switch to the text console and back.
        # Ours is paused, then takes the session back and must draw again:
        # before the fix it blocked itself on a lock at every return, so its
        # control socket stopped answering and the screen kept the console's
        # text. Read before and after: the control socket's frame log (drawn
        # and flips) and its picture (which redraws the scene, so it does not
        # prove what is scanned out), and QEMU's screendump of the scanout,
        # which is what a person sees. Compared in the still areas: 16 by 16
        # cells 40 points clear of every window (their shadows), and the
        # strip's row to the bottom. Not covered: sleep (s2idle). This is not a sleep check.
        t_ret = time.time()
        rbox = []
        for w in windows():
            r = w.get("frame") or w
            if all(isinstance(r.get(k), int) for k in ("x", "y", "width", "height")):
                rbox.append((r["x"] - 40, r["y"] - 40, r["width"] + 80, r["height"] + 80))
        still = [[x, y, 16, 16] for y in range((bar_bottom + 15) // 16 * 16, area_end - 16, 16) for x in range(0, ow - 15, 16)
                 if not any(bx < x + 16 and x < bx + bw_ and by < y + 16 and y < by + bh_ for bx, by, bw_, bh_ in rbox)]
        still.append([0, strip_top + 3, ow, oh - strip_top - 5])
        rt_dir = f"/run/user/{uid}"

        def frames_now():
            _, t = v.run(f"{mgr} timeout 15 python3 /run/g7/return.py frames 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"error": t.strip()[-200:]}
        f0 = frames_now()
        _, p0 = v.run(f"{mgr} timeout 30 python3 /run/g7/return.py picture {rt_dir}/g7-p0.png 2>&1 | tail -1", timeout=60)
        _, vt = v.run(f"sid=$(loginctl show-user {u} -p Display --value); loginctl show-session \"$sid\" -p VTNr --value")
        vt = vt.strip() if vt.strip().isdigit() else "8"
        v.run(f"chvt 1; sleep 2; chvt {vt}; sleep 3", timeout=60)
        t_ask = time.time()
        f1 = frames_now()
        answered = round(time.time() - t_ask, 1)
        checks["after a switch to the console and back, ours answers its control socket within 5 s"] = (
            isinstance(f1.get("drawn"), int) and answered <= 5)
        time.sleep(1)
        f2 = frames_now()
        checks["after the switch, ours draws and flips again"] = all(
            isinstance(f.get(k), int) for f in (f0, f2) for k in ("drawn", "flips")) and (
            f2["drawn"] > f0["drawn"] and f2["flips"] > f0["flips"])
        _, p1 = v.run(f"{mgr} timeout 30 python3 /run/g7/return.py picture {rt_dir}/g7-p1.png 2>&1 | tail -1", timeout=60)
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as t:
            json.dump(still, t)
        push_file(v, t.name, f"{rt_dir}/g7-still.json")
        os.unlink(t.name)
        _, cmp_out = v.run(f"chmod 644 {rt_dir}/g7-still.json; {mgr} timeout 120 python3 /run/g7/return.py compare "
                           f"{rt_dir}/g7-p0.png {rt_dir}/g7-p1.png \"$(cat {rt_dir}/g7-still.json)\" 2>&1 | tail -1", timeout=180)
        try:
            pic = json.loads(cmp_out.strip().splitlines()[-1])
        except (ValueError, IndexError):
            pic = {"error": cmp_out.strip()[-200:]}
        checks["after the switch, the control socket's picture matches the one before in the still areas"] = (
            isinstance(pic.get("mean"), (float, int)) and pic["mean"] <= 4 and pic["far"] <= 0.02)
        rw_, rh_, rpx = screendump(qsock, "G7-return")
        tot = n = far = dark = 0
        for x0, y0, cw, ch in still:
            for y in range(y0, min(y0 + ch, oh, rh_)):
                for x in range(x0, min(x0 + cw, ow, rw_)):
                    i, j = (y * ow + x) * 3, (y * rw_ + x) * 3
                    ds = [abs(opx[i + k] - rpx[j + k]) for k in range(3)]
                    tot += sum(ds)
                    n += 1
                    far += max(ds) > 24
                    dark += max(rpx[j:j + 3]) < 16
        scr = {"pixels": n, "mean": round(tot / 3 / n, 2) if n else None, "far": round(far / n, 4) if n else None,
               "near-black": round(dark / n, 4) if n else None}
        checks["after the switch, the screen shows the desktop again, not the console (QEMU's screendump)"] = (
            bool(n) and scr["mean"] <= 4 and scr["far"] <= 0.02 and scr["near-black"] < 0.5)
        _, jr = v.run(f"journalctl -b _UID={uid} --no-pager -o cat | grep -a -E "
                      "'session (paused|active again|taken back)|after the session.s return|page flip lost' | cut -c1-260 | tail -12")
        checks["after the switch, ours' journal says the session was taken back and its first frame is on the screen, "
               "with no page flip lost"] = (
            "session taken back" in jr and "the first frame after the session's return is on the screen" in jr
            and "page flip lost" not in jr)
        ev.append(f"--- the console switch (chvt 1, 2 s, chvt {vt}, 3 s; T443), {round(time.time() - t_ret)} s in all: "
                  f"frames before {f0}, after {f1} (answered in {answered} s), 1 s later {f2}; pictures {p0.strip()[-120:]} "
                  f"then {p1.strip()[-120:]}, compared in {len(still)} still areas: {pic}; the scanout against G7-opened: "
                  f"{scr}\n--- ours' journal on the session's pause and return\n{jr}")
        _, fj = v.run(f"journalctl -b _UID={uid} _SYSTEMD_USER_UNIT={files_unit} --no-pager -o cat | cut -c1-200 | tail -15",
                      timeout=60)
        ev8.append(f"--- Files' journal in the session (recorded)\n{fj}")

        # G8 (T426): the window that is open now, by its row in Files' own
        # database, is to be back in the next session.
        with tempfile.NamedTemporaryFile("w", suffix=".mjs", delete=False) as t:
            t.write(G8_ROWS)
        push_file(v, t.name, "/run/g7/rows.mjs")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/rows.mjs")

        def rows():
            _, o = v.run(f"{mgr} node /run/g7/rows.mjs /home/{u}/apps/com.rougeos.Files/data/windows.sqlite "
                         f"2>/dev/null | tail -1", timeout=60)
            try:
                r = json.loads(o.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"ok": False, "error": f"no reading: {o.strip()[-200:]}"}
            return r if isinstance(r, dict) else {"ok": False, "error": "not an object"}
        # Files is pressed where no other window covers it, so that it has the
        # keyboard at the end: only the window that had it may take it again.
        # Messages may lie over all that the demo leaves of it: it goes first.
        def free_of_others():
            seen = {w.get("app_id"): w.get("frame") or w for w in windows()}
            f_at = seen.pop("com.rougeos.Files", None)
            return uncovered(f_at, list(seen.values())) if f_at else []
        free = free_of_others()
        if not free:
            v.run(f"{mgr} systemctl --user stop 'app-com.rougeos.prototypes.Messages@*'", timeout=60)
            time.sleep(1)
            free = free_of_others()
        if free:
            press(qsock, *free[0])
            time.sleep(2)
        had = [w.get("app_id") for w in windows() if w.get("focused")]
        f_left, rows_left = files_state(), rows()
        rc, out = rcrun(f"rouge-session stop {u}", timeout=60)
        ev.append(f"--- stop (rc {rc})\n{out}")

        # G8: Files is stopped with the session (its unit's PartOf=).
        end, f_end = time.time() + 15, {}
        while time.time() < end:
            _, o = v.run(f"echo state=$({mgr} systemctl --user show -P ActiveState {files_unit} 2>&1 | head -1); "
                         f"echo procs=$(pgrep -u {uid} -f '{files_proc}' | tr '\\n' ' ')", timeout=60)
            f_end = dict(re.findall(r"^(\w+)=(.*)$", o, re.M))
            if not f_end.get("procs", "").strip() and f_end.get("state") not in ("active", "deactivating"):
                break
            time.sleep(1)
        checks8["stopped with the session"] = (
            rc == 0 and not f_end.get("procs", "").strip() and f_end.get("state") not in ("active", "deactivating", "failed"))
        ev8.append(f"--- after rouge-session stop (rc {rc}): {f_end}")

        # A second session of the account, for G8 and what follows.
        # G18's piece of the shell, before any other that asks (T1119).
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "awake-guest.py"), "/run/g7/awake-guest.py")
        v.run("printf 'command = /usr/bin/python3 -I /run/g7/awake-guest.py piece\\norder = 1\\nfeed = yes\\nawake = yes\\n' "
              "> /etc/rouge/shell.d/test-awake.shell && chmod 644 /etc/rouge/shell.d/test-awake.shell", check=True)
        rc, out = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        end = time.time() + 30
        while time.time() < end:
            _, st = v.run(f"echo comp=$({comp_show(mgr, u, '-P ActiveState')}); "
                          f"echo target=$({mgr} systemctl --user is-active graphical-session.target)")
            f = dict(re.findall(r"^(\w+)=(.*)$", st, re.M))
            if f.get("comp") == "active" and f.get("target") == "active":
                break
            time.sleep(2)
        f_again = files_state()
        ev8.append(f"--- the next session (recorded): {f_again}")
        checks["a second session of the account starts"] = (
            rc == 0 and f.get("comp") == "active" and f.get("target") == "active")
        ev.append(f"--- the second session's start (rc {rc})\n{out}\n{f}")

        # G8, an open that reaches Files (apps T557, T576), in this second
        # session, once the window that came back is closed. A
        # folder made for it under Files' Home ($HOME/files), so that the path
        # shows it reached Files: a plain Activate opens Home itself. The
        # window's folder is read from Files' own database, the row the open
        # made; the compositor's listing gives a window's id, app id and
        # title, and Files' title is not asserted to name the folder.
        end, f_2 = time.time() + 60, {}
        while time.time() < end:
            f_2 = files_state()
            if (f_2.get("owner_pid") and f_2.get("owner_pid") == f_2.get("MainPID")
                    and f_2.get("ActiveState") == "active" and f_2.get("SubState") == "running"):
                break
            time.sleep(3)
        pid_2 = f_2.get("MainPID", "")

        # T426: the desktop brings back the window that the Activate opened in
        # the first session and that was open at its end: one, with the same
        # row, and the keyboard, since it had it and nobody has pressed
        # anything. Closed with its button, 23 points in and 22 down (Files
        # has no key for it), it goes with its row, and Files goes on.
        end, f_back = time.time() + 60, {}
        while time.time() < end:
            f_back = files_state()
            if f_back["windows"]:
                break
            time.sleep(2)
        time.sleep(4)
        f_back, rows_back = files_state(), rows()
        back = windows()
        focused = [w.get("app_id") for w in back if w.get("focused")]
        checks8["the window open at the session's end is back in the next one, alone, with its saved row and the keyboard"] = (
            f_left["windows_ok"] and len(f_left["windows"]) == 1 and f_back["windows_ok"] and len(f_back["windows"]) == 1
            and rows_left.get("ok") is True and len(rows_left["rows"]) == 1 and rows_back == rows_left
            and had == focused == ["com.rougeos.Files"])
        for w in back:
            if w.get("app_id") == "com.rougeos.Files":
                press(qsock, w["x"] + 23, w["y"] + 22)
        end, f_shut, rows_shut = time.time() + 20, {}, {}
        while time.time() < end:
            f_shut, rows_shut = files_state(), rows()
            if f_shut["windows_ok"] and not f_shut["windows"] and rows_shut.get("rows") == []:
                break
            time.sleep(2)
        checks8["closed with its button, it goes with its row, and Files goes on as the same process"] = (
            f_shut["windows_ok"] and f_shut["windows"] == [] and rows_shut == {"ok": True, "rows": []} and bool(pid_2)
            and f_shut.get("MainPID") == pid_2 and f_shut.get("owner_pid") == pid_2 and f_shut.get("procs", "").split() == [pid_2])
        ev8.append(f"--- at the first session's end: {f_left['windows']}; saved windows {rows_left}; pressed at {free[:1]}, the keyboard: {had}\n--- in the next one: "
                   f"{f_back}; saved windows {rows_back}; the keyboard: {focused}\n--- after its close button: {f_shut}; saved windows {rows_shut}")

        # G10 (T591): a sandboxed app's Activate, with Files running and no
        # window of it. The tests' Flatpak app, installed for the user now;
        # the talk to com.rougeos.Files granted for this run only, by a grant
        # file in the machine's /var (not in the image) and the run's own
        # --talk-name, removed after G10.
        t10 = time.time()
        U10 = f"{mgr} systemd-run --user --wait --pipe --quiet --collect --"
        grant10 = "/var/lib/rouge/flatpak/grants/org.rouge.Test.Wayland"
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "flatpak-repo.sh"), "/run/g7/flatpak-repo.sh")
        rc_r, o_r = rcrun("bash /run/g7/flatpak-repo.sh /run/g7/repo-dir wayland", timeout=600, lines=5)
        rc_i, o_i = rcrun(f"{U10} sh -c 'flatpak remote-add --user --if-not-exists "
                          f"--gpg-import=/run/g7/repo-dir/key.gpg rouge-test file:///run/g7/repo-dir/repo && "
                          f"flatpak install --user -y --noninteractive rouge-test org.rouge.Test.Wayland'",
                          timeout=900, lines=5)
        rc_g, o_g = rcrun(f"printf 'rouge-flatpak-grant 1\\n# G10 (T591): this run only\\ntalk com.rougeos.Files\\n' > {grant10} "
                          f"&& chown 0:0 {grant10} && chmod 644 {grant10} && stat -c '%U:%G %a' {grant10}", timeout=60)
        with tempfile.NamedTemporaryFile("w", suffix=".sh", delete=False) as t:
            t.write(G10_SANDBOX)
        push_file(v, t.name, "/run/g7/g10-sandbox.sh")
        os.unlink(t.name)
        v.run("chmod 644 /run/g7/g10-sandbox.sh")
        checks10["the test app installed and the talk granted for this run"] = rc_r == 0 and rc_i == 0 and rc_g == 0
        ev10.append(f"--- the test repository (rc {rc_r})\n{o_r}\n--- install (rc {rc_i})\n{o_i}\n--- the grant file (rc {rc_g})"
                    f"\n{o_g}\n--- set up in {round(time.time() - t10)} s")

        # G16 (T897): what an app hears of the network from the portal, which
        # runs as the person and so is not answered by NetworkManager. There
        # is a way out by the cable, so the app must hear "online".
        rc_n, o_n = rcrun(f"ip -4 route show default; {U10} flatpak run --share=network --command=bash org.rouge.Test.Wayland -c "
                          "'gdbus call --session --timeout 10 --dest org.freedesktop.portal.Desktop --object-path "
                          "/org/freedesktop/portal/desktop --method org.freedesktop.portal.NetworkMonitor.GetStatus' 2>&1",
                          timeout=120, lines=5)
        checks16["a sandboxed app hears from the portal that the computer is online"] = (
            "via 10.0.2.2" in o_n and "'available': <true>" in o_n)
        ev16.append(f"--- the way out, and what a sandboxed app hears of it (rc {rc_n})\n{o_n}")
        sandboxed = (f"{U10} flatpak run --talk-name=com.rougeos.Files --command=bash org.rouge.Test.Wayland -s "
                     f"< /run/g7/g10-sandbox.sh")

        def g10_call(label):
            """The sandboxed Activate: gdbus's answer, judged by its status,
            its one error line and the policy the sandbox holds."""
            rc, o = rcrun(sandboxed, timeout=180, lines=30)
            status, name, message, policy = g10_answer(o)
            ok = (rc == 0 and status == 1 and (name, message) == G10_SANDBOXED
                  and "com.rougeos.Files=talk" in policy)
            ev10.append(f"--- {label}: the sandboxed Activate (rc {rc}): gdbus status {status}, error {name!r}: "
                        f"{message!r}; policy {policy}\n{o}")
            return ok, time.time()

        def g10_no_window(label, pid=None):
            """Every 2 s for 10 s, a checked reading with no window of Files;
            with `pid`, the same process throughout."""
            seen, last, end = [], {}, time.time() + 10
            while time.time() < end:
                last = files_state()
                seen.append(last.get("windows_ok") is True and last["windows"] == []
                            and (pid is None or (last.get("MainPID") == pid and last.get("owner_pid") == pid
                                                 and last.get("procs", "").split() == [pid])))
                time.sleep(2)
            ev10.append(f"--- {label}: every 2 s for 10 s, no window of Files{' and the same process' if pid else ''}: "
                        f"{seen}; last: {last}")
            return len(seen) >= 3 and all(seen), last

        f10a = files_state()
        before10 = (bool(pid_2) and f10a.get("windows_ok") is True and f10a["windows"] == []
                    and f10a.get("MainPID") == pid_2 and f10a.get("owner_pid") == pid_2)
        ev10.append(f"--- Files running, before the call: {f10a}")
        ok_a, _ = g10_call("Files running")
        quiet_a, f10b = g10_no_window("Files running", pid_2)
        checks10["Files running: the sandboxed Activate refused as Sandboxed, no window, the same process"] = (
            before10 and ok_a and quiet_a and f10b.get("NRestarts") == f10a.get("NRestarts")
            and str(f10a.get("NRestarts", "")).isdigit())

        g12_starts(v, uid, mgr, rcrun, checks12, ev12)
        g12_opens(v, mgr, rcrun, checks12, ev12)
        g14_picture(v, u, checks14, ev14, asked_to_crash)
        g18_awake(v, u, checks18, ev18)
        g46_links(v, qsock, u, checks46, ev46)
        g19_compositor(v, u, checks19, ev19)
        g21_offered(v, u, checks21, ev21)

        child = f"g8-open-{os.urandom(4).hex()}"
        rc_d, o_d = rcrun(f"{mgr} mkdir /home/{u}/files/{child}", timeout=60, lines=3)
        # The name can be owned before Files has made its table: a reading
        # that fails is tried again for 20 s, and its error kept if it stays.
        rows_before, end_rb = rows(), time.time() + 20
        while rows_before.get("ok") is not True and time.time() < end_rb:
            time.sleep(2)
            rows_before = rows()
        f_2b = files_state()
        no_window_2 = f_2b.get("windows_ok") is True and f_2b["windows"] == []
        rc_o2, o_o2 = rcrun(f"{mgr} gio open /home/{u}/files/{child}", timeout=60, lines=4)
        end, f_o2 = time.time() + 30, {}
        while time.time() < end:
            f_o2 = files_state()
            if f_o2["windows_ok"] and f_o2["windows"]:
                break
            time.sleep(2)
        rows_after = rows()
        before_keys = {r.get("key") for r in rows_before.get("rows", [])} if rows_before.get("ok") is True else None
        new_rows = ([r for r in rows_after.get("rows", []) if r.get("key") not in before_keys]
                    if rows_after.get("ok") is True and before_keys is not None else None)
        def same_2(s):
            """This session's Files: the same main process, owning the name,
            the only one running Files, restarted no more than at its start
            (its count carries over from the first session's unit)."""
            return (bool(pid_2) and s.get("ActiveState") == "active" and s.get("MainPID") == pid_2
                    and s.get("owner_pid") == pid_2 and s.get("procs", "").split() == [pid_2]
                    and str(f_2.get("NRestarts", "")).isdigit() and s.get("NRestarts") == f_2.get("NRestarts"))
        checks8["gio open of a folder in Files' Home, with no window: one window, the same process, that folder saved"] = (
            rc_d == 0 and no_window_2 and same_2(f_2b) and rc_o2 == 0
            and f_o2["windows_ok"] and len(f_o2["windows"]) == 1 and same_2(f_o2)
            and new_rows is not None and [r.get("path") for r in new_rows] == [child])
        titles = [w.get("title") for w in windows() if w.get("app_id") == "com.rougeos.Files"]
        ev8.append(f"--- the next session: Files at sign-in {f_2}\n--- mkdir {child} (rc {rc_d})\n{o_d}\n"
                   f"--- before the open: {f_2b}; saved windows {rows_before}\n--- gio open /home/{u}/files/{child} "
                   f"(rc {rc_o2})\n{o_o2}\n--- then: {f_o2}; saved windows {rows_after}; new {new_rows}; "
                   f"the window's title (recorded) {titles}")

        # T1326: one Open with a folder in Home and one outside it, while the
        # window is there, is refused as a whole; then a valid folder alone is
        # taken, by the same window. gdbus waits, and names the error.
        child2 = f"g8-open-{os.urandom(4).hex()}"
        rc_d2, o_d2 = rcrun(f"{mgr} mkdir /home/{u}/files/{child2}", timeout=60, lines=3)

        def open_call(*paths):
            uris = ",".join(f"'file://{p}'" for p in paths)
            return rcrun(f"{mgr} gdbus call --session --timeout 10 --dest com.rougeos.Files "
                         f"--object-path /com/rougeos/Files --method org.freedesktop.Application.Open "
                         f"\"[{uris}]\" '@a{{sv}} {{}}'", timeout=60, lines=4)
        was, f_was = rows(), files_state()
        rc_o3, o_o3 = open_call(f"/home/{u}/files/{child2}", "/usr")
        time.sleep(10)
        still, f_still = rows(), files_state()
        checks8["one Open of a folder in Home and one outside: NotInHome, the same window, folder and selection"] = (
            rc_d2 == 0 and rc_o3 != 0 and "com.rougeos.Launch.NotInHome" in o_o3
            and was.get("ok") is True and still == was and f_was["windows_ok"] and f_still["windows_ok"]
            and len(f_was["windows"]) == 1 and f_still["windows"] == f_was["windows"] and same_2(f_still))
        rc_o4, o_o4 = open_call(f"/home/{u}/files/{child2}")
        end, now, f_now = time.time() + 30, {}, {}
        while time.time() < end:
            now, f_now = rows(), files_state()
            if any(r.get("path") == child2 for r in now.get("rows", [])):
                break
            time.sleep(2)
        checks8["then that folder alone is taken, by the same window"] = (
            rc_o4 == 0 and f_now["windows"] == f_was["windows"] and same_2(f_now)
            and [r.get("path") for r in now.get("rows", [])].count(child2) == 1
            and len(now.get("rows", [])) == len(was.get("rows", [])))
        ev8.append(f"--- Open of {child2} and /usr (rc {rc_o3})\n{o_o3}\n--- saved before {was}, after {still}; {f_still}\n"
                   f"--- Open of {child2} alone (rc {rc_o4})\n{o_o4}\n--- then: {now}; {f_now}")

        # G10 (T591), Files not running: its unit stopped, the name with no
        # owner; the sandboxed call makes the bus start the unit, and is
        # refused by that start before any of the app's code runs.
        files_tmp = f"/run/user/{uid}/app-tmp/{files_unit.removesuffix('.service')}"
        rc_t1, _ = rcrun(f"test -d {files_tmp}", timeout=60)
        rc_s, o_s = rcrun(f"{mgr} systemctl --user stop {files_unit}", timeout=60, lines=3)
        end, f10c = time.time() + 15, {}
        while time.time() < end:
            f10c = files_state()
            if not f10c.get("owner_pid") and not f10c.get("procs", "").strip() and f10c.get("ActiveState") == "inactive":
                break
            time.sleep(1)
        rc_t2, _ = rcrun(f"test ! -e {files_tmp}", timeout=60)
        checks8["Files' temporary folder is gone once its unit is stopped"] = rc_t1 == 0 and rc_t2 == 0
        stopped10 = (rc_s == 0 and not f10c.get("owner_pid") and not f10c.get("procs", "").strip()
                     and f10c.get("ActiveState") == "inactive" and f10c.get("windows_ok") is True and f10c["windows"] == [])
        ev10.append(f"--- Files stopped (rc {rc_s})\n{o_s}\n--- then: {f10c}")
        ok_c, t_refused = g10_call("Files not running")
        end, f10d = time.time() + 10, {}
        while time.time() < end:
            f10d = files_state()
            if f10d.get("ActiveState") == "active" and f10d.get("owner_pid") and f10d.get("owner_pid") == f10d.get("MainPID"):
                break
            time.sleep(1)
        pid_10 = f10d.get("MainPID", "")
        started10 = (f10d.get("ActiveState") == "active" and bool(pid_10) and pid_10 not in ("0", pid_2)
                     and f10d.get("owner_pid") == pid_10)
        ev10.append(f"--- after the call, the unit: {f10d}")
        quiet_c, _ = g10_no_window("Files not running")
        checks10["Files not running: the bus starts its unit for the sandboxed Activate, refused as Sandboxed, no window"] = (
            stopped10 and ok_c and started10 and quiet_c)
        # What the start does then, recorded: 15 s and 75 s after the refusal.
        for at in (15, 75):
            time.sleep(max(0, t_refused + at - time.time()))
            ev10.append(f"--- {at} s after the refusal (recorded): {files_state()}")
        _, fj10 = v.run(f"journalctl -b _UID={uid} _SYSTEMD_USER_UNIT={files_unit} --no-pager -o cat | "
                        f"grep -a -E 'kit: a launch|refused|Sandboxed' | cut -c1-260 | tail -8", timeout=60)
        ev10.append(f"--- Files' journal on the refusals (recorded)\n{fj10}")

        # Then the session's own Activate, as G8 sends it: taken.
        rc_e, o_e = rcrun(f"{mgr} busctl --user --timeout=10 call com.rougeos.Files /com/rougeos/Files "
                          f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=60, lines=3)
        # rcrun's output: the line rc=N, then the command's (none for an
        # empty reply, and then no line break after rc=N either).
        m_e = re.fullmatch(r"\s*rc=\d+(?:\n(.*))?", o_e, re.S)
        reply_e = (m_e.group(1) or "").strip() if m_e else None
        end, f10e = time.time() + 30, {}
        while time.time() < end:
            f10e = files_state()
            if f10e["windows_ok"] and f10e["windows"]:
                break
            time.sleep(2)
        checks10["the session's own Activate is taken: an empty reply, one window"] = (
            rc_e == 0 and reply_e == "" and f10e["windows_ok"] and len(f10e["windows"]) == 1
            and f10e.get("ActiveState") == "active" and bool(f10e.get("MainPID"))
            and f10e.get("owner_pid") == f10e.get("MainPID"))
        ev10.append(f"--- the session's Activate (rc {rc_e}), reply {reply_e!r}\n{o_e}\n--- then: {f10e}")
        rc_x, o_x = rcrun(f"rm -f {grant10}; test ! -e {grant10}", timeout=60)
        checks10["the grant file removed"] = rc_x == 0
        ev10.append(f"--- G10 took {round(time.time() - t10)} s")

        g8_folders(v, u, checks8, ev8)

        # G8, a cold start of Files with its launch traced (T633, kit T590):
        # its unit stopped, then the session's Activate, for which the bus
        # starts the unit, with KIT_TRACE_LAUNCH=1 in the user's manager for
        # that start only. The framework (kit/crates/backend-rune, launches.rs)
        # then writes on the app's log first-commit (the first batch with
        # content applied to the open window) and first-frame (the frame that
        # put it on screen), each with `ms` from KIT_LAUNCHED_AT, which
        # launch.mjs sets in launch(): the unit's fork, the kit-react script
        # and Node's own start come before it and are not in the figure. At
        # 96c35739 one window can write each line twice, under a millisecond
        # apart (seen in base run 51263598847); the first of each is printed.
        # Cold is the process only: Files ran before in this boot, so its
        # files are in the page cache.
        # No process of Files before this one had the variable, so every
        # trace-launch line of the unit in this boot is this start's. The two
        # figures are recorded, not judged: under software rendering in a VM
        # they say little; the window is judged, as the other launches'.
        t_cold = time.time()
        prev_pid = f10e.get("MainPID", "")
        rc_ce, o_ce = rcrun(f"{mgr} systemctl --user set-environment KIT_TRACE_LAUNCH=1", timeout=60, lines=3)
        rc_cs, o_cs = rcrun(f"{mgr} systemctl --user stop {files_unit}", timeout=60, lines=3)
        end, f_cs = time.time() + 15, {}
        while time.time() < end:
            f_cs = files_state()
            if not f_cs.get("owner_pid") and not f_cs.get("procs", "").strip() and f_cs.get("ActiveState") == "inactive":
                break
            time.sleep(1)
        stopped_c = (rc_ce == 0 and rc_cs == 0 and not f_cs.get("owner_pid") and not f_cs.get("procs", "").strip()
                     and f_cs.get("ActiveState") == "inactive")
        rc_ca, o_ca = rcrun(f"{mgr} busctl --user --timeout=30 call com.rougeos.Files /com/rougeos/Files "
                            f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=90, lines=3)
        end, f_ca = time.time() + 30, {}
        while time.time() < end:
            f_ca = files_state()
            if f_ca["windows_ok"] and f_ca["windows"]:
                break
            time.sleep(2)
        pid_c = f_ca.get("MainPID", "")
        checks8["a cold start: the session's Activate with Files stopped opens one window, in a new process"] = (
            stopped_c and rc_ca == 0 and f_ca["windows_ok"] and len(f_ca["windows"]) == 1
            and f_ca.get("ActiveState") == "active" and pid_c not in ("", "0", prev_pid)
            and f_ca.get("owner_pid") == pid_c and f_ca.get("procs", "").split() == [pid_c])

        def traced():
            """The unit's trace-launch lines in this boot, each a dict."""
            _, o = v.run(f"journalctl -b _UID={uid} _SYSTEMD_USER_UNIT={files_unit} --no-pager -o cat | "
                         f"grep -a -F '\"event\":\"trace-launch\"' | cut -c1-300 | tail -60", timeout=60)
            got = []
            for line in o.splitlines():
                try:
                    j = json.loads(line[line.index("{"):])
                except ValueError:
                    continue
                if isinstance(j, dict) and j.get("event") == "trace-launch":
                    got.append(j)
            return got
        # The lines are waited for up to 30 s after the window was read
        # (the journal takes a stream's lines a little after they are written).
        end, trace_c = time.time() + 30, []
        while True:
            trace_c = traced()
            if any(t.get("what") == "first-frame" for t in trace_c) or time.time() >= end:
                break
            time.sleep(2)
        # Then as many starts as fit in two minutes, beside as many of the
        # Files main last published, on this machine (T704): one figure of a
        # VM says little, and one machine's figures say nothing of another's.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "first-frame-guest.py"), "/run/g7/first-frame-guest.py")
        disk_c = "/dev/disk/by-id/virtio-mainfiles" if main_disk else ""
        _, o = v.run(f"python3 -I /run/g7/first-frame-guest.py {u} 120 {disk_c} 2>&1 | tail -1", timeout=600)
        try:
            five = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            five = {"failed": o[-1500:]}
        five_c = [f"--- Files' first frame, starts taking turns, ms from the launcher's start (recorded, not judged); main's: {main_was}"]
        for side in ("image", "main"):
            r = five.get(side)
            if r:
                five_c.append(f"{side} ({r['commit']}): {len(r['frames'])} starts, median {r.get('median')}, worst {r.get('worst')}, "
                              f"drawn on {sorted(r['on'])}, one start before them {r['uncounted']}"
                              + (f", {r['made again']} made again (its figure not readable)" if r.get("made again") else "")
                              + f"\n  frames: {r['frames']}\n  medians of the traced steps, and of the processor time: {r['steps']}")
        if all((five.get(x) or {}).get("median") for x in ("image", "main")):
            times_main = five["image"]["median"] / five["main"]["median"]
            five_c.append(f"the image's median is {times_main:.2f} times main's"
                          + (": FINDING, over the limit of 1.10" if times_main > 1.10 else ", within the limit of 1.10"))
        else:
            five_c.append("FINDING: no comparison with main's was made")
        five_c += [f"{k}: {five[k]}" for k in ("failed", "not put back", "seconds") if k in five]
        print("\n".join(five_c), flush=True)
        rc_cu, _ = rcrun(f"{mgr} systemctl --user unset-environment KIT_TRACE_LAUNCH", timeout=60, lines=3)

        # The launcher (T972): a person's first press after signing in is
        # likely its key. Here, in the second session, where Files can be
        # started as at sign-in, with no window, and be the app that is typed
        # for: the only app of ours with a desktop entry.
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "launcher-guest.py"), "/run/g7/launcher-guest.py")
        v.run(f"{mgr} systemctl --user restart {files_unit}", timeout=60)
        end = time.time() + 30
        while time.time() < end and any(w.get("app_id") == "com.rougeos.Files" for w in windows()):
            time.sleep(1)

        def launcher_state():
            _, t = v.run(f"{mgr} python3 -I /run/g7/launcher-guest.py 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"error": t.strip()[-300:]}
        c, seen_l, ms = launcher_steps(
            launcher_state, lambda keys: qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}] for k, down in keys]),
            lambda n: screendump(qsock, n), "com.rougeos.Files", "files")
        checks.update(c)
        # What the shell's programs were given, as on a person's computer: the
        # test's kinder environment hid that no Flatpak app could be opened (T1284).
        _, t = v.run(f"for p in $(pgrep -P $(pgrep -o -u {uid} -f '^{ours}')); do tr '\\0' '\\n' < /proc/$p/environ | "
                     "sed -n 's/=.*//p' | sort | tr '\\n' ' '; echo; done", timeout=30)
        given = [line.split() for line in t.splitlines() if line.strip()]
        checks["the shell's programs have no variable that names Flatpak's folders"] = bool(given) and not any(
            n == "XDG_DATA_DIRS" or n.startswith("FLATPAK_") for names in given for n in names)
        ev.append(f"--- the variables of each program of the shell:\n{t.strip()}")
        # Without that line the compositor takes no word of a question, and
        # nobody could answer one: no app that asks would start (G38).
        rc_q, _ = v.run("grep -q '^questions = ' /usr/share/rouge/shell.d/shell.shell", timeout=30)
        checks["the shell's piece names the surface of the system's questions"] = rc_q == 0
        _, t = v.run("grep -E '^(launcher|switcher|questions) ' /usr/share/rouge/shell.d/shell.shell", timeout=30)
        ev.append(f"--- the surfaces that the shell's piece names:\n{t.strip()}\n--- the launcher\n" + "\n".join(seen_l)
                  + f"\n--- from the key to the panel's first frame on the screen, ms (recorded, not judged; no graphics card here): {ms}")
        print(f"launcher: ms from the key to its first frame (no graphics card): {ms}", flush=True)

        # G8, the session's compositor killed four times (T1032, kit T574). Its
        # unit's own limit, three starts in 180 s, would end the session at the
        # fourth (G5): it is lifted for this step. It stands by itself: it waits
        # for the session to be in front with its compositor up, and leaves it
        # so, whatever comes before it or after it.
        t_fo = time.time()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "follows-session-guest.py"),
                  "/run/g7/follows-session-guest.py")
        v.run("d=/run/systemd/system/rouge-session@.service.d; mkdir -p $d && "
              "printf '[Unit]\\nStartLimitIntervalSec=0\\n' > $d/90-g8-no-limit.conf && systemctl daemon-reload", check=True)
        _, o = v.run(f"{mgr} python3 -I /run/g7/follows-session-guest.py /run/g7/windows.py 2>&1 | tail -1", timeout=400)
        try:
            fo = json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            fo = {"failed": o[-1500:]}
        kills = fo.get("kills") or []
        checks8["the session is in front with its compositor up, before those kills and after"] = (
            fo.get("in front before") is True and fo.get("in front after") is True)
        checks8["the compositor killed four times in a minute: Files stops and comes back with the session each time"] = (
            len(kills) == 4 and all(k["followed"] for k in kills) and fo.get("took_s", 99) < 60)
        checks8["then a launch opens its window"] = fo.get("launch", [1])[0] == 0 and fo.get("window") is True
        checks8["without the two lines, the unit's and the base's, the same reading fails"] = (
            len(fo.get("lines") or []) == 2 and len(fo.get("base lines") or []) == 2 and fo.get("copy in use") is True and (fo.get("without") or {}).get("followed") is False)
        # How Files ended at that last kill, by its own unit's run (T1522).
        ending = fo.get("ending") or {}
        inv, gone = str(ending.get("invocation", "")), str(ending.get("pid", 0))
        _, ended = v.run(f"journalctl -b _PID={gone} + USER_INVOCATION_ID={inv} --no-pager -o cat | "
                         "grep -a -E 'OS windowing error|Main process exited' | cut -c1-300 | head -6", timeout=60)
        _, dumps = v.run(f"journalctl -b -q COREDUMP_USER_UNIT={files_unit} --no-pager -o cat | cut -c1-200 | head -5",
                         timeout=60)
        checks8["a window open and the compositor gone, Files ends by itself with status 1 and says why"] = (
            ending.get("window") is True and gone != "0" and "OS windowing error" in ended
            and "code=exited, status=1/FAILURE" in ended)
        checks8["no core dump of Files in this boot"] = not dumps.strip()
        ev8.append(f"--- how Files ended with a window open (pid {gone}):\n{ended}\n--- its core dumps: {dumps.strip() or 'none'}")
        if dumps.strip():
            ev8.append(f"--- the crash:\n{last_words(v, files_unit)}")
        v.run("rm -rf /run/systemd/system/rouge-session@.service.d; systemctl daemon-reload")
        ev8.append(f"--- the compositor killed four times, then once without the two lines ({round(time.time() - t_fo)} s): "
                   f"{json.dumps(fo)}")

        def trace_ms(what):
            ms = [t.get("ms") for t in trace_c if t.get("what") == what]
            return f"{ms[0]} ms" if ms and isinstance(ms[0], (int, float)) else "not seen"
        ev8.append(f"--- a cold start (T633): KIT_TRACE_LAUNCH set (rc {rc_ce}), the unit stopped (rc {rc_cs}): {f_cs}"
                   f"\n--- Activate (rc {rc_ca})\n{o_ca}\n--- then: {f_ca}"
                   f"\n--- the cold start's launch trace (recorded, not judged): first-commit {trace_ms('first-commit')}, "
                   f"first-frame {trace_ms('first-frame')}, from the launcher's start\n"
                   + "\n".join(five_c) +
                   f"\n--- its trace-launch lines: {json.dumps(trace_c)}"
                   f"\n--- KIT_TRACE_LAUNCH unset (rc {rc_cu}); the cold start took {round(time.time() - t_cold)} s")

        # G17: rouge-power (T601), before G15 switches console and back.
        t17 = time.time()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "power-guest.py"), "/run/g7/power-guest.py")
        _, o = v.run(f"python3 -I /run/g7/power-guest.py {u} 2>&1 | tail -1", timeout=120)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks17 = {str(k): x is True for k, x in r["checks"].items()}
            ev17.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            ev17.append(f"no result from the guest:\n{o[-3000:]}")
        ev17.append(f"--- G17 took {round(time.time() - t17)} s")

        # G15: the power modes, last, as it goes to the console and back.
        t15 = time.time()
        push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "power-modes-guest.py"), "/run/g7/power-modes-guest.py")
        _, o = v.run(f"python3 -I /run/g7/power-modes-guest.py {u} 2>&1 | tail -1", timeout=600)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks15 = {str(k): x is True for k, x in r["checks"].items()}
            ev15.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            ev15.append(f"no result from the guest:\n{o[-3000:]}")
        ev15.append(f"--- G15 took {round(time.time() - t15)} s")
        # X1 to X3: an X server of its own for each X11 app.
        x11_apps(v, qsock, u, checks_x, ev_x)
        # G22: the locks of our services that run by now, the session's included.
        t22 = time.time()
        here = os.path.dirname(os.path.abspath(__file__))
        push_file(v, os.path.join(here, "unit-locks-guest.py"), "/run/g7/unit-locks-guest.py")
        push_file(v, os.path.join(here, "..", "tools", "run-not-yet"), "/run/g7/run-not-yet")
        _, o = v.run(f"python3 -I /run/g7/unit-locks-guest.py --not-yet /run/g7/run-not-yet --user {u} "
                     "> /run/g7/locks 2>&1; tail -1 /run/g7/locks", timeout=120)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks22 = {str(k): x is True for k, x in r["checks"].items()}
            checks22["the network's two were looked at"] = (
                {"NetworkManager.service", "wpa_supplicant.service"} <= set(r["seen"]["system"]["names"]))
            ev22.append(json.dumps(r["seen"], indent=1)[:20000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            # Only the last line: this log is public.
            ev22.append("no result from the guest (its output is in /run/g7/locks)")
        ev22.append(f"--- G22 took {round(time.time() - t22)} s")
        # T1806: an app that is open at a sign-out is open again after the next sign-in, with no
        # press, behind the window that was in front. Here the tests' Flatpak app behind Files.
        def is_files(w):
            return w.get("app_id") == "com.rougeos.Files" and w.get("mapped")

        def is_test_app(w):
            return (w.get("sandbox") or {}).get("app") == "org.rouge.Test.Wayland" and w.get("mapped")
        both = {"Files": is_files, "the tests' app": is_test_app}
        # The desktop brings back only what a person has seen (T2165), and a program that no press
        # started opens behind the window with the keyboard: Files, larger, would hide it whole.
        # So Files closes first, the app comes in front, and then Files opens again.
        qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}]
                   for k, down in (("ctrl", True), ("w", True), ("w", False), ("ctrl", False))])
        end = time.time() + 20
        while time.time() < end and any(is_files(w) for w in windows()):
            time.sleep(1)
        alone = windows()
        rc_z, o_z = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice "
                          f"--unit=app-org.rouge.Test.Wayland@7e57.service "
                          f"flatpak run org.rouge.Test.Wayland shm --size 480x300 --seconds 180", timeout=90, lines=3)
        wait_windows({"the tests' app": is_test_app}, seconds=60)
        # It counts from a frame at rest, and the record is written a moment later.
        time.sleep(4)
        windows_file = f"/home/{u}/config/xdg/state/rouge-compositor/windows.json"
        _, kept = v.run(f"python3 -I -c 'import json; print([e.get(\"app\") or e for e in json.load(open(\"{windows_file}\"))[\"entries\"]])' 2>&1 | cut -c1-600")
        ev.append(f"--- windows before the tests' app: {json.dumps([w.get('app_id') for w in alone])}; what the desktop would open again once it was seen: {kept}")
        rcrun(f"{mgr} busctl --user --timeout=30 call com.rougeos.Files /com/rougeos/Files "
              f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=90, lines=3)
        _, ws = wait_windows(both, seconds=60)
        front = next((w for w in ws if is_files(w)), None)
        free = uncovered(front.get("frame") or front, [w.get("frame") or w for w in ws if w is not front and w.get("mapped")]) if front else []
        if free:
            press(qsock, *free[0])
            time.sleep(2)
        left = windows()
        checks["before the sign-out, Files is in front of the tests' app"] = (
            rc_z == 0 and any(is_test_app(w) for w in left) and [w.get("app_id") for w in left if w.get("focused")] == ["com.rougeos.Files"])
        ev.append(f"--- the tests' app started (rc {rc_z}) {o_z}; pressed on Files at {free[:1]}; windows before the sign-out: {json.dumps(left)[:3000]}")

        # The sign-out with the session running, as a person does it (T1136).
        rc2 = person_times.until_screen_changes(v, qsock, f"rouge-accounts signout {u} > /run/g7/so 2>&1",
                                                person_times.SIGNOUT)
        _, so = v.run("tail -3 /run/g7/so | cut -c1-300")
        checks["sign-out"] = rc2 == 0
        ev.append(f"--- sign-out with the session running (rc {rc2})\n{so}")

        t_again = time.time()
        rc_in, o_in = rcrun(f"PASSWORD='{password}' rouge-accounts signin {u}", timeout=300, lines=3)
        rc_s, o_s = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        wait_windows(both, seconds=90)
        time.sleep(4)
        back = windows()
        at = {n: [i for i, w in enumerate(back) if t(w)] for n, t in both.items()}
        focused = [w.get("app_id") for w in back if w.get("focused")]
        # The list is from the back to the front.
        checks["after the next sign-in, the tests' app is open again with no press, behind Files"] = (
            rc_in == 0 and rc_s == 0 and [len(at[n]) for n in both] == [1, 1]
            and at["the tests' app"][0] < at["Files"][0] and focused == ["com.rougeos.Files"])
        ev.append(f"--- signed in again (rc {rc_in}, {rc_s})\n{o_in}\n{o_s}\nwindows: {json.dumps(back)[:3000]}")
        _, said = v.run("journalctl -b -o cat --no-pager _COMM=rouge-composito _COMM=rouge-compositor --since=-3min "
                        "| grep -i 'last session\\|come back\\|comes back' | tail -5 | cut -c1-300")
        ev.append(f"--- what the desktop says of it: {said}")

        # T1796: an account starts with Control as the key for shortcuts where no Mac's keyboard is
        # there, as in this machine. In our apps, with W, it closes Files' window.
        qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}]
                   for k, down in (("ctrl", True), ("w", True), ("w", False), ("ctrl", False))])
        end = time.time() + 20
        while time.time() < end and any(is_files(w) for w in windows()):
            time.sleep(1)
        ok_w, shut, error = windows_checked()
        checks["Control with W, the key for shortcuts in our apps here, closes Files' window"] = (
            focused == ["com.rougeos.Files"] and ok_w and not any(is_files(w) for w in shut))
        ev.append(f"--- after Control and W: {json.dumps(shut)[:2000]} {error}")
        ev.append(f"--- from the second sign-in to here: {round(time.time() - t_again)} s")

        # T131: the system's emoji font. A sandboxed app is given ours too, and a picture
        # to look at: a line with an emoji and one without, in Files and in a GTK window.
        for name in ("emoji-sandbox.sh", "emoji-lines.sh"):
            push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), name), f"/run/g7/{name}")
        v.run("chmod 644 /run/g7/emoji-sandbox.sh /run/g7/emoji-lines.sh", check=True)
        # As a unit of the person's manager, the script on its standard input.
        rc_e, o_e = rcrun(f"{mgr} systemd-run --user --pipe --wait --quiet --collect --slice=app.slice "
                          f"--unit=app-org.rouge.Test.Wayland@7e59.service "
                          f"flatpak run --command=bash org.rouge.Test.Wayland -s < /run/g7/emoji-sandbox.sh",
                          timeout=120, lines=3)
        checks["a sandboxed app is given our emoji font for emoji"] = (
            rc_e == 0 and f"emoji=/run/host/fonts/noto-emoji/NotoColorEmoji.ttf|{EMOJI_VERSION}" in o_e)
        ev.append(f"--- the sandbox's emoji font (rc {rc_e})\n{o_e}")
        rc_l, o_l = rcrun(f"{mgr} bash /run/g7/emoji-lines.sh /home/{u}/files/Emoji", timeout=120, lines=3)

        def is_gtk(w):
            return "zenity" in str(w.get("app_id", "")).lower() and w.get("mapped")
        _, ws = wait_windows({"Files": is_files, "GTK": is_gtk}, seconds=60)
        time.sleep(5)
        screendump(qsock, "G7-emoji")
        with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as t:
            t.write(G7_SCALE)
        push_file(v, t.name, "/run/g7/scale.py")
        os.unlink(t.name)
        g7_scale_and_back(windows, lambda to: rcrun(f"{mgr} python3 /run/g7/scale.py {to}", timeout=60, lines=1), checks, ev)
        checks["Files and a GTK window stand for the picture of emoji (G7-emoji.png)"] = (
            rc_l == 0 and any(is_files(w) for w in ws) and any(is_gtk(w) for w in ws))
        ev.append(f"--- Files and GTK with the two lines (rc {rc_l}) {o_l}; windows: {json.dumps(ws)[:2000]}")
        # Files and the tests' app stand over the GTK window: a second picture once Files' window is
        # closed and the tests' app is ended.
        qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}]
                   for k, down in (("ctrl", True), ("w", True), ("w", False), ("ctrl", False))])
        end = time.time() + 20
        while time.time() < end and any(is_files(w) for w in windows()):
            time.sleep(1)
        rc_k, o_k = rcrun(f"{mgr} flatpak kill org.rouge.Test.Wayland", timeout=60, lines=3)
        end = time.time() + 20
        while time.time() < end and any(is_test_app(w) for w in windows()):
            time.sleep(1)
        time.sleep(3)
        screendump(qsock, "G7-emoji-gtk")
        ok_g, ws, error = windows_checked()
        checks["the GTK window stands alone for its picture (G7-emoji-gtk.png)"] = (
            ok_g and [is_gtk(w) for w in ws if w.get("mapped")] == [True])
        ev.append(f"--- the tests' app ended (rc {rc_k}) {o_k}; windows for the GTK picture: {json.dumps(ws)[:2000]} {error}")

        # G34 (T515): the apps that come with the image, from its own installation.
        t34 = time.time()
        core, sample = "/usr/share/rouge/flatpak/core", "com.rougeos.TestSample"
        rc_a, o_a = rcrun(f"{mgr} flatpak list --app --columns=application,installation", timeout=60)
        checks34["flatpak list names the sample app in the image's installation"] = (
            rc_a == 0 and re.search(rf"^{re.escape(sample)}\s+.*rouge", o_a, re.M) is not None)
        # As the desktop's portal asks, which reads an app's right to save from it (T2404): with no
        # installation named, Flatpak has to find the image's by itself.
        rc_n, o_n = rcrun(f"{mgr} flatpak info {sample}", timeout=60, lines=20)
        rc_p, o_p = rcrun(f"{mgr} flatpak info --show-permissions {sample}", timeout=60, lines=20)
        checks34["flatpak info finds it in the image's installation"] = (
            rc_n == 0 and re.search(r"Installation:.*rouge", o_n) is not None)
        checks34["flatpak info says what it may do"] = rc_p == 0 and "[Context]" in o_p and "wayland" in o_p
        # T2851: the apps service gives the image's apps by their names, not their ids.
        push_file(v, os.path.join(here, "software-guest.py"), "/run/g7/software-guest.py")
        rc_m, o_m = rcrun(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no "
                          "python3 -I /run/g7/software-guest.py named", timeout=120, lines=3)
        said = re.search(r"^\{.*\}", o_m, re.M)
        names = json.loads(said.group(0)) if said else {}
        checks34["the apps service names Cosmos \"Cosmos\", the store \"Software\", Notes \"Notes\", Terminal \"Terminal\" "
                 "and Preview \"Preview\""] = (
            rc_m == 0 and names.get("com.rougeos.Cosmos") == "Cosmos" and names.get("com.rougeos.Store") == "Software"
            and names.get("com.rougeos.Notes") == "Notes" and names.get("com.rougeos.Terminal") == "Terminal"
            and names.get("com.rougeos.Preview") == "Preview")
        ev34.append(f"--- the image's apps by name (rc {rc_m})\n{o_m}")
        # Word for word what the save dialog asks (desktop/portal/src/dialogs/entry.rs, T2410),
        # the architecture and branch from the entry's line. The sample's rights open no folder
        # of the person's, so Home and a folder in it are both hidden to it.
        _, o_e = v.run(f"grep -m1 ^Exec= {core}/exports/share/applications/{sample}.desktop | cut -c1-300")
        words = o_e.split()
        arch = [w for w in words if w.startswith("--arch=")][:1]
        branch = [w.removeprefix("--branch=") for w in words if w.startswith("--branch=")][:1]
        rc_d, o_d = rcrun(f"{mgr} mkdir -p /home/{u}/files/Ordinary", timeout=60, lines=3)
        rows_asked = []
        for folder in (f"/home/{u}/files", f"/home/{u}/files/Ordinary"):
            question = " ".join(["flatpak info", f"--file-access={folder}", *arch, "--", sample, *branch])
            rc_q, o_q = rcrun(f"{mgr} {question}", timeout=60, lines=3)
            rows_asked.append((question, rc_q, o_q))
        checks34["flatpak info says, as the save dialog asks it, that the person's folders are hidden from it"] = (
            rc_d == 0 and bool(arch) and bool(branch)
            and all(rc == 0 and re.search(r"^hidden\r?$", o, re.M) is not None for _, rc, o in rows_asked))
        rc_u, o_u = rcrun(f"{mgr} flatpak uninstall --installation=rouge -y --noninteractive {sample}", timeout=90)
        checks34["a person cannot remove it"] = rc_u != 0 and v.run(f"test -d {core}/app/{sample}/current/active/files")[0] == 0
        _, o_i = v.run(f"stat -c '%i %h' /usr/lib/*-linux-gnu/libc.so.6 {core}/runtime/org.freedesktop.Platform/*/26.08/active/files/lib/*-linux-gnu/libc.so.6")
        inodes = [l.split() for l in o_i.splitlines() if re.fullmatch(r"\d+ \d+", l.strip())]
        checks34["the Platform's C library and /usr's are one file"] = len(inodes) == 2 and inodes[0] == inodes[1] and int(inodes[0][1]) >= 2
        _, o_c = v.run(f"cd {core} && for s in '-links +1' '-links 1'; do find app runtime -type f $s -printf '%s\\n' | "
                       "awk -v k=\"$s\" '{n++; b+=$1} END {print k\": \"n+0\" files, \"b+0\" bytes\"}'; done; "
                       "find . -type f -exec cat {} + > /dev/null && echo all-read; findmnt -n -o FSTYPE,OPTIONS / | cut -c1-200", timeout=600)
        # What a download still carries a second time, for a person to read: no check.
        _, o_big = v.run(f"cd {core} && find app runtime -type f -links 1 -printf '%s %p\\n' | sort -rn | head -10 | cut -c1-220", timeout=300)
        checks34["every file of the installation reads"] = "all-read" in o_c
        rc_r, o_r = rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit=app-{sample}@7e34.service "
                          f"flatpak run {sample}", timeout=90, lines=3)

        def is_sample(w):
            return (w.get("sandbox") or {}).get("app") == sample and w.get("mapped")
        seen, ws = wait_windows({"the sample app": is_sample}, seconds=90)
        checks34["it opens its window from the image"] = rc_r == 0 and seen["the sample app"]
        time.sleep(4)
        # Through the person's manager, as the app's own start: its HOME is the person's folder,
        # where Flatpak makes the app's ~/.var. `mgr`'s HOME is the account's, which is read-only.
        rc_f, o_f = rcrun(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no "
                          f"flatpak run --command=sh {sample} -c 'find \"$XDG_CACHE_HOME/fontconfig\" -type f 2>/dev/null | wc -l'",
                          timeout=90, lines=3)
        checks34["its first start built no font cache"] = rc_f == 0 and re.search(r"^0$", o_f, re.M) is not None
        rcrun(f"{mgr} flatpak kill {sample}", timeout=60, lines=3)
        # Then as a person starts it, by its name in the launcher (T2404), whose programs have no
        # variable that names Flatpak's folders. The picture is taken with the name typed, for its
        # icon to be looked at.
        end = time.time() + 30
        while time.time() < end and any(is_sample(w) for w in windows()):
            time.sleep(1)
        # A window left over would pass for one that the launcher opened.
        read, left, _ = windows_checked()
        gone = read and not any(is_sample(w) for w in left)

        def panel_until(ok):
            end = time.time() + 15
            while True:
                s = launcher_state().get("launcher") or {}
                if ok(s) or time.time() >= end:
                    return bool(ok(s))
                time.sleep(0.25)

        def press_named(*names):
            qmp_input([[{"type": "key", "data": {"down": d, "key": {"type": "qcode", "data": k}}}] for k, d in names])
        press_named(("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
        listed = panel_until(lambda s: s.get("open"))
        press_named(*[(k, d) for k in "sample" for d in (True, False)])
        time.sleep(1)
        screendump(qsock, "G7-launcher-sample")
        press_named(("ret", True), ("ret", False))
        seen_s, ws = wait_windows({"the sample app": is_sample}, seconds=60)
        checks34["with no window of it left, its name typed in the launcher and Return opens it"] = (
            gone and listed and seen_s["the sample app"])
        if not seen_s["the sample app"] and (launcher_state().get("launcher") or {}).get("open"):
            press_named(("esc", True), ("esc", False), ("esc", True), ("esc", False))
        rcrun(f"{mgr} flatpak kill {sample}", timeout=60, lines=3)
        ev34.append(f"--- list (rc {rc_a})\n{o_a}\n--- info (rc {rc_n})\n{o_n}\n--- its permissions (rc {rc_p})\n{o_p}\n"
                    f"--- its entry's line: {o_e}\n" + "".join(f"--- {q} (rc {rc})\n{o}\n" for q, rc, o in rows_asked) +
                    f"--- uninstall (rc {rc_u})\n{o_u}\n--- inodes\n{o_i}\n--- the installation\n{o_c}\n--- its ten largest files that are no links\n{o_big}\n"
                    f"--- start (rc {rc_r}) {o_r}; windows: {json.dumps(ws)[:2000]}\n--- its caches (rc {rc_f})\n{o_f}\n"
                    f"--- took {round(time.time() - t34)} s")

        # G34 (T515, D403): the step at sign-in that removes an account's older copy, in an
        # account made for it and wiped after it (os/tests/core-apps-signin-guest.py).
        t_sweep = time.time()
        row_pw = f"sweeprow-{random.getrandbits(32):08x}"
        rc_1, o_1 = rcrun(f"NEWPASSWORD='{row_pw}' rouge-accounts create sweeprow --size 1G", timeout=300, lines=3)
        rc_2, o_2 = rcrun(f"PASSWORD='{row_pw}' rouge-accounts signin sweeprow", timeout=300, lines=3)
        push_file(v, os.path.join(here, "core-apps-signin-guest.py"), "/run/g7/core-apps-signin-guest.py")
        _, o_s = v.run("python3 -I /run/g7/core-apps-signin-guest.py sweeprow > /run/g7/sweeprow 2>&1; tail -1 /run/g7/sweeprow",
                       timeout=900)
        try:
            r = json.loads(o_s.strip().splitlines()[-1])
            checks34.update({str(k): x is True for k, x in r["checks"].items()})
            ev34.append("\n".join(str(line)[:1500] for line in r["seen"]))
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            checks34["the rows of the step at sign-in gave their result"] = False
            ev34.append(f"--- no result from the guest (rc {rc_1} {o_1}; rc {rc_2} {o_2}; its output is in /run/g7/sweeprow)")
        rcrun("rouge-accounts signout sweeprow; rouge-accounts wipe sweeprow", timeout=300, lines=3)
        ev34.append(f"--- the step at sign-in took {round(time.time() - t_sweep)} s")

        # T2387: Settings, an app of the image that lives only while it has a window: opened by
        # its name in the launcher and by its name on the session's bus, each time in its own
        # unit, and gone with that window. Its picture is for a person to look at: nothing here
        # reads the words on it. On a machine with no battery the page says "No battery detected".
        t_set = time.time()
        set_id, set_unit = "com.rougeos.Settings", "app-com.rougeos.Settings.service"

        def set_state():
            _, o = v.run(
                f"{mgr} systemctl --user show -p ActiveState -p Slice -p MainPID {set_unit}; "
                f"echo owner=$({mgr} busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus "
                f"GetConnectionUnixProcessID s {set_id} 2>&1 | cut -c1-200); "
                f"g=$({mgr} systemctl --user show -P ControlGroup {set_unit}); "
                "[ -n \"$g\" ] && for p in $(cat /sys/fs/cgroup$g/cgroup.procs 2>/dev/null); do "
                "echo proc=$(tr '\\0' ' ' < /proc/$p/cmdline | cut -c1-200); done", timeout=60)
            st = dict(re.findall(r"^(\w+)=(.*)$", o, re.M))
            st["procs"] = re.findall(r"^proc=(.*)$", o, re.M)
            ok, ws, _ = windows_checked()
            st["windows_ok"] = ok
            st["windows"] = [w for w in ws if w.get("app_id") == set_id and w.get("mapped")]
            return st

        def set_until(ok, seconds):
            end = time.time() + seconds
            while True:
                st = set_state()
                if ok(st) or time.time() >= end:
                    return st
                time.sleep(1)

        def set_up(st):
            main = st.get("MainPID", "0")
            return (len(st["windows"]) == 1 and st.get("ActiveState") == "active"
                    and st.get("Slice") == "app.slice" and main != "0" and st.get("owner") == f"u {main}")

        def set_open(st):
            return set_up(st) and bool(st["windows"][0].get("focused"))

        def set_gone(st):
            return st["windows_ok"] and not st["windows"] and st.get("ActiveState") == "inactive" and not st["procs"]

        def set_keys(*keys):
            qmp_input([[{"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": k}}}] for k, down in keys])

        def set_close():
            set_keys(("ctrl", True), ("w", True), ("w", False), ("ctrl", False))
            return set_until(set_gone, 30)

        set_keys(("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
        time.sleep(1)
        set_keys(*[(k, down) for k in "settings" for down in (True, False)])
        time.sleep(1)
        set_keys(("ret", True), ("ret", False))
        st = set_until(set_open, 60)
        checks["Settings, typed in the launcher, opens one window with the keyboard, in its unit in app.slice"] = set_open(st)
        ev.append(f"--- Settings from the launcher: {json.dumps(st)[:2000]}")
        if not st["windows"]:
            # A panel that found nothing is still up.
            set_keys(("esc", True), ("esc", False))
        was_open = set_open(st)
        # For its first readings to arrive.
        time.sleep(4)
        st = set_state()
        screendump(qsock, "G7-settings")
        checks["Settings asks this machine for its power readings (kit-system power in its unit)"] = any(
            re.search(r"(^|/)kit-system power\b", p) for p in st["procs"])
        ev.append(f"--- Settings' processes: {st['procs']}")
        st = set_close()
        checks["Settings ends with its last window"] = was_open and set_gone(st)
        ev.append(f"--- Settings after Control and W: {json.dumps(st)[:2000]}")
        # A call on the bus carries no press of a person's, so the desktop does not
        # give the new window the keyboard. A press on its title bar does, and
        # only then are the keys that close it pressed.
        rc_s, o_s = rcrun(f"{mgr} busctl --user --timeout=30 call {set_id} /com/rougeos/Settings "
                          f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=60, lines=3)
        set_until(set_up, 30)
        time.sleep(4)
        st = set_state()
        checks["Settings opens by its name on the session's bus, and does not take the keyboard"] = (
            rc_s == 0 and set_up(st) and not st["windows"][0].get("focused"))
        keyboard = [w.get("app_id") for w in windows() if w.get("focused")]
        ev.append(f"--- Settings by the bus (rc {rc_s}) {o_s}: {json.dumps(st)[:2000]}\n--- the keyboard then: {keyboard}")
        if len(st["windows"]) == 1:
            w = st["windows"][0]
            press(qsock, w["x"] + w["width"] // 2, w["y"] + 22)
        st = set_until(set_open, 15)
        pressed = set_open(st)
        checks["a press on its title bar gives Settings the keyboard, and it ends with that window too"] = (
            pressed and set_gone(set_close()))
        ev.append(f"--- Settings after the press: {json.dumps(st)[:2000]}\n--- Settings took {round(time.time() - t_set)} s")

        # T2397: Software, a Flatpak of the image's own installation, opened from the
        # launcher. It only reads, so a source of the test's is fetched first
        # (os/tests/software-guest.py): its one app's icon is a color nothing else
        # here has, and it can only reach the screen through the apps service, the
        # catalog reader and Software's own window.
        t_soft = time.time()
        store = "com.rougeos.Store"

        def is_store(w):
            return (w.get("sandbox") or {}).get("app") == store and w.get("mapped")

        def magenta(name):
            _, _, px = screendump(qsock, name)
            return sum(1 for i in range(0, len(px), 3) if px[i] > 220 and px[i + 1] < 60 and px[i + 2] > 220)

        push_file(v, os.path.join(here, "software-guest.py"), "/run/g7/software-guest.py")
        rc_v, o_v = rcrun("python3 -I /run/g7/software-guest.py serve", timeout=600, lines=15)
        rc_h, o_h = rcrun(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no "
                          "python3 -I /run/g7/software-guest.py fetch", timeout=600, lines=15)
        fetched = re.search(r'^\{"refresh".*$', o_h, re.M)
        checks["a source of the test's is fetched for the person, for Software to read"] = (
            rc_v == 0 and rc_h == 0 and bool(fetched) and '"step": "done"' in fetched.group(0))
        before = magenta("G7-software-before")
        set_keys(("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
        time.sleep(1)
        set_keys(*[(k, down) for k in "software" for down in (True, False)])
        time.sleep(1)
        set_keys(("ret", True), ("ret", False))
        seen_w, ws = wait_windows({"Software": is_store}, seconds=90)
        checks["Software, typed in the launcher, opens its window from the image"] = seen_w["Software"]
        if not seen_w["Software"]:
            # A panel that found nothing is still up.
            set_keys(("esc", True), ("esc", False))
        # The image's own source is fetched too when the machine has a network, and
        # its apps come first on the first page. So the app is searched for by name:
        # a press on the search field, at the right of the title bar, then the name
        # over whatever the field holds, again until the icon is there.
        shown, end = 0, time.time() + 90
        while time.time() < end:
            soft = [x for x in windows() if is_store(x)]
            if soft:
                time.sleep(5)
                press(qsock, soft[0]["x"] + soft[0]["width"] - 118, soft[0]["y"] + 22)
                time.sleep(1)
                set_keys(("ctrl", True), ("a", True), ("a", False), ("ctrl", False))
                set_keys(*[(k, down) for k in "aardvark" for down in (True, False)])
                time.sleep(3)
            shown = magenta("G7-software")
            if shown >= 500:
                break
            time.sleep(3)
        checks["Software shows the fetched catalogue's app, its icon on the screen (G7-software.png)"] = (
            before < 50 and shown >= 500)
        rc_i, o_i = rcrun(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no "
                          f"flatpak run --command=cat {store} /.flatpak-info", timeout=90, lines=60)
        context = dict(re.findall(r"^(filesystems|sockets|devices|shared)=(.*?)\r?$", o_i, re.M))
        given = [f for f in context.get("filesystems", "").split(";") if f and not f.startswith("!")]
        checks["and it has no right to install: the apps service's socket is all it has of the files, and it may not talk to Flatpak"] = (
            rc_i == 0 and given == ["xdg-run/rouge-apps/apps:ro"] and "org.freedesktop.Flatpak" not in o_i
            and "all" not in context.get("devices", "").split(";"))
        rcrun(f"{mgr} flatpak kill {store}", timeout=60, lines=3)
        rc_c, o_c = rcrun(f"{mgr} systemd-run --user --quiet --collect --pipe --wait python3 -I /run/g7/software-guest.py clean; "
                          "python3 -I /run/g7/software-guest.py unserve", timeout=300, lines=10)
        checks["the test's source is taken away again"] = rc_c == 0
        ev.append(f"--- Software: source (rc {rc_v})\n{o_v}\n--- fetch (rc {rc_h})\n{o_h}\n--- magenta pixels {before} -> {shown}; "
                  f"windows: {json.dumps(ws)[:1500]}\n--- its sandbox (rc {rc_i})\n{o_i}\n--- cleanup (rc {rc_c}) {o_c}\n"
                  f"--- Software took {round(time.time() - t_soft)} s")

        # T2731: Cosmos, a Flatpak of the image's own installation, on the web
        # engine's extension. It is opened from the launcher, an address is typed
        # into its field on the machine's keyboard, and the page that the test
        # serves (os/tests/cosmos-guest.py) has to come: its title on the tab, read
        # from the app's inspect interface, its color on the screen and the request
        # in the server's log. Then the same app with no network, which may not get
        # the second page.
        t_cosmos = time.time()
        browser = "com.rougeos.Cosmos"
        # A folder that the sandbox and the session share.
        browser_sock = f"/run/user/{uid}/app/{browser}/inspect.sock"

        def is_browser(w):
            return (w.get("sandbox") or {}).get("app") == browser and w.get("mapped")

        def browser_ask(*words):
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {browser_sock} {' '.join(words)} 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return None

        def browser_tab():
            """The tab's own label: what is inside a tab is not in the tree."""
            rows = browser_ask("rows", "cosmos-tab")
            return next((str(label or "") for i, label in rows if i == "cosmos-tab"), None) if isinstance(rows, list) else None

        def browser_until(ok, seconds):
            end = time.time() + seconds
            while True:
                got = ok()
                if got or time.time() >= end:
                    return got
                time.sleep(2)

        def green(name):
            _, _, px = screendump(qsock, name)
            return sum(1 for i in range(0, len(px), 3) if px[i] < 60 and px[i + 1] > 220 and 90 < px[i + 2] < 165)

        def asked():
            _, o = rcrun(f"{mgr} python3 -I /run/g7/cosmos-guest.py requests", timeout=120, lines=3)
            found = re.search(r'^\{"first.*$', o.replace("\r", ""), re.M)
            return json.loads(found.group(0)) if found else {}

        def type_address(name):
            """Into the field, emptied first, and Return. Says what the field held before it."""
            # A direct Flatpak start can open behind another window. Focusing
            # the field alone does not give that window the keyboard.
            ws = windows()
            window = next((w for w in ws if is_browser(w)), None)
            if not window:
                return None
            if not window.get("focused"):
                others = [w.get("frame") or w for w in ws if w is not window and w.get("mapped")]
                free = uncovered(window.get("frame") or window, others)
                if not free:
                    return None
                press(qsock, *free[0])
                if not browser_until(lambda: any(is_browser(w) and w.get("focused") for w in windows()), 10):
                    return None
            browser_ask("act", "cosmos-address", "focus")
            set_keys(("ctrl", True), ("a", True), ("a", False), ("ctrl", False))
            keys = []
            for c in f"http://127.0.0.1:8767/{name}":
                if c == ":":
                    keys += [("shift", True), ("semicolon", True), ("semicolon", False), ("shift", False)]
                else:
                    k = {"/": "slash", ".": "dot"}.get(c, c)
                    keys += [(k, True), (k, False)]
            set_keys(*keys)
            time.sleep(2)
            typed = (browser_ask("states", "cosmos-address") or {}).get("value")
            set_keys(("ret", True), ("ret", False))
            return typed

        def browser_end():
            rcrun(f"{mgr} flatpak kill {browser}", timeout=60, lines=3)
            browser_until(lambda: not any(is_browser(w) for w in windows()), 30)
            # What the test's own run of it left: a page kept there would be shown with no network.
            rcrun(f"""{mgr} sh -c 'rm -rf "$HOME/.var/app/{browser}" "$HOME/apps/{browser}"'""", timeout=60, lines=3)

        push_file(v, os.path.join(here, "cosmos-guest.py"), "/run/g7/cosmos-guest.py")
        rc_v, o_v = rcrun(f"{mgr} python3 -I /run/g7/cosmos-guest.py serve", timeout=300, lines=15)
        green_before = green("G7-cosmos-before")
        v.run(f"{mgr} systemctl --user set-environment KIT_INSPECT={browser_sock}")
        set_keys(("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
        time.sleep(1)
        set_keys(*[(k, down) for k in "cosmos" for down in (True, False)])
        time.sleep(1)
        set_keys(("ret", True), ("ret", False))
        seen_w, ws = wait_windows({"Cosmos": is_browser}, seconds=90)
        v.run(f"{mgr} systemctl --user unset-environment KIT_INSPECT")
        checks["Cosmos, typed in the launcher, opens its window from the image"] = seen_w["Cosmos"]
        if not seen_w["Cosmos"]:
            # A panel that found nothing is still up.
            set_keys(("esc", True), ("esc", False))
        browser_until(lambda: browser_ask("states", "cosmos-address"), 60)
        typed = type_address("first.html")
        browser_until(lambda: "Rouge article one" in (browser_tab() or ""), 90)
        tab, shown = browser_tab(), 0
        end = time.time() + 30
        while time.time() < end:
            shown = green("G7-cosmos")
            if shown >= 20000:
                break
            time.sleep(3)
        first = asked()
        # T2783: the page on the screen is shut in. A file of the person's in the
        # app's own folder, which the app sees and a page's process may not.
        push_file(v, os.path.join(here, "web-walls.py"), "/run/g7/web-walls.py")
        _, o_k = rcrun(f"""{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no flatpak run --command=sh {browser} -c 'echo the person > "$XDG_DATA_HOME/g7-canary" && echo "kept=$XDG_DATA_HOME/g7-canary"'""", timeout=90, lines=5)
        kept = re.search(r"^kept=(/\S+)", o_k, re.M)
        rc_w, o_w = rcrun(f"python3 -I /run/g7/web-walls.py {browser} {kept.group(1) if kept else '/nowhere'}", timeout=120, lines=25)
        checks["the page that Cosmos shows is shut in: no file of the person's, no network of its own, no bus, no other process"] = rc_w == 0
        ev.append(f"--- Cosmos's page, from outside its sandbox (rc {rc_w})\n{o_w}")
        checks["the typed address brings the test's page: its title on Cosmos's tab, its color on the screen (G7-cosmos.png)"] = (
            rc_v == 0 and "Rouge article one" in (tab or "") and green_before < 500 and shown >= 20000 and first.get("first.html", 0) >= 1)
        rc_i, o_i = rcrun(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no "
                          f"flatpak run --command=cat {browser} /.flatpak-info", timeout=90, lines=60)
        context = {k: sorted(x for x in val.split(";") if x and not x.startswith("!"))
                   for k, val in re.findall(r"^(filesystems|sockets|devices|shared)=(.*?)\r?$", o_i, re.M)}
        checks["and Cosmos has a window, the graphics card, the network and sound at most, and no folder"] = (
            rc_i == 0 and context.get("shared") == ["network"] and "wayland" in context.get("sockets", [])
            and set(context.get("sockets", [])) <= {"wayland", "pulseaudio"} and context.get("devices") == ["dri"]
            and not context.get("filesystems"))
        windows_then = windows()
        browser_end()

        # The same app started with no network of its own: the page may not come.
        rc_n, o_n = rcrun(f"{mgr} systemd-run --user --quiet --collect --unit=g7-cosmos-offline --setenv=KIT_INSPECT={browser_sock} "
                          f"flatpak run --unshare=network {browser}", timeout=90, lines=5)
        offline_w, _ = wait_windows({"Cosmos": is_browser}, seconds=90)
        browser_until(lambda: browser_ask("states", "cosmos-address"), 60)
        typed_offline = type_address("second.html")
        browser_until(lambda: "Rouge article two" in (browser_tab() or ""), 30)
        offline_tab, offline = browser_tab(), asked()
        checks["with no network the same Cosmos opens and does not get the page"] = (
            rc_n == 0 and offline_w["Cosmos"] and "127.0.0.1:8767/second.html" in str(typed_offline)
            and bool(offline_tab) and "Rouge article two" not in offline_tab and offline.get("second.html") == 0)
        screendump(qsock, "G7-cosmos-offline")
        browser_end()

        # Once more with the network, for the same page: so that the run above was
        # not refused by a wrong address or a server that had ended.
        rc_a, o_a = rcrun(f"{mgr} systemd-run --user --quiet --collect --unit=g7-cosmos-again --setenv=KIT_INSPECT={browser_sock} "
                          f"flatpak run {browser}", timeout=90, lines=5)
        again_w, _ = wait_windows({"Cosmos": is_browser}, seconds=90)
        browser_until(lambda: browser_ask("states", "cosmos-address"), 60)
        typed_again = type_address("second.html")
        browser_until(lambda: "Rouge article two" in (browser_tab() or ""), 90)
        again_tab, again = browser_tab(), asked()
        checks["and started with it again, the same page comes"] = (
            rc_a == 0 and again_w["Cosmos"] and "Rouge article two" in (again_tab or "") and again.get("second.html", 0) >= 1)
        browser_end()
        rc_c, o_c = rcrun(f"{mgr} python3 -I /run/g7/cosmos-guest.py unserve", timeout=120, lines=5)
        # The three loads, each as the tab's label and the requests the server has had for that page.
        loads = [f"load 1, first article: tab {tab!r}, requests {first.get('first.html')}",
                 f"load 2, second article with no network: tab {offline_tab!r}, requests {offline.get('second.html')}",
                 f"load 3, second article with it again: tab {again_tab!r}, requests {again.get('second.html')}"]
        print("\n".join(loads), flush=True)
        ev.append("--- Cosmos's three loads\n" + "\n".join(loads))
        ev.append(f"--- Cosmos: server (rc {rc_v}) {o_v}\n--- typed {typed!r}, tab {tab!r}, green pixels {green_before} -> {shown}, "
                  f"asked {first}; windows: {json.dumps(windows_then)[:1500]}\n--- its sandbox (rc {rc_i})\n{o_i}\n"
                  f"--- with no network (rc {rc_n}) {o_n}: typed {typed_offline!r}, tab {offline_tab!r}, asked {offline}\n"
                  f"--- with it again (rc {rc_a}) {o_a}: typed {typed_again!r}, tab {again_tab!r}, asked {again}; "
                  f"cleanup (rc {rc_c}) {o_c}\n--- Cosmos took {round(time.time() - t_cosmos)} s")

        # T2853: Notes, a Flatpak of the image's own installation, opened from the
        # launcher. A window alone proves nothing: one opens too with a library error
        # when the app's own data folder is missing. So a new note is made, words are
        # typed into it on the machine's keyboard, Notes is closed and opened again,
        # and the note holds the words.
        t_notes = time.time()
        notes, words = "com.rougeos.Notes", "seven green apples"
        notes_sock = f"/run/user/{uid}/app/{notes}/inspect.sock"

        def is_notes(w):
            return (w.get("sandbox") or {}).get("app") == notes and w.get("mapped")

        def notes_node(node):
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {notes_sock} states {node} 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return {"error": t.strip()[-200:]}

        def notes_text():
            return str((notes_node("notes-editor") or {}).get("value") or "").lower()

        def wait_for(ok, seconds=60):
            end = time.time() + seconds
            while True:
                got = ok()
                if got or time.time() >= end:
                    return bool(got)
                time.sleep(2)

        def notes_has(node):
            return "value" in (notes_node(node) or {})

        def app_open(app, typed, sock):
            """By its name in the launcher; true once its window has the keyboard."""
            def is_it(w):
                return (w.get("sandbox") or {}).get("app") == app and w.get("mapped")
            v.run(f"{mgr} systemctl --user set-environment KIT_INSPECT={sock}")
            set_keys(("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
            time.sleep(1)
            set_keys(*[(k, down) for k in typed for down in (True, False)])
            time.sleep(1)
            set_keys(("ret", True), ("ret", False))
            seen, _ = wait_windows({"it": is_it}, seconds=90)
            v.run(f"{mgr} systemctl --user unset-environment KIT_INSPECT")
            if not seen["it"]:
                # A panel that found nothing is still up.
                set_keys(("esc", True), ("esc", False))
                return False
            return wait_for(lambda: any(is_it(w) and w.get("focused") for w in windows()), 15)

        def app_gone(app):
            """No window of it, and no process: the next start is a new one."""
            read, ws, _ = windows_checked()
            rc, o = rcrun(f"{mgr} flatpak ps --columns=application", timeout=60, lines=20)
            return read and rc == 0 and not any((w.get("sandbox") or {}).get("app") == app and w.get("mapped") for w in ws) and app not in o

        def notes_seen():
            """What there is, for a failure to say."""
            # Every node's id and label: a library error is a line of text in the window.
            _, tree = v.run(f"{mgr} python3 /run/g7/spelling.py {notes_sock} rows '' 2>&1 | tail -1 | cut -c1-1500", timeout=60)
            return (f"editor {notes_node('notes-editor')}, empty page {notes_node('notes-empty')}; "
                    f"windows: {json.dumps(windows())[:1000]}\n{tree}")

        fresh = app_gone(notes)
        opened = app_open(notes, "notes", notes_sock)
        ready = opened and wait_for(lambda: notes_has("notes-empty") or notes_has("notes-editor"))
        checks["Notes, typed in the launcher, opens its window from the image, with an empty library"] = (
            fresh and ready and notes_has("notes-empty") and not notes_has("notes-editor"))
        ev.append(f"--- Notes, first start: {notes_seen()}")
        made = False
        if ready:
            set_keys(("ctrl", True), ("n", True), ("n", False), ("ctrl", False))
            made = wait_for(lambda: notes_has("notes-editor"), 30)
        if made:
            set_keys(*[("spc" if k == " " else k, down) for k in words for down in (True, False)])
        typed = made and wait_for(lambda: words in notes_text(), 30)
        checks["words typed into a new note stand in it"] = typed
        ev.append(f"--- Notes, typed: {notes_seen()}")
        screendump(qsock, "G7-notes")
        set_keys(("ctrl", True), ("w", True), ("w", False), ("ctrl", False))
        closed = wait_for(lambda: app_gone(notes), 30)
        checks["Notes ends when its window is closed"] = opened and closed
        ev.append(f"--- Notes after Control and W: windows {json.dumps(windows())[:1000]}")
        again = closed and app_open(notes, "notes", notes_sock)
        kept = again and wait_for(lambda: words in notes_text())
        checks["opened again, Notes shows the note with its words (G7-notes-again.png)"] = typed and kept
        ev.append(f"--- Notes, opened again: {notes_seen()}")
        screendump(qsock, "G7-notes-again")
        set_keys(("ctrl", True), ("w", True), ("w", False), ("ctrl", False))
        if not wait_for(lambda: app_gone(notes), 30):
            rcrun(f"{mgr} flatpak kill {notes}", timeout=60, lines=3)
        # The library that the test itself made.
        rc_x, o_x = rcrun(f"""{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no sh -c 'ls -l "$HOME/apps/{notes}/data"; rm -rf "$HOME/apps/{notes}" "$HOME/.var/app/{notes}"'""", timeout=60, lines=10)
        ev.append(f"--- Notes's data folder, then removed (rc {rc_x})\n{o_x}\n--- Notes took {round(time.time() - t_notes)} s")

        g7_preview(v, qsock, mgr, u, uid, windows, app_gone, wait_for, rcrun, checks, ev)

        g7_terminal(v, qsock, mgr, u, password, uid, windows, set_keys, qmp_input, app_open, app_gone, wait_for,
                    rcrun, checks, ev)

        # T853: Task Manager, an app of the image as Settings is, opened by its
        # entry's name in the launcher ("task" alone would find Tasks too) and gone
        # with its window. The state is read as Settings' is, under its own names.
        set_id, set_unit = "com.rougeos.TaskManager", "app-com.rougeos.TaskManager.service"
        set_keys(("meta_l", True), ("spc", True), ("spc", False), ("meta_l", False))
        time.sleep(1)
        set_keys(*[("spc" if k == " " else k, down) for k in "task manager" for down in (True, False)])
        time.sleep(1)
        set_keys(("ret", True), ("ret", False))
        st = set_until(set_open, 60)
        checks["Task Manager, typed in the launcher, opens one window with the keyboard, in its unit in app.slice"] = set_open(st)
        ev.append(f"--- Task Manager from the launcher: {json.dumps(st)[:2000]}")
        if not st["windows"]:
            # A panel that found nothing is still up.
            set_keys(("esc", True), ("esc", False))
        was_open = set_open(st)
        time.sleep(4)
        screendump(qsock, "G7-task-manager")
        st = set_close()
        checks["Task Manager ends with its last window"] = was_open and set_gone(st)
        ev.append(f"--- Task Manager after Control and W: {json.dumps(st)[:2000]}")

        # T853, the figures: a test app started twice, one copy holding 64 MiB and the other 128, each
        # held to a fifth of a processor. Task Manager, opened again with its inspect
        # interface, shows one row of two processes, which opens to a row for each,
        # with figures that agree with the service manager's for the two units.
        # A dash and a figure still settling are read again.
        t_use = time.time()
        use_id, use_sock = "org.rouge.Test.Usage", f"/run/user/{uid}/g7-usage.sock"
        use_units = [f"app-{use_id}@{n}.service" for n in (1, 2)]
        row_id = f"taskManager-table-{use_id}"

        def use_ask(*words):
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {use_sock} {' '.join(words)} 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return None

        def use_manager():
            """Per cent of a processor over five seconds, and bytes, unit by unit."""
            _, o = v.run(f"r() {{ for u in {' '.join(use_units)}; do echo $({mgr} systemctl --user show -P CPUUsageNSec $u) "
                         f"$({mgr} systemctl --user show -P MemoryCurrent $u) $(date +%s%N); done; }}; r; sleep 5; r", timeout=60)
            n = [[int(w) for w in line.split()] for line in o.splitlines() if re.fullmatch(r"\d+ \d+ \d+", line.strip())]
            if len(n) != 4:
                return []
            return [(100 * (b[0] - a[0]) / (b[2] - a[2]), b[1]) for a, b in zip(n[:2], n[2:])]

        def use_until(ok, seconds=45):
            end = time.time() + seconds
            while True:
                got = use_ask("rows", row_id)
                if (isinstance(got, list) and ok(got)) or time.time() >= end:
                    return got if isinstance(got, list) else []
                time.sleep(2)

        # Clearly different amounts, so that each row can be only one of them.
        for unit, mib in zip(use_units, (64, 128)):
            rcrun(f"{mgr} systemd-run --user --quiet --collect --slice=app.slice --unit={unit} -p CPUQuota=20% "
                  f"""python3 -c 'x=b"x"*({mib}<<20);exec("while 1: pass")'""", timeout=60, lines=3)
        v.run(f"{mgr} systemctl --user set-environment KIT_INSPECT={use_sock}")
        # By its name on the bus: its unit started alone runs with no window.
        rc_o, o_o = rcrun(f"{mgr} busctl --user --timeout=30 call {set_id} /com/rougeos/TaskManager "
                          f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=60, lines=3)
        st = set_until(set_up, 30)
        v.run(f"{mgr} systemctl --user unset-environment KIT_INSPECT")
        checks["Task Manager opens a window by its name on the session's bus, for its figures"] = rc_o == 0 and set_up(st)
        time.sleep(5)
        said = use_manager()
        total = [sum(c) for c in zip(*said)] if said else [0, 0]

        def one_row(got):
            mine = [label for i, label in got if i == row_id]
            return bool(mine) and "2 processes" in str(mine[0]) and g7_figures_agree(mine[0], *total)
        rows = use_until(one_row)
        checks["Task Manager shows a test app started twice as one row of two processes"] = any(
            i == row_id and "2 processes" in str(label) for i, label in rows)
        checks["that row's processor and memory agree with the service manager's for the two units"] = bool(said) and one_row(rows)
        ev.append(f"--- the two units by the service manager (per cent, bytes): {said}; Task Manager's rows (rc {rc_o}) {o_o}: {json.dumps(rows)[:1000]}")
        use_ask("act", f"{row_id}-disclosure", "press")

        def two_starts(got):
            under = [(i, label) for i, label in got if str(i).startswith(row_id + "/")
                     and not str(i).endswith("-disclosure") and g7_figures(label) != [None, None]]
            return g7_two_launches(under, said)

        rows = use_until(two_starts)
        checks["it opens to two start times, each with its unit's figures"] = two_starts(rows)
        ev.append(f"--- opened: {json.dumps(rows)[:2000]}")
        screendump(qsock, "G7-task-manager-two")
        v.run(f"{mgr} systemctl --user stop {' '.join(use_units)} {set_unit}", timeout=60)
        ev.append(f"--- Task Manager's figures took {round(time.time() - t_use)} s")

        # T2447: the account's password changed in the installed Settings, in its own
        # unit, as a person does it: the machine's pointer on the fields and the
        # button, its keyboard for the words, and what the window says read from its
        # inspect interface. A wrong repeat and a wrong current password each show at
        # their field; the change after them needs the old password and a repeat field
        # that was emptied, so neither changed anything. Then a sign-out: the old
        # password opens nothing, the recovery key made with the account still opens
        # it, and the new password the account and the file left in its folder.
        t_pass = time.time()
        set_id, set_unit = "com.rougeos.Settings", "app-com.rougeos.Settings.service"
        pass_sock = f"/run/user/{uid}/g7-password.sock"
        new_password = f"next{random.getrandbits(32):08x}"

        def pass_ask(*words):
            _, t = v.run(f"{mgr} python3 /run/g7/spelling.py {pass_sock} {' '.join(words)} 2>&1 | tail -1", timeout=60)
            try:
                return json.loads(t.strip().splitlines()[-1])
            except (ValueError, IndexError):
                return None

        def pass_node(name):
            return pass_ask("states", name) or {}

        def pass_until(ok, seconds=30):
            end = time.time() + seconds
            while True:
                got = ok()
                if got or time.time() >= end:
                    return got
                time.sleep(1)

        def pass_click(name):
            """The pointer on the middle of a control, where its window draws it."""
            got = pass_ask("node", name)
            ws = set_state()["windows"]
            if not got or len(ws) != 1:
                return
            x, y, width, height = got[0]["bounds"]
            press(qsock, round(ws[0]["x"] + x + width / 2), round(ws[0]["y"] + y + height / 2))

        def pass_type(field, text):
            pass_click(f"settings-password-{field}")
            pass_until(lambda: "focused" in pass_node(f"settings-password-{field}").get("states", []), 10)
            set_keys(*[({"-": "minus"}.get(ch, ch), down) for ch in text for down in (True, False)])

        def pass_refused(field):
            def shown():
                states = pass_node(f"settings-password-{field}").get("states", [])
                return "focused" in states and "invalid" in states
            return bool(pass_until(shown))

        v.run(f"{mgr} systemctl --user set-environment KIT_INSPECT={pass_sock}")
        # By its name on the bus: its unit started alone runs with no window.
        rc_o, o_o = rcrun(f"{mgr} busctl --user --timeout=30 call {set_id} /com/rougeos/Settings "
                          f"org.freedesktop.Application Activate 'a{{sv}}' 0", timeout=60, lines=3)
        st = set_until(set_up, 30)
        v.run(f"{mgr} systemctl --user unset-environment KIT_INSPECT")
        if len(st["windows"]) == 1:
            w = st["windows"][0]
            press(qsock, w["x"] + w["width"] // 2, w["y"] + 22)
        st = set_until(set_open, 15)
        pass_until(lambda: pass_node("settings-area-password"))
        pass_click("settings-area-password")
        page = bool(pass_until(lambda: pass_node("settings-password-current")))
        checks["Settings has a page on which one's own password is changed"] = set_open(st) and page
        ev.append(f"--- Settings for the password (rc {rc_o}) {o_o}: {json.dumps(st)[:1000]}")
        if page:
            screendump(qsock, "G7-password")
            pass_type("current", password + "x")
            pass_type("new", new_password)
            pass_type("repeat", new_password + "x")
            set_keys(("ret", True), ("ret", False))
            checks["two new passwords that differ are told at the repeat field"] = pass_refused("repeat")
            screendump(qsock, "G7-password-differ")
            pass_type("repeat", new_password)
            set_keys(("ret", True), ("ret", False))
            checks["a wrong current password is told at its field"] = pass_refused("current")
            screendump(qsock, "G7-password-wrong")
            # The service may have the person wait before the next try.
            pass_until(lambda: "Try again" not in str(pass_node("settings-password-note")), 90)
            pass_type("current", password)
            pass_click("settings-password-submit")

            def pass_done():
                return "Your password has been changed." in json.dumps(pass_node("settings-password-note"))
            done = bool(pass_until(pass_done, 90))
            checks["the right one says the password has been changed"] = done
            checks["the three fields are then empty (Clear takes no press)"] = (
                done and "disabled" in pass_node("settings-password-clear").get("states", []))
            ev.append(f"--- its note: {json.dumps(pass_node('settings-password-note'))[:600]}")
            screendump(qsock, "G7-password-done")
        set_close()

        kept, text = f"/home/{u}/files/before-the-new-password", f"kept-{random.getrandbits(32):08x}"
        rc_m, _ = rcrun(f"{mgr} sh -c 'echo {text} > {kept}'", timeout=60, lines=3)

        def pass_signin(secret):
            for _ in range(4):
                # A wait after a wrong password would refuse a right one too.
                rc, o = rcrun(f"PASSWORD='{secret}' rouge-accounts signin {u}", timeout=300, lines=3)
                if rc == 0 or "BadPassword" in o:
                    break
                time.sleep(15)
            _, got = v.run(f"cat {kept} 2>/dev/null")
            return rc, o, rc == 0 and text in got

        rc_out, o_out = rcrun(f"rouge-accounts signout {u}", timeout=200, lines=3)
        rc_shut, _ = v.run(f"test -e {kept}")
        checks["the sign-out closes the account's folder"] = rc_m == 0 and rc_out == 0 and rc_shut != 0
        screendump(qsock, "G7-password-signed-out")
        rc_old, o_old, _ = pass_signin(password)
        checks["after a sign-out, the old password opens nothing"] = rc_old != 0 and "BadPassword" in o_old
        if rc_old == 0:
            rcrun(f"rouge-accounts signout {u}", timeout=200, lines=3)
        rc_key, o_key, has = pass_signin(recovery)
        checks["the recovery key made with the account still opens it and its folder"] = bool(recovery) and has
        rc_out2, o_out2 = rcrun(f"rouge-accounts signout {u}", timeout=200, lines=3)
        rc_new, o_new, has = pass_signin(new_password)
        checks["the new password opens the account and the file from before in its folder"] = rc_out2 == 0 and has
        ev.append(f"--- sign-out (rc {rc_out}) {o_out}\n--- the old password (rc {rc_old}) {o_old}\n"
                  f"--- the recovery key (rc {rc_key}) {o_key}\n--- its sign-out (rc {rc_out2}) {o_out2}\n"
                  f"--- the new password (rc {rc_new}) {o_new}")
        if rc_new == 0:
            # What follows needs the session.
            password = new_password
        rc_se, o_se = rcrun(f"rouge-session start {u}", timeout=150, lines=3)
        checks["the session starts again after it"] = rc_se == 0
        screendump(qsock, "G7-password-after")
        ev.append(f"--- session (rc {rc_se}) {o_se}\n--- the password took {round(time.time() - t_pass)} s")

        # The way a crash is read, proven in every full run (T1888), last so that no
        # check needs Files after it: its unit started if it is not running, ended
        # with SIGABRT, its core written. The report is of the whole boot, so of
        # both sign-ins.
        t = time.time()
        _, o = v.run(f"{mgr} systemctl --user start {files_unit}; p=$({mgr} systemctl --user show -P MainPID {files_unit}); "
                     f"echo pid=$p; [ \"${{p:-0}}\" != 0 ] && kill -ABRT $p; sleep 2; {CORES_WRITTEN}", timeout=120)
        aborted = vmtest.Facts(o).get("pid")
        asked_to_crash.add(aborted)
        ev.append(f"--- Files ({aborted}) ended with SIGABRT, its core written: {round(time.time() - t, 1)} s")
        report = crashes(v, cores, asked_to_crash, checks)
        ev.append(f"--- programs of a person's that crashed:\n{report}")
        its = next((p for p in report.split("=== ") if p.startswith(f"process {aborted} ")), "")
        checks["a crash made on purpose leaves its stack, through node and our module, and its core"] = (
            "(node + 0x" in its and "(kit_node_host.node + 0x" in its
            and os.path.exists(os.path.join(A.out, "cores", f"core-{aborted}.zst")))
        # G8 (T2062): the account filled to its last byte, last of all so that
        # no other check runs on a full account.
        g8_folders(v, u, checks8, ev8, modes=("full",))
        v.poweroff()
    except Exception:  # noqa: BLE001
        ev.append(traceback.format_exc())
        checks["harness"] = False
        with contextlib.suppress(Exception):
            ev.append(f"--- programs of a person's that crashed:\n{crashes(v, cores, asked_to_crash, checks)}")
        with contextlib.suppress(Exception):
            v.stop()
        checks8["harness"] = False
        ev8.append("--- the harness failed: the traceback is in G7's evidence")
        checks9["harness"] = False
        ev9.append("--- the harness failed: the traceback is in G7's evidence")
        checks10["harness"] = False
        ev10.append("--- the harness failed: the traceback is in G7's evidence")
        checks11["harness"] = False
        ev11.append("--- the harness failed: the traceback is in G7's evidence")
        checks12["harness"] = False
        ev12.append("--- the harness failed: the traceback is in G7's evidence")
        checks14["harness"] = False
        ev14.append("--- the harness failed: the traceback is in G7's evidence")
        checks15["harness"] = False
        ev15.append("--- the harness failed: the traceback is in G7's evidence")
        for i in checks_x:
            checks_x[i]["harness"] = False
            ev_x[i].append("--- the harness failed: the traceback is in G7's evidence")
        checks17["harness"] = False
        ev17.append("--- the harness failed: the traceback is in G7's evidence")
        checks18["harness"] = False
        ev18.append("--- the harness failed: the traceback is in G7's evidence")
        checks46["harness"] = False
        ev46.append("--- the harness failed: the traceback is in G7's evidence")
        checks19["harness"] = False
        ev19.append("--- the harness failed: the traceback is in G7's evidence")
        checks21["harness"] = False
        ev21.append("--- the harness failed: the traceback is in G7's evidence")
        checks22["harness"] = False
        ev22.append("--- the harness failed: the traceback is in G7's evidence")
        checks34["harness"] = False
        ev34.append("--- the harness failed: the traceback is in G7's evidence")
    ok = all(checks.values()) and bool(checks)
    record("G7", title, crit, ok, f"checks: {checks}\n" + "\n".join(ev))
    record("G8", title8, crit8, all(checks8.values()) and bool(checks8), f"checks: {checks8}\n" + "\n".join(ev8))
    record("G9", title9, crit9, all(checks9.values()) and bool(checks9), f"checks: {checks9}\n" + "\n".join(ev9))
    record("G10", title10, crit10, all(checks10.values()) and bool(checks10), f"checks: {checks10}\n" + "\n".join(ev10))
    record("G11", title11, crit11, all(checks11.values()) and bool(checks11), f"checks: {checks11}\n" + "\n".join(ev11))
    record("G12", title12, crit12, all(checks12.values()) and bool(checks12), f"checks: {checks12}\n" + "\n".join(ev12))
    record("G13", title13, crit13, all(checks13.values()) and bool(checks13), f"checks: {checks13}\n" + "\n".join(ev13))
    record("G14", title14, crit14, all(checks14.values()) and bool(checks14), f"checks: {checks14}\n" + "\n".join(ev14))
    record("G15", title15, crit15, all(checks15.values()) and bool(checks15), f"checks: {checks15}\n" + "\n".join(ev15))
    for i, (title_x, crit_x) in X11_TESTS.items():
        record(i, title_x, crit_x, all(checks_x[i].values()) and bool(checks_x[i]),
               f"checks: {checks_x[i]}\n" + "\n".join(ev_x[i]))
    record("G17", title17, crit17, all(checks17.values()) and bool(checks17), f"checks: {checks17}\n" + "\n".join(ev17))
    record("G18", title18, crit18, all(checks18.values()) and bool(checks18), f"checks: {checks18}\n" + "\n".join(ev18))
    record("G46", title46, crit46, all(checks46.values()) and bool(checks46), f"checks: {checks46}\n" + "\n".join(ev46))
    record("G19", title19, crit19, all(checks19.values()) and bool(checks19), f"checks: {checks19}\n" + "\n".join(ev19))
    record("G21", title21, crit21, all(checks21.values()) and bool(checks21), f"checks: {checks21}\n" + "\n".join(ev21))
    record("G22", title22, crit22, all(checks22.values()) and bool(checks22), f"checks: {checks22}\n" + "\n".join(ev22))
    record("G34", title34, crit34, all(checks34.values()) and bool(checks34), f"checks: {checks34}\n" + "\n".join(ev34))
    record("G16", title16, crit16, all(checks16.values()) and bool(checks16), f"checks: {checks16}\n" + "\n".join(ev16))


# US keyboard: the keys of what G7 types into a shell that are not their own name.
G7_SHELL_KEYS = {" ": ("spc",), "'": ("apostrophe",), '"': ("shift", "apostrophe"), "$": ("shift", "4"),
                 "\\": ("backslash",), "[": ("bracket_left",), ";": ("semicolon",), ":": ("shift", "semicolon"),
                 "=": ("equal",), ">": ("shift", "dot")}
# The shell's two answers, as colours that the typed lines do not have (Apps' trial of T507).
G7_ANSWERED, G7_RESUMED = (183, 55, 155), (46, 167, 109)


def g7_preview(v, qsock, mgr, u, uid, windows, app_gone, wait_for, rcrun, checks, ev):
    """T2995: Preview, a Flatpak of the image's own installation, the default for pictures and PDFs.
    A picture and a PDF made here are opened as Files opens them, seen on the screen by their
    colour, and tried from Preview's own sandbox (os/tests/preview-guest.py). Its menus are looked
    for in the desktop's bar, where a sandboxed app's are since T2981."""
    t0 = time.time()
    app = "com.rougeos.Preview"
    folder = f"/home/{u}/files/g7-preview"
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "preview-guest.py"), "/run/g7/preview-guest.py")
    v.run("chmod 644 /run/g7/preview-guest.py")
    units = []

    def guest(*what):
        # The opener is an app's code: it runs in a unit with an app's name, as in G12.
        units.append(what)
        _, o = v.run(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no --slice=app.slice "
                     f"--unit=app-org.example.opener@preview{len(units)}.service "
                     f"python3 -I /run/g7/preview-guest.py {' '.join(what)} 2>&1 | tail -1 | cut -c1-4000", timeout=180)
        try:
            return json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return {"error": o.strip()[-600:]}

    def shown():
        return [w for w in windows() if (w.get("sandbox") or {}).get("app") == app and w.get("mapped")]

    def cells(name, rgb):
        _, _, data = screendump(qsock, name)
        return data.count(bytes(rgb) * 4)

    made, reader = guest("make", folder), {"was": True}
    try:
        said = guest("defaults")
        _, tags = v.run(f"grep ^X-Flatpak-Tags= /usr/share/rouge/flatpak/core/exports/share/applications/{app}.desktop", timeout=60)
        checks["Preview is the default for JPEG, PNG and PDF, and its installed entry says that it only shows files"] = (
            said == {k: f"{app}.desktop" for k in ("image/jpeg", "image/png", "application/pdf")}
            and "X-Flatpak-Tags=opens-read-only;" in tags)
        reader = guest("reads", "yes")
        ev.append(f"--- Preview: made {made}; defaults {said}; {tags.strip()!r}; a screen reader is said to be there {reader}")
        for kind, name, rgb in (("PNG picture", "picture.png", (0, 255, 255)), ("PDF document", "page.pdf", (255, 0, 255))):
            path, shot = f"{folder}/{name}", f"G7-preview-{name.split('.')[0]}"
            clear = app_gone(app) and cells(f"{shot}-before", rgb) < 25
            answer = guest("open", path)
            drawn = (clear and '"delivered"' in str(answer.get("answer"))
                     and wait_for(lambda: shown() and cells(shot, rgb) >= 100, 90))
            checks[f"a {kind} opened as Files opens it is drawn in a window of Preview's ({shot}.png)"] = drawn
            # The bar has the menus of the window in front. This one was opened with no press of a
            # person's, so it stands behind the window in use: pressed near its foot, it comes forward.
            for w in shown()[:1]:
                press(qsock, w["x"] + w["width"] // 2, w["y"] + w["height"] - 40)
            in_front = wait_for(lambda: any(w.get("focused") for w in shown()), 15)
            there = guest("bar", "Preview", "File", "View").get("titles") or []
            checks[f"with the {kind} in front, the desktop's menu bar has Preview's name and then its menus File and View"] = (
                in_front and "Preview" in there and there[there.index("Preview"):][:3] == ["Preview", "File", "View"])
            tried = guest("probe", path)
            can = tried.get("said", {})
            checks[f"Preview is given the {kind} for reading only: its sandbox cannot write, shorten, replace or remove it, "
                   "nor read the file beside it, and the file is as it was"] = (
                tried.get("permissions") == "read" and tried.get("same") is True
                and can == {"tools": "yes", "read": "yes", "write": "no", "truncate": "no", "replace": "no",
                            "remove": "no", "beside": "no"})
            ev.append(f"--- Preview, {name}: opened {answer}; windows {json.dumps(shown())[:600]}; in its sandbox {tried}")
            rcrun(f"{mgr} flatpak kill {app}", timeout=60, lines=3)
            wait_for(lambda: app_gone(app), 30)
            after = guest("bar")
            checks[f"and not Preview's name once the {kind}'s window is gone"] = (
                isinstance(after.get("titles"), list) and "Preview" not in after["titles"])
            ev.append(f"--- Preview, {name}: the bar had {there}, and after the end {after}")
    finally:
        # Only what this made: the word of a screen reader, the window, the three files and the app's folders.
        if not reader.get("was"):
            guest("reads", "no")
        if not app_gone(app):
            rcrun(f"{mgr} flatpak kill {app}", timeout=60, lines=3)
        rc, _ = rcrun(f"""{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no sh -c 'rm -rf "{folder}" "$HOME/apps/{app}" "$HOME/.var/app/{app}"'""", timeout=60, lines=3)
        ev.append(f"--- Preview's files removed (rc {rc})\n--- Preview took {round(time.time() - t0)} s")


def g7_terminal(v, qsock, mgr, u, password, uid, windows, set_keys, qmp_input, app_open, app_gone, wait_for,
                rcrun, checks, ev):
    """T2866: Terminal, a Flatpak of the image's own installation, first with no dev environment
    and then with one made for this. The grid gives no text, so a shell's answer is read from the
    screen as a colour and from the files it writes into the environment's folder."""
    t0 = time.time()
    app = "com.rougeos.Terminal"
    sock = f"/run/user/{uid}/app/{app}/inspect.sock"
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "terminal-guest.py"), "/run/g7/terminal-guest.py")
    v.run("chmod 644 /run/g7/terminal-guest.py")

    def guest(what, variables="", timeout=300):
        _, o = v.run(f"{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no {variables} "
                     f"python3 -I /run/g7/terminal-guest.py {what} 2>&1 | tail -1 | cut -c1-6000", timeout=timeout)
        try:
            return json.loads(o.strip().splitlines()[-1])
        except (ValueError, IndexError):
            return {"error": o.strip()[-600:]}

    def nodes():
        """Terminal's nodes with a test ID: id to label."""
        _, o = v.run(f"{mgr} python3 /run/g7/spelling.py {sock} rows terminal 2>&1 | tail -1 | cut -c1-3000", timeout=60)
        try:
            return dict(json.loads(o.strip().splitlines()[-1]))
        except (ValueError, IndexError, TypeError):
            return {}

    def screens():
        # A session's id alone: the parts inside a screen have longer names.
        return [m[1] for k in nodes() if (m := re.fullmatch(r"terminal-screen-([0-9a-f]+)", k))]

    def seen_now():
        """What there is, for a failure to say."""
        return f"nodes {json.dumps(nodes())[:1500]}; windows {json.dumps(windows())[:800]}"

    def open_terminal():
        return app_open(app, "terminal", sock)

    def close_terminal():
        set_keys(("ctrl", True), ("shift", True), ("w", True), ("w", False), ("shift", False), ("ctrl", False))
        return wait_for(lambda: app_gone(app), 30)

    def line(text):
        """Control and U, the line, Return."""
        keys = [("ctrl", True), ("u", True), ("u", False), ("ctrl", False)]
        for ch in text + "\n":
            names = ("ret",) if ch == "\n" else G7_SHELL_KEYS.get(ch, (ch,))
            keys += [(k, True) for k in names] + [(k, False) for k in reversed(names)]
        set_keys(*keys)

    def read(folder, name):
        _, o = v.run(f"{mgr} cat {folder}/{name} 2>/dev/null; echo", timeout=60)
        return o.strip()

    def shell_listens(folder, mark):
        """What is typed before a window is attached is lost: a line that leaves a file is
        typed until the file is there."""
        def typed():
            line(f":>{mark}")
            time.sleep(1)
            return v.run(f"{mgr} test -e {folder}/{mark}", timeout=60)[0] == 0
        return wait_for(typed, 60)

    def cells(name, rgb):
        _, _, data = screendump(qsock, name)
        return data.count(bytes(rgb) * 4)

    fresh = app_gone(app)
    opened = open_terminal()
    said = opened and wait_for(lambda: {"terminal-empty-label", "terminal-error"} & nodes().keys())
    there = nodes()
    checks["Terminal, typed in the launcher, opens its window from the image and says that there is no environment"] = (
        fresh and bool(said) and "terminal-empty-label" in there and "terminal-error" not in there
        and not any(k.startswith("terminal-environment-") for k in there))
    ev.append(f"--- Terminal with no environment: {seen_now()}")
    screendump(qsock, "G7-terminal-empty")
    checks["Terminal ends when its window is closed"] = opened and close_terminal()

    row = guest("row")
    was_admin = row.get("administrator") is True
    if not was_admin:
        rcrun(f"rouge-accounts admin {u} on", lines=3)
    env, folder, session, its = "", "", "", []
    try:
        _, o_i = v.run("python3 -I /run/g7/terminal-guest.py image /run/g7/term.tar 2>&1 | tail -3", timeout=300)
        dev = guest("dev-on", f"--setenv=PW='{password}'")
        first = dev.get("first") or {}
        its = first.get("made") or []
        checks["the switch of development mode makes the first environment, with the folder Projects"] = (
            first.get("mark") is True and first.get("folder") is True and [e.get("name") for e in its] == ["Development"])
        made = guest("env", timeout=600)
        env, folder = made.get("id", ""), made.get("folder", "")
        ready = dev.get("dev_mode") is True and bool(folder) and "error" not in made
        checks["an environment is made with rouge-env create as the person, its image from this machine's programs"] = ready
        checks["and its image is asked for with nothing else done (T2986)"] = first.get("downloading") is True
        ev.append(f"--- the environment's image {o_i}; dev mode {dev}; made {made}")

        press = f"terminal-new-{env}"
        opened = ready and open_terminal()
        offered = opened and wait_for(lambda: press in nodes())
        if offered:
            v.run(f"{mgr} python3 /run/g7/spelling.py {sock} act {press} press", timeout=60)
        started = offered and wait_for(lambda: len(screens()) == 1, 180)
        session = screens()[0] if started else ""
        listed = [s["id"] for e in guest("list").get("parameters", {}).get("environments", []) if e["id"] == env
                  for s in e["sessions"]]
        checks["a press on New Shell starts a session of the environment and shows it"] = bool(session) and listed == [session]
        ev.append(f"--- Terminal with an environment: {seen_now()}; sessions {listed}")
        listens = bool(session) and shell_listens(folder, "ready1")
        unmarked = listens and cells("G7-terminal-before", G7_ANSWERED) < 25
        if unmarked:
            # The second colour is kept in a variable of this shell, not exported.
            line(r"p507='\033[48;2;46;167;109m   resumed   \033[0m\n';printf '\033[48;2;183;55;155m   answered   \033[0m\n'")
        answered = unmarked and wait_for(lambda: cells("G7-terminal-answer", G7_ANSWERED) >= 25, 30)
        checks["a command typed into the shell is answered on the screen (G7-terminal-answer.png)"] = answered

        sizes = ["", ""]
        if answered:
            line("stty size>size1")
            wait_for(lambda: re.fullmatch(r"\d+ \d+", read(folder, "size1")), 30)
            sizes[0] = read(folder, "size1")
        mine = [w.get("frame") or w for w in windows() if (w.get("sandbox") or {}).get("app") == app and w.get("mapped")]
        if re.fullmatch(r"\d+ \d+", sizes[0]) and mine:
            f = mine[0]
            # Its lower right corner, dragged inward: taken in the notch between the rounded
            # corner and the rectangle's, past which there is nothing to take (T448).
            start, end = (f["x"] + f["width"] - 3, f["y"] + f["height"] - 3), (f["x"] + f["width"] - 160, f["y"] + f["height"] - 120)

            def at(x, y):
                return [{"type": "abs", "data": {"axis": a, "value": round(c * 32767 / (n - 1))}}
                        for a, c, n in (("x", x, 1280), ("y", y, 800))]

            def button(down):
                return [{"type": "btn", "data": {"down": down, "button": "left"}}]
            qmp_input([at(*start), button(True),
                       *[at(*(s + (e - s) * i / 8 for s, e in zip(start, end))) for i in range(1, 9)], button(False)])

            def smaller():
                line("stty size>size2")
                time.sleep(1)
                sizes[1] = read(folder, "size2")
                return (re.fullmatch(r"\d+ \d+", sizes[1])
                        and all(int(b) < int(a) for a, b in zip(sizes[0].split(), sizes[1].split())))
            checks["the window, made smaller by its corner, reaches the program: stty size gives fewer rows and columns"] = (
                wait_for(smaller, 30))
        else:
            checks["the window, made smaller by its corner, reaches the program: stty size gives fewer rows and columns"] = False
        ev.append(f"--- stty size before {sizes[0]!r}, after {sizes[1]!r}; frame before {mine[:1]}; "
                  f"after {[w.get('frame') for w in windows() if (w.get('sandbox') or {}).get('app') == app]}")
        screendump(qsock, "G7-terminal")

        closed = answered and close_terminal()
        listed = [s["id"] for e in guest("list").get("parameters", {}).get("environments", []) if e["id"] == env
                  for s in e["sessions"]]
        checks["with the window closed the session goes on"] = closed and listed == [session]
        again = closed and open_terminal() and wait_for(lambda: screens() == [session])
        listens = again and shell_listens(folder, "ready2")
        unmarked = listens and cells("G7-terminal-reopened-before", G7_RESUMED) < 25
        if unmarked:
            line('printf "$p507"')
        resumed = unmarked and wait_for(lambda: cells("G7-terminal-reopened", G7_RESUMED) >= 25, 30)
        checks["opened again it is the same shell, its variable still there, and it answers anew (G7-terminal-reopened.png)"] = resumed
        ev.append(f"--- Terminal opened again: {seen_now()}; sessions {listed}")

        # T2722, with the real Terminal: another app that asks for its socket.
        found = guest("beside", timeout=900)
        heard = found.get("terminal", [1, ""])
        checks["Terminal's own sandbox has the socket, and the service answers it"] = (
            heard[0] == 0 and env in heard[1] and bool(env))
        checks["another app that asks for the socket does not get it, by its package or on the command line"] = (
            found.get("installed") is True
            and all(found.get(k, [1, ""])[0] == 0 and found[k][1].endswith("no socket")
                    for k in ("asked by its package", "asked on the command line too")))
        ev.append(f"--- beside another app: {json.dumps(found)[:2500]}")
    finally:
        # Only what this made: the window, the environment, dev mode and the mark of an administrator.
        if not app_gone(app):
            rcrun(f"{mgr} flatpak kill {app}", timeout=60, lines=3)
        removed = guest(" ".join(["remove", *([env] if env else []), *(e["id"] for e in its if e.get("id"))]))
        off = guest("dev-off")
        if not was_admin:
            rcrun(f"rouge-accounts admin {u} off", lines=3)
        rcrun(f"""{mgr} systemd-run --user --quiet --collect --pipe --wait --expand-environment=no sh -c 'rm -rf "$HOME/apps/{app}" "$HOME/.var/app/{app}"'""", timeout=60, lines=3)
        ev.append(f"--- environment removed {removed}; dev mode off {off}\n--- Terminal took {round(time.time() - t0)} s")


def x11_apps(v, qsock, user, checks, ev):
    """X1 to X3 (task T919, os/docs/x11-apps.md): os/tests/x11-guest.py in the signed-in user's
    session with ours, where the key and the click are the machine's. `checks` and `ev` are each
    a dictionary and a list per ID."""
    push_file(v, os.path.join(os.path.dirname(os.path.abspath(__file__)), "x11-guest.py"), "/run/g7/x11-guest.py")
    v.run("chmod 644 /run/g7/x11-guest.py")

    def guest(test, *args):
        t = time.time()
        _, o = v.run(f"python3 -I /run/g7/x11-guest.py {args[0]} {user} {' '.join(args[1:])} 2>&1 | tail -1", timeout=240)
        try:
            r = json.loads(o.strip().splitlines()[-1])
            checks[test].update({str(k): x is True for k, x in r["checks"].items()})
            ev[test].append(json.dumps(r["seen"], indent=1)[:12000])
        except (ValueError, IndexError, KeyError, TypeError, AttributeError):
            checks[test][f"{args[0]}: a result from the guest"] = False
            ev[test].append(f"no result from the guest:\n{o[-3000:]}")
            r = {}
        ev[test].append(f"--- {' '.join(args)} took {round(time.time() - t)} s")
        return r

    guest("X3", "refused")
    r = guest("X1", "start")
    # The newest app's window, clicked in its middle, then the key "a" on the machine's keyboard.
    at = r.get("seen", {}).get("B: the middle of its window")
    if at:
        press(qsock, *at)
        press_key(qsock, "a")
        guest("X1", "look")
    else:
        checks["X1"]["B's window was found to click"] = False
    guest("X2", "end", "A")
    guest("X2", "killed")
    guest("X2", "never")
    guest("X2", "end", "B")


def uncovered(f, others):
    """The places on the window at frame `f`, from its lower right, that none of the frames
    `others` is on or within 10 points of: a press there reaches that window."""
    return [(x, y) for y in range(f["y"] + f["height"] - 60, f["y"] + 60, -20)
            for x in range(f["x"] + f["width"] - 10, f["x"] + 10, -10)
            if not any(c["x"] - 10 < x < c["x"] + c["width"] + 10 and c["y"] - 10 < y < c["y"] + c["height"] + 10
                       for c in others)]


def press_key(qsock, qcode):
    """A press and release of one key of the machine's keyboard."""
    import socket
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(30)
    s.connect(qsock)
    with contextlib.closing(s), s.makefile("rw") as f:
        f.readline()
        events = ({"execute": "input-send-event", "arguments": {"events": [
            {"type": "key", "data": {"down": down, "key": {"type": "qcode", "data": qcode}}}]}} for down in (True, False))
        for c in ({"execute": "qmp_capabilities"}, *events):
            f.write(json.dumps(c) + "\n")
            f.flush()
            while not {"return", "error"} & json.loads(f.readline()).keys():
                pass
            time.sleep(0.1)
