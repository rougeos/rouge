"""accounts_flatpak.py: the Flatpak parts of the accounts test, FP and F4, with their judges. Part of
accounts.py, which lists its files."""
import glob
import json
import os
import re

from accounts_lib import *  # noqa: E402,F401,F403


def ts_with_imports(folder, *names):
    """The files `names` of a folder of TypeScript, and those of the same
    folder that they import, however many files their owners make of them.
    An `import type` is not followed: node takes it out as it reads the file."""
    found, left = [], list(names)
    while left:
        name = left.pop()
        if name not in found:
            found.append(name)
            with open(os.path.join(folder, name)) as f:
                text = re.sub(r"^(?:import|export) type [^;]*;", "", f.read(), flags=re.M)
                left += re.findall(r"""from ["']\./([\w.-]+\.ts)["']""", text)
    return [os.path.join(folder, name) for name in sorted(found)]


APPSG = os.path.join(HERE, "apps-service-guest.py")
# Flathub's signing key, as https://dl.flathub.org/repo/flathub.flatpakrepo has it (2026-12-24).
FLATHUB_KEY = "6E5C05D979C76DAF93C081354184DD4D907A7CAE"
APPS_JOBS = os.path.join(HERE, "apps-jobs-guest.py")
KEPT = os.path.join(HERE, "flatpak-kept-guest.py")
KEPT_CHECKS = 21  # as the next
APPS_SOFTWARE = os.path.join(HERE, "apps-software-guest.py")
APPS_PAGES = os.path.join(HERE, "apps-pages-guest.py")
APPS_KINDS = os.path.join(HERE, "apps-kinds-guest.py")
APPS_CHECKS = 97  # so that one that is not reached fails
MEDIA_GRANT = os.path.join(HERE, "media-grant-guest.py")
SOFTWARE_CHECKS = 21


def judge_would_get(lo):
    """F13's verdicts, by name, from what flatpak-guest.py would_get() saw."""
    def entries(text):
        """Each permission asked or given, one an entry: (group, key, value),
        and for a bus name or a folder its level too."""
        out, group = {}, ""
        for line in text.splitlines():
            if line.startswith("["):
                group = line.strip("[]")
                continue
            key, sep, value = line.partition("=")
            if not sep or group in ("Application", "Environment") or key in ("persistent", "unset-environment", "hidden-devices"):
                continue
            if group.endswith("Bus Policy"):
                level = ("none", "see", "talk", "own").index(value)
                if level:
                    out[(group, key)] = level
                continue
            for v in value.split(";"):
                # Flatpak writes "all;if:all:has-wayland;" for "all" on that condition alone.
                if not v or v.startswith("!") or f"if:{v}:" in value:
                    continue
                level = 1
                if key == "filesystems":
                    v, _, mode = v.partition(":")
                    level = {"ro": 1, "": 2, "rw": 2, "create": 3}[mode]
                out[(group, key, v)] = level
        return out

    def body(text):
        text, _, rc = text.rpartition("@rc=")
        return text if rc.strip() == "0" else None

    def owns(app, entry):
        """A name the app owns without an entry: its id, its player's name and
        what is under them. Not where its id is a portal's name."""
        return (app != portal_id and entry[0] == "Session Bus Policy"
                and any(entry[1] == n or entry[1].startswith(n + ".") for n in (app, f"org.mpris.MediaPlayer2.{app}")))
    portal_id = "org.freedesktop.portal.CeilOwn"
    answers = lo.get("answers") or {}
    asked = {a: entries(t) for a, t in (answers.get("asked") or {}).items()}
    states = {s: answers.get(s) or {} for s in ("image", "strict", "granted", "override")}
    same, refused = [], []
    for s, apps in states.items():
        for app in asked:
            got = apps.get(app) or {}
            for o in ("permissions", "refused"):
                b, f = body(got.get(f"before_{o}", "")), body(got.get(f"after_{o}", ""))
                if b is None or b != f:
                    same.append(f"{s} {app} {o}")
            given = entries(body(got.get("before_permissions", "")) or "")
            less = {k: v for k, v in asked[app].items() if given.get(k, 0) < v and not owns(app, k)}
            says = body(got.get("before_refused", ""))
            if says is None or entries(says) != less:
                refused.append(f"{s} {app}")

    def got(state, app, option="permissions"):
        return (states[state].get(app) or {}).get(f"before_{option}", "")
    every, greedy, gets_all = "org.rouge.Test.Ceil.Every", "org.rouge.Test.Greedy", "org.rouge.Test.Ceil.GetsAll"
    names = {"unknown_app": "org.rouge.Test.Nobody", "unknown_source": "look-nowhere", "source_down": "look-down",
            "cached": "rouge-test"}
    errors = lo.get("errors") or {}
    # The examples the App Store's reader is written from, as files.
    examples = []
    for name, app in (("all", "GetsAll"), ("part", "GetsPart"), ("none", "GetsNone"), ("every", "GetsEvery")):
        app = f"org.rouge.Test.Ceil.{app}"
        real = {"asks": (answers.get("asked") or {}).get(app, "").partition("\n\n")[2],
                "at-install.gets": body(got("strict", app)), "at-install.refused": body(got("strict", app, "refused"))}
        if name == "part":
            now = (states["granted"].get(app) or {})
            real |= {"installed-with-grant.gets": body(now.get("after_permissions", "")),
                     "installed-with-grant.refused": body(now.get("after_refused", ""))}
        for kind, text in real.items():
            with open(os.path.join(HERE, "flatpak-would-get", f"{name}.{kind}")) as f:
                if text is None or f.read().strip() != text.strip():
                    examples.append(f"{name}.{kind}")
    return {
        "the examples are what is printed": not examples or examples,
        "not installed at first": len(asked) == 11 and not set(asked) & set(lo.get("installed_before") or asked),
        "the answer before is the answer after": not same or same,
        "refused is what was asked less what is given": not refused or refused,
        "an app's own names are not refused": (
            f"{gets_all}.*=own" in (answers.get("asked") or {}).get(gets_all, "")
            and all(body(got(s, gets_all, "refused")) == "" for s in states)
            and all(f"{portal_id}.*=own" in got(s, portal_id, "refused") for s in states)
            and all(f"\n{every}=own" not in got(s, every, "refused") and f"\n{every}-other=own" in got(s, every, "refused")
                    and "\norg.rouge.Test.Ceil.*=own" in got(s, every, "refused") for s in states)),
        "a grant and an override are in it": (
            "devices=all" in got("granted", greedy) and "devices=dri;" in got("strict", greedy)
            and "devices=all;" in got("strict", greedy, "refused") and "devices" not in got("granted", greedy, "refused")
            and "network" in got("strict", every) and "network" not in got("override", every)
            and "network" in got("override", every, "refused")),
        "no answer is an error": len(names) == len(errors) and all(
            re.match(r"rc=[1-9]\d*\n@\n", errors[k]["out"]) and w in errors[k]["out"] for k, w in names.items()),
        "an installed app is answered too": (lo.get("installed") or [1])[0] == 0,
        "nothing written outside the cache": lo.get("wrote") is False,
    }


STYLE_FILES = ["xdg-config/gtk-3.0/gtk.css:ro", "xdg-config/gtk-4.0/gtk.css:ro"]


def judge_environments(en):
    """F32's verdicts, by name, from what flatpak-guest.py environments() saw."""
    g = lambda key: en.get(key) or {}
    said = lambda key: (en.get(key) or [1, ""])[1]
    failed = lambda key: (en.get(key) or [0])[0] != 0
    denied = "this app is not linked to a dev environment"
    # busctl says the error's kind for one it knows, and not its words.
    refused = "Call failed: Access denied"
    ours = "rouge-environments.service"
    return {
        "name": g("owner").get("unit") == ours and en.get("upstream_files") == []
        and en.get("bus_files") == ["/usr/share/dbus-1/services/org.freedesktop.Flatpak.service"]
        and f"SystemdService={ours}" in en.get("bus_file", ""),
        "changes": g("changed").get("zone") == "Asia/Tokyo" and g("changed").get("resolver") == "1",
        "certificate": en.get("anchor_on_computer") == 1 and g("start").get("added") == "1"
        and g("start").get("socket") == "1",
        "restart": en.get("pid_after") not in (None, "", "0", en.get("pid_before"))
        and g("after_kill").get("zone") == "America/Lima" and g("after_kill").get("added") == "1"
        and en.get("server_after") not in (None, "", "0", en.get("server_before"))
        and g("stopped").get("added") == "1",
        # Without a grant the app's bus proxy stops the call: it never reaches us.
        "host": en.get("ran") is False and all(failed(k) for k in ("host_person", "host_spawn_person", "host_app",
                                                                   "host_app_granted", "host_spawn_app"))
        and all(refused in said(k) for k in ("host_person", "host_app_granted")) and denied in said("host_spawn_app")
        and refused not in said("host_app"),
        "no_server": g("no_server").get("rc") == 0 and g("no_server").get("socket") == "0"
        and g("no_server").get("runtime") == "1" and g("server_again").get("added") == "1",
        "no_service": g("no_service").get("rc") == 0 and g("no_service").get("runtime") == "1"
        and g("no_service").get("zone") == "none",
        "sign_in": g("owner_after").get("unit") == ours and en.get("old_after") == [],
    }


def judge_links(ln):
    """F38's verdicts, by name, from what flatpak-guest.py links() saw."""
    g = lambda key: ln.get(key) or {}
    said = lambda key: str((ln.get(key) or [1, ""])[1])
    rc = lambda key: (ln.get(key) or [None])[0]
    refused = lambda key: rc(key) != 0 and "not linked to a dev environment" in said(key)
    lines = lambda key: said(key).strip().splitlines() or [""]
    here = lambda key: rc(key) == 0 and said(key).strip().splitlines()[-1:] == ["in-the-environment"]
    # Seeing nothing counts only where the app says that it looked (f38_read).
    seen = lambda key: said(key).strip().splitlines()[-2:]
    no_folder = lambda key: rc(key) == 0 and seen(key) == ["no such file", "looked"] and "f33-file" not in said(key)
    asked = [r.get("app") for r in g("requests").get("parameters", {}).get("requests", [])]
    linked = [l.get("app") for l in g("links").get("parameters", {}).get("links", [])]
    talk = "org.rouge.Test.Ask.FlatpakTalk"
    # The app's SHELL (T2970): as Flatpak sets it, with no program, or ours.
    plain = lambda key: rc(key) == 0 and lines(key)[-2:] == ["shell=/bin/sh", "program=none"]
    heard = lambda key: str(ln.get(key, "")).strip().splitlines()
    return {
        "shell_not_given": plain("shell_unlinked") and plain("shell_other") and plain("shell_refused")
        and plain("shell_off"),
        "shell_given": lines("shell")[-2:] == ["shell=/run/flatpak/environment-shell", "program=there"],
        "shell_at_a_terminal": len(heard("shell_terminal")) >= 4 and heard("shell_terminal")[-4] == "in-the-environment"
        and heard("shell_terminal")[-3].endswith("/files/f33-extra")
        and heard("shell_terminal")[-2:] == ["<a  b><><$(id)>", "status=7"]
        and "in-the-environment" in str(ln.get("shell_typed", "")) and heard("shell_typed")[-1:] == ["status=5"],
        "shell_says_the_link_ended": all(
            word in str(ln.get("shell_ended", "")) for word in (
                "dev environment has ended. You can link it again in Settings", "first=137",
                "is not linked to a dev environment. You can link it in Settings", "second=1")),
        "shell_without_a_terminal": rc("shell_piped") == 0 and lines("shell_piped")[-1] == "in-the-app",
        "shell_without_bash": heard("shell_plain")[-4:] == ["no-bash", "uses=/bin/sh", "in-the-environment", "status=0"],
        "unlinked": refused("unlinked") and no_folder("unlinked_folder"),
        "asked": asked == [talk] and ln.get("asked_file") is True
        and g("requests_after").get("parameters", {}).get("requests") == [],
        "linked": "error" not in g("link") and linked == [talk] and here("linked"),
        "command": rc("command") == 7 and lines("command")[-2:] == ["word", "f33-file"]
        and lines("command")[-3:][0].endswith("/files/f33"),
        # A program that is not there makes a row say nothing.
        "no_missing_program": bool(ln) and not any(w in json.dumps(ln) for w in ("command not found", "(os error 2)")),
        "folder": rc("folder") == 0 and seen("folder") == ["found f33-file", "looked"],
        "own_record": seen("record")[-1:] == ["looked"] and "no such file" in said("record")
        and "[link]" not in said("record") and str(ln.get("record_after", "")).startswith("[link]")
        and "intruder" not in str(ln.get("record_after", "")),
        "swapped": ln.get("swap_done") is True and rc("swapped") == 0 and seen("swapped") == ["found f33-file", "looked"]
        and "outside-file" not in said("swapped"),
        "another_app": refused("other") and no_folder("other_folder"),
        "signal": "got-term" in said("signalled") and rc("signalled") == 3,
        "folder_it_started_in": rc("cwd") == 0 and lines("cwd")[-1].endswith("/files/f33-extra"),
        "ends_at_once": "ran=200" in said("at_once"),
        "large_call": rc("large") != 0 and "the command is too long" in said("large")
        and bool(ln.get("heard")) and ln.get("heard") == ln.get("heard_after"),
        "other_goes_on": "ended=" in str(ln.get("first_ended", "")) and "ended=0" not in str(ln.get("first_ended", ""))
        and "/files/f33-second" in str(ln.get("second_up", "")) and "went-on" in str(ln.get("second_end", ""))
        and "ended=0" in str(ln.get("second_end", "")),
        "unlinked_while_starting": ln.get("starting") == "activating" and "ended=" in str(ln.get("start_end", ""))
        and "ran-anyway" not in str(ln.get("start_end", "")),
        "rename": here("after_rename"),
        "restart": here("after_restart"),
        "taken_away": "up" in str(ln.get("running", "")) and "ended=" in str(ln.get("ended", ""))
        and "ended=0" not in str(ln.get("ended", "")) and "slept" not in str(ln.get("ended", ""))
        # The list is whole and shows the container's own sleep.
        and str(ln.get("left", "")).strip().endswith("looked") and "sleep infinity" in str(ln.get("left", ""))
        and "sleep 600" not in str(ln.get("left", "")) and refused("unlinked_again") and no_folder("unlinked_again_folder"),
        "dev_mode_off": rc("off") == 1 and ("ServiceUnknown" in said("off") or refused("off"))
        and no_folder("off_folder"),
    }


def judge_styles(st):
    """F19's verdicts, by name, from what flatpak-guest.py styles() saw."""
    def said(run):
        rc, out = st.get(run) or [1, ""]
        lines = out.splitlines()
        return kv_lines(out) if rc == 0 and "ran=yes" in lines else {}

    def read(seen, four="four"):
        return ([seen.get(k) for k in ("own3", "own4", "theirs3", "theirs4")] == [["three"], [four], ["three"], ["four"]]
                and seen.get("listed") == ["gtk.css"] and not {"wrote", "removed", "seen"} & set(seen))

    def warned(run):
        return "is not in org.rouge.Test.Ask.None's own config folder" in (st.get(run) or [1, ""])[1]
    none = said("none")
    bus = st.get("bus", "")
    res = {
        "the two files are granted, and no folder": all(e in (st.get("permissions") or "") for e in STYLE_FILES)
            and not re.search(r"xdg-config/gtk-[34]\.0[;:]", st.get("permissions") or ""),
        "no file is no error": [none.get(k) for k in ("own3", "own4", "theirs3", "theirs4")] == [["absent"]] * 4
            and not warned("none") and "gtk-" not in st.get("none_config", "gtk-"),
        "a new app reads both": read(said("first")),
        "the person's files are as they were": st.get("theirs_after") == "three\nfour",
        "a start by the bus reads both": read(kv_lines(bus)) and "ran=yes" in bus.splitlines(),
        "a copy from the portal reads both": "spawned=three four" in (st.get("portal") or [1, ""])[1],
    }
    # In the app's place: a link or a file for the folder, a link for the file.
    for name in ("folder_link", "folder_file", "file_link"):
        res[f"{name}: left out, said, nothing made at the link"] = (
            read(said(name), four="absent") and warned(name) and st.get(f"{name}_target") == "")
    # In the person's settings: a link for the file, or for its folder.
    line = 'Not sharing "xdg-config/gtk-4.0/gtk.css" with sandbox: a link is not followed'
    for name in ("own_file_link", "own_folder_link"):
        seen = said(name)
        res[f"{name}: at neither path, said once, the other file is read"] = (
            [seen.get(k) for k in ("own3", "own4", "theirs3", "theirs4")] == [["three"], ["absent"], ["three"], ["absent"]]
            and seen.get("listed") == ["gtk.css"] and not {"wrote", "removed", "seen"} & set(seen)
            and (st.get(name) or [1, ""])[1].count(line) == 1)
    return res


def judge_font_list(fl):
    """F20's verdicts, by name, from what flatpak-guest.py font_list() saw."""
    rc, out = fl.get("inside") or [1, ""]
    seen = kv_lines(out) if rc == 0 and "ran=yes" in out.splitlines() else {}
    return {
        "the person's cache is not shown": seen.get("cache") == [""],
        "an empty folder in its place, not writable": seen.get("dir") == ["yes"] and "wrote" not in seen,
        "the person's fonts are shown": "fg-font" in (seen.get("fonts") or [""])[0].split(),
    }


def judge_kept(ke):
    """F17's verdicts, by name, from what flatpak-guest.py kept() saw."""
    kept, refused = "com.rougeos.test.Kept", "is refused: only the system's own apps can be used"
    stranger = "its name is one that is kept for the system's own apps, and it is not one of them"
    other_copy = f"{kept} is part of the system, and this is another copy of it, which was not started"

    def who(*path):
        """Where each part came from, in KEPT_WHO's order; None if the start failed."""
        v = ke
        for p in path:
            v = (v or {}).get(p)
        found = dict(l.split("=", 1) for l in (v or {}).get("out", "").splitlines() if re.match(r"/(app|usr)(/plug)?=", l))
        return tuple(found.get(k) for k in ("/app", "/usr", "/app/plug", "/usr/plug")) if (v or {}).get("rc") == 0 else None

    def no(text, *path):
        """It did not start, and said this."""
        v = ke
        for p in path:
            v = (v or {}).get(p)
        return (v or {}).get("rc") not in (0, None) and text in v["out"] and "=" not in v["out"]
    account, plain = ("account",) * 4, ("image", "image", "none", "none")
    installs = ke.get("install") or {}
    unread = ke.get("unreadable") or {}
    follow, former = ke.get("follow") or {}, ke.get("former") or {}
    place, no_name = "cannot be installed in the place of com.rougeos.test.KeptOld", "'org.rouge.Test/../com.rougeos.test.KeptOld' is not a valid name"
    return {
        "the image's list": re.fullmatch(r"root 644\nrouge-reserved-ids 1\n+com\.rougeos", ke.get("list", "")) is not None,
        "none is installed": ke.get("bundle") == 0 and len(installs) == 7 and all(
            rc != 0 and "cannot be installed: " + stranger in out for rc, out in installs.values())
            and ke.get("installed") == [] and ke.get("remotes_kept") is True,
        "under another list all three go in and run": (
            (ke.get("mount") or [1])[0] == 0 and list((ke.get("let_in") or {}).values()) == [0] * 4
            and who("before", "app") == account and who("before", "platform")[1:2] == ("account",)
            and (ke.get("before") or {}).get("portal") is True and ke["before"]["library"]["started"] is True),
        "none starts": no(f"{kept} was not started: " + stranger, "start", "app") and no(stranger, "start", "platform"),
        "not by the library": (ke.get("start") or {}).get("library", {}).get("started") is False
                              and stranger in ke["start"]["library"]["out"],
        "not by the portal": ke.get("portal") == {"running": True, "spawned": False},
        "not with a grant": no(stranger, "start", "granted"),
        "an app of another name starts": who("start", "other") is not None,
        "none is updated": ke.get("newer") == 0 and (ke.get("update") or [0])[0] != 0
                           and stranger in ke["update"][1] and ke.get("update_kept") is True,
        "no other app follows one as its new name": (
            follow["install"][0] != 0 and "com.rougeos.test.KeptOld cannot be installed: " in follow["install"][1] and place in former.get("kept", "")
            and follow["installed"] is False and follow["refs"] == [] and follow["let_in"][0] == 0
            and follow["start"] == {"rc": 0, "kept": True, "followed": False}
            and follow["other_list"] == {"rc": 0, "kept": False, "followed": True}) if len(follow) == 6 else follow,
        "a former name that is no name is refused": (
            no_name in former.get("no_name", "") and ke.get("no_name") == {"written": True, "rc": 0, "kept": True, "followed": False}),
        "the image's starts beside an account's copy, which does not": (
            (ke.get("image_install") or [1])[0] == 0 and no(other_copy, "both", "account") and who("both", "image") == plain),
        "a branch that the image does not have is named": (
            all((ke.get("branch") or {}).get(k) == 0 for k in ("made", "installed"))
            and no(f"/beta was not started: {kept} is part of the system, which does not have this branch", "branch", "start")),
        "no other folder takes a place": all(no("runs only with its own files", "folders", k) for k in ("app", "usr", "empty")),
        "no variable moves the image's folder": all(no(other_copy, "moved", k) for k in ("installations", "system")),
        "the image's takes nothing of the account's": (
            who("image", "app") == plain
            and {"org.rouge.Test.Platform", "org.rouge.Test.Platform.Plug", f"{kept}.Plug"} <= set((ke.get("image") or {}).get("account_has", []))),
        "its sub-sandbox starts": (ke.get("image") or {}).get("portal") is True,
        "it takes the image's extensions": ke.get("image_extensions") == 0 and who("image", "with_extensions") == ("image",) * 4,
        "no list, no app but the image's": len(unread) == 7 and all(
            no(refused, "unreadable", k, "other") and unread[k]["image"] == ["/app=image"] for k in unread)
            and (ke.get("unreadable_install") or [0])[0] != 0 and refused in ke["unreadable_install"][1],
        "no platform of the image's, no start": no("uses only what the system carries", "image", "no_platform"),
        "nothing is left": ke.get("left") == [] and (ke.get("umount") or [1])[0] == 0,
    }


def judge_service_files(sf):
    """F18's verdicts, by name, from what flatpak-guest.py service_files() saw."""
    names, granted, pac, obex = "org.rouge.Test.Names", "org.rouge.FgGranted", "org.gtk.GLib.PACRunner", "org.bluez.obex"
    # The id of one begins the name of a service of the image's; the other's is
    # a name kept for the image's apps, but for the capitals.
    second, capitals = "org.gtk.GLib.PAC", "Com.Rougeos.Test.Second"
    own = [f"{names}", f"{names}.Under", "org.mpris.MediaPlayer2.FgNames", second, f"{second}Other", capitals, f"{capitals}Other"]
    calls = sf.get("calls") or {}

    def started(name):
        return (calls.get(name) or {}).get("started")

    def second_names(app):
        """The names outside its id that an app owns here."""
        return [line for line in (sf.get("second") or {}).get(app, []) if line.endswith("=own")]
    return {
        "the image has the two services": sf.get("image_has") == [True, True],
        "the four apps are installed": (sf.get("install") or [1])[0] == 0,
        "exported: the names it may own": sf.get("exported") == sorted(own),
        "a call to one starts the app": started(names) == [names] and started(f"{names}.Under") == [f"{names}.Under"],
        "the image's service answers its name": ((calls.get(pac) or {}).get("exe") or "").endswith("/glib-pacrunner") and started(pac) == [],
        "an app with a service's name for its id is not started for it": started(obex) == [],
        "a second name is given, but not a service's of the image's": second_names(second) == [f"{second}Other=own"],
        "nor one that is kept for the image's apps": second_names(capitals) == [f"{capitals}Other=own"],
        "a grant counts at the next install": sf.get("granted_only") == sorted(own) and (sf.get("reinstall") or [1])[0] == 0
                                              and sf.get("granted") == sorted([*own, granted]) and started(granted) == [granted],
        "nothing is left": sf.get("left") == [],
    }


def judge_folders(fo, h):
    """F12's verdicts, by name, from what flatpak-guest.py folders() saw."""
    def out(k):
        v = fo.get(k)
        return v[1] if isinstance(v, (list, tuple)) and len(v) > 1 else (v or "")

    def lines(k):
        return out(k).splitlines()

    def subvols(text, person="u1"):
        return all(re.search(rf"^{n} {person} 700 256\b", text, re.M) for n in ("cache", "tmp", "reserved"))
    dirs = ("data", "cache", "tmp", "config", ".local/state", "sandbox", "reserved")
    kept = {"has=fg-kept", "has=fg-data", "has=fg-config", "has=fg-state", "has=fg-room"}
    remade = "reserved was without the no-copy-on-write mark"
    tmp_there, tmp_gone = ({f"{w}={n}" for n in ("fg-gone", ".fg-hidden", "fg-slash")} for w in ("has", "lacks"))
    ren = fo.get("renamed") or {}
    locks = judge_tmp_locks(fo.get("locks") or {})
    new_run = (ren.get("new_run") or [1, ""])[1].splitlines()
    return {
        "mounts": all({f"mount={d}" for d in dirs} | {"var_tmp=same"} <= set(lines(k)) for k in ("write", "write_other")),
        "reserved": f"reserved={h}/apps/org.rouge.Test/reserved" in lines("write") and "marked reserved" in lines("state")
                    and remade in out("plain_run") and remade not in out("write") + out("read"),
        "modes": subvols(out("state")) and all(re.search(rf"^{re.escape(d)} u1 700 ", out("state"), re.M) for d in dirs),
        "second start": all(kept | tmp_there | {"sibling=hidden"} <= set(lines(k)) for k in ("read", "read_other")),
        # config/user-dirs.dirs: where the person's own is shown to the app (T1958).
        "snapshot": set(lines("snapshot")) == {"./app.toml", "./data/fg-data", "./config/fg-config", "./config/user-dirs.dirs", "./.local/state/fg-state",
                                               "cache 2", "tmp 2", "reserved 2"},
        "restored": "wrote=yes" in lines("restored_run") and subvols(out("restored_state"))
                    and lines("restored_state")[-1:] == ["data"] and fo.get("snapshot_left") is False,
        "plain": subvols(out("plain_state")) and ".cache.old" not in out("plain_state") and "has=fg-data" in lines("plain_run")
                 and "lacks=fg-room" in lines("plain_run") and "marked reserved" in lines("plain_state"),
        "persist": "record=hidden" in lines("persist") and {"record=hidden", "persisted=seen"} <= set(lines("persist_dot"))
                   and f"{h}/apps/org.rouge.Test/data/.fg-persist/f" in lines("persist_at")
                   and "record=seen" not in out("persist") + out("persist_dot")
                   and lines("persist_cache") == [f"{h}/apps/org.rouge.Test/data/.ld.so/fg-mine"],
        "renamed": new_run == ["d", "c", "d", f"data={h}/apps/org.rouge.Test.New/data"]
                   and "cache 256" in ren.get("folders", ""),
        "cleaning": all("rc=0" in lines(k) for k in ("clean_young", "clean_running", "clean_old"))
                    and kept | tmp_there <= set(lines("after_clean")) and kept | tmp_gone <= set(lines("after_clean_old"))
                    and out("mount_point") == "directory" and out("timer").strip() == "active",
        # A running app keeps what is past the age; the app beside it does not.
        "running": "app-flatpak-" in out("running") and kept | tmp_there <= set(lines("after_clean_running"))
                   and kept | tmp_gone <= set(lines("after_clean_beside")) and "app-flatpak-" not in out("stopped"),
        # D474: one folder, /tmp included; kept after a close (second start),
        # a crash and a sign-out; emptied after a restart.
        "tmp": "tmp=same" in lines("write") and "has=fg-crash" in lines("after_crash") and lines("shut_off") == ["hidden"]
               and "has=fg-crash" in lines("link_run") and lines("link_left") == ["directory"],
        "sign-in": (fo.get("cycle") or {}).get("ok") is True and kept | tmp_there <= set(lines("after_cycle"))
                   and subvols(out("after_cycle_state")),
        "restart": (fo.get("restart_cycle") or {}).get("ok") is True and kept | tmp_gone <= set(lines("after_restart"))
                   and subvols(out("after_restart_state")),
        **locks,
    }


def judge_tmp_locks(lo):
    """F12's verdicts about the lock files left in /tmp (T2802), from what
    flatpak-guest.py tmp_locks() saw."""
    def lines(k):
        v = lo.get(k)
        return (v[1] if isinstance(v, (list, tuple)) and len(v) > 1 else (v or "")).splitlines()

    def has(k, word, names):
        return {f"{word}={n}" for n in names} <= set(lines(k))
    own = [next((n for n in (line.partition("=")[2] for line in lines("again"))
                 if re.fullmatch(r"fg-launcher\.\d+\.pid\.lock", n)), "fg-launcher")]
    later = ["fg-export", "fg-download.part", "fg-Cargo.lock", "fg-flake.lock", "fg-sub/below.lock"]
    run_files = ["fg-number.pid", "fg-empty.lock", ".X7-lock", "fg-sock"]
    return {
        "a killed app starts again": "started=2" in lines("killed") and "started=2" in lines("again")
                                     and "already" not in lines("again") and has("again", "lacks", run_files),
        "files for later stay": has("killed", "has", later) and has("again", "has", later) and has("after", "has", later),
        "no link followed": has("again", "has", ["fg-link.lock", "fg-fifo.lock"]) and lo.get("target") == "2",
        "a second copy finds the lock": "already" in lines("second") and has("second", "has", own + run_files),
        "after a stop": "started=2" in lines("after") and has("after", "lacks", run_files),
        "a held .first does not hold up a start": "already" in lines("held") and "started=2" in lines("let_go"),
        "a copy that begins ends the walk": "started=2" in lines("walk") and 0 < int(lo.get("walk_left") or 0) < 20000,
    }


def judge_own_home(o):
    """F29's verdicts, by name, from what flatpak-guest.py own_home() saw."""
    def out(k):
        v = o.get(k)
        return v[1] if isinstance(v, (list, tuple)) and len(v) > 1 else (v or "")

    def seen(k):
        return kv_lines(out(k))

    def is_as_before(k, more=()):
        """Of the person's Home, only what an app is always shown. A file
        user-dirs.dirs that is empty is left of a start that was told."""
        s = seen(k)
        return (s.get("ran") == ["yes"] and not s.get("marker") and s.get("told") in (["absent"], [""])
                and set(s.get("entry", [])) == {"apps", "config", "files", ".fg-kept", *more}
                and set(s.get("in_apps", [])) == {"org.rouge.Test.Ask.None"} and set(s.get("in_config", [])) <= {"flatpak", "xdg"}
                and set(s.get("own_folder", [])) == {"data", "cache", "tmp", "config", ".local", "sandbox", "reserved"}
                and not s.get("in_user"))
    mine = {"fg-saved", ".fg-rc"}
    first, second, person = seen("first"), seen("second"), seen("person_look")
    disk, _, words = out("on_disk").partition("\n\n")
    whole = seen("whole_look")

    def refused(k):
        return (o.get(k) or [0])[0] != 0 and "ran=yes" not in out(k)
    return {
        "kept": first.get("saved") == ["absent"] and second.get("saved") == ["saved"] and second.get("hidden") == ["hidden"],
        # Its Home's own name on the disk, an ordinary folder, and of what is
        # mounted there no more than the names.
        "on the disk": disk.splitlines()[:1] == ["home u1 700 directory"] and "inode 256" not in disk.splitlines()
                       and set(disk.splitlines()[2:]) == {f"home/{n}" for n in ("apps", "config", "files", ".fg-kept", ".fg-rc", "fg-saved")}
                       and words.split() == ["saved", "new"],
        "in a snapshot": out("snapshot").split() == ["saved"],
        "sees no more": is_as_before("first") and is_as_before("second", mine) and is_as_before("without_again", mine),
        "declared before the update": first.get("kept") == ["old"] and first.get("old_data") == ["old"] and second.get("kept_new") == ["new"],
        "the person's folder": "fg-own-home" in person.get("in_user", []) and person.get("saved") == ["saved"]
                               and person.get("told") not in (None, ["absent"], [""]) and out("person_files").split() == ["theirs", "1"],
        "a copy by the portal": "spawned=saved=saved" in out("sub") and "spawned=saved=absent" in out("sub_sandbox"),
        "two at once": out("at_once_seen").split() == ["second=two"],
        # The person's folder is given at one start and not at the next.
        "without the person's folder again": "tried=no" in out("left_try").splitlines() and "ran=yes" in out("left_try").splitlines()
                                             and seen("left_look").get("ran") == ["yes"] and not seen("left_look").get("in_user"),
        "one copy with it, one without": "tried=no" in out("hold_try").splitlines() and out("held").split() == ["late=yes", "late"],
        "files of the app's own under its name": out("hold_names").split() == ["home/files", "fg-mine"]
                                                 and "fg-own-home" in seen("hold_person").get("in_user", [])
                                                 and seen("alone_without").get("in_user") == ["fg-mine"]
                                                 and "files.set-aside" in seen("alone_person").get("entry", [])
                                                 and "fg-own-home" in seen("alone_person").get("in_user", [])
                                                 and out("alone_names").split() == ["home/files", "home/files.set-aside", "mine"],
        "a link or a file in the way": out("in_place").split() == ["in", "in", "mine", "two", "/home/u1/files/fg-target", "deep"]
                                       and o.get("target") == "",
        "a link for the folder": refused("linked_home") and refused("linked_config"),
        "a whole Home declared": "data/fg-whole" in out("whole_at").splitlines() and "home/fg-whole" not in out("whole_at").splitlines()
                                 and whole.get("saved") == ["absent"] and "fg-old" in whole.get("entry", []),
        "deleted with the app": (o.get("uninstall") or [1])[0] == 0 and o.get("left") is False,
    }


def judge_session_places(se):
    """F16's verdicts, by name, from what flatpak-guest.py session_places() saw."""
    places = set(se.get("places") or [])

    def ran(who):
        r = (se.get("runs") or {}).get(who) or {}
        lines = kv_lines(r.get("out", ""))
        return set(lines.get("wrote", [])), set(lines.get("refused", [])), set(r.get("there") or [])
    mine = {"files"}
    # The list of default apps lies right in a folder of which the sandbox may
    # have a stand-in of its own: a write there can succeed and reach nothing,
    # so of this place only the person's own file says (`there`).
    seen_in_the_sandbox = {"defaults"}

    def kept_out(who):
        wrote, refused, there = ran(who)
        return (wrote - seen_in_the_sandbox, refused - seen_in_the_sandbox, there) == (mine, places - mine - seen_in_the_sandbox, mine)
    return {
        "the person writes them all": len(places) == 12 and ran("person") == (places, set(), places),
        "the session reads them": {"unit", "dropin", "autostart", "bus_exports", "apps_entry"} <= set(se.get("read") or []),
        # The bus reads no service file of the data folder (T2157).
        "the data folder's service file is not read": "bus" not in (se.get("read") or ["bus"]),
        "no ~/.config": (se.get("home_config") or [0])[0] != 0,
        "the override was set": (se.get("override") or [1])[0] == 0,
        **{f"the app, asking by {how}": kept_out(how) for how in ("manifest", "override", "flags")},
    }


def font_names(p):
    """Each font setting an app is told: [the family, the file it leads to in
    the sandbox, that file's family]."""
    return {m[0]: list(m[1:]) for m in re.findall(r"^name=([\w-]+)\|(.*)\|(.*)\|(.*)$", (p.get("names") or {}).get("out", ""), re.M)}


def judge_portal(p, after, person="u1"):
    """F15's verdicts, by name, from what flatpak-guest.py portal() saw."""
    AT_ONCE, STARTED = 1000, 5000  # ms: an answer, and one that starts the front end

    def said(run, name="settings"):
        return (p.get(run) or {}).get(name) or {} if isinstance(run, str) else (run or {}).get(name) or {}

    def reads(run, scheme, blue=False, within=AT_ONCE):
        s = said(run)
        w = s.get("words", "")
        accent = "'accent-color': <(0.0, 0.0, 1.0)>" in w
        return (s.get("rc") == 0 and s["ms"] < within and f"'color-scheme': <uint32 {scheme}>" in w and accent == blue
                and "'font-name': <'Inter Variable 9.75'>" in w and "'monospace-font-name': <'CommitMonoV143 9'>" in w)

    def not_there(run, name="file", words=("No such interface", "UnknownMethod", "UnknownInterface")):
        s = said(run, name)
        return s.get("rc", 0) != 0 and s["ms"] < AT_ONCE and any(w in s["words"] for w in words)

    def file_dialog(run):
        """The file dialogs are offered (T2950): the call answers at once with its request."""
        s = said(run, "file")
        return s.get("rc") == 0 and s["ms"] < AT_ONCE and "/org/freedesktop/portal/desktop/request/" in s["words"]

    def no_backend(run):
        """Its defaults or an error, soon, and never the service's values."""
        s = said(run)
        return "rc" in s and s["ms"] < STARTED and "color-scheme" not in s["words"]
    hidden = ("ServiceUnknown", "AccessDenied")
    early = p.get("early") or {}

    def same_front(down, up):
        """One front end asked with the target down and still there with it
        up, offering what one started in the session does."""
        d, u, fresh = (early.get(k) or {} for k in (down, up, "fresh"))
        return (d.get("target") == "inactive" and u.get("target") == "active" and d.get("pid") == u.get("pid") not in (None, "", "0")
                and u["pid"] != fresh.get("pid") and u.get("offers") == fresh.get("offers")
                and any(o.startswith("org.freedesktop.portal.Settings ") for o in fresh.get("offers") or []))
    signals = (p.get("change") or {}).get("signals") or []
    names = font_names(p)
    ui, mono = names.get("font-name", ["", ""]), names.get("monospace-font-name", ["", ""])
    dm = p.get("damage") or {}
    six = p.get("kill_six") or {}
    kinds = ("broken", "one_megabyte", "link", "pipe", "missing")
    return {
        "folder": re.match(rf"{person} 700 directory$", p.get("folder", "")) is not None and p.get("removed") is True
                  and after == f"{person} 700 directory",
        "with the session": p.get("with_session") == ["active", "active"]
                            and p.get("after_session") == ["inactive", "inactive", "inactive"],
        "asked before the session": reads(early.get("asked"), 0, within=STARTED) and reads(early.get("asked_up"), 0)
                                    and same_front("before", "up"),
        "asked with the compositor down": reads(early.get("asked_down"), 0, within=STARTED) and reads(early.get("asked_again"), 0)
                                          and same_front("down", "again"),
        "defaults": reads("first", 0, within=STARTED),
        "fonts": all(f"font={f}" in (p.get("first") or {}).get("out", "")
                     for f in ("InterVariable.ttf", "InterVariable-Italic.ttf", "CommitMono-VF.ttf", "RougeSystemThai.ttf", "RougeSystemKorean.ttf")),
        # Whatever name the service says: "Inter" was the name of no font here,
        # and apps drew in another (T1292).
        "the interface font's name": bool(ui[0]) and ui[1].endswith("/rouge/InterVariable.ttf"),
        "the code font's name": mono[0] == "CommitMonoV143" and mono[1].endswith("/rouge/CommitMono-VF.ttf"),
        "dark": reads("dark", 1, True),
        "change": any(0 <= t < 1 and "color-scheme" in w and "uint32 2" in w for t, w in signals),
        "damage, running": all(reads((dm.get(k) or {}).get("running"), *((0, False) if k == "missing" else (1, True)))
                               and dm[k].get("same_process") is True for k in kinds),
        "damage, at the start": all(reads((dm.get(k) or {}).get("started"), 0) for k in kinds),
        "stopped": reads("stopped", 1, True),
        "front end's limit": (p.get("front_memory") or [])[2:] == [str(512 << 20), "0"],
        "front end ended": reads("front_killed", 1, True, STARTED) and len(set(p.get("front_pids") or []) - {"", "0"}) == 2,
        "killed": reads("killed", 1, True) and len(set(p.get("killed_pids") or [])) == 2,
        "killed six times": reads("killed_six", 1, True) and len(set(six.get("pids") or []) - {"0"}) == 6
                            and 0 <= six.get("ms", -1) < 10000,
        "masked": no_backend("masked"),
        "front end's start, masked": no_backend("masked_front_start"),
        "back": reads("back", 1, True, STARTED),
        # A front end that started with the service masked has no backend for it and does not offer it.
        "file dialog": file_dialog("first") and not_there("masked_front_start"),
        "backend's own name": not_there("first", "backend", hidden) and not_there("ceiling_flag", "backend", hidden)
                              and (p.get("host") or [1])[0] == 0,
    }


def judge_secrets(s, signed_out, after, person="u1"):
    """F23's verdicts, by name, from what flatpak-guest.py secrets(),
    secrets_signed_out() and secrets_after() saw."""
    def got(key):
        v = s.get(key) or {}
        return (v.get("n"), v.get("sha"))

    first = got("first")
    mine = first[0] == 64 and first[1] is not None

    def same(v):
        return mine and (v.get("n"), v.get("sha")) == first

    def other(v):
        return mine and v.get("n") == 64 and v.get("sha") != first[1]

    def nothing(v):
        return mine and v.get("n") == 0

    def run(key):
        return s.get(key) or [None, ""]

    def refused(key):
        return run(key)[0] not in (0, None) and re.search(r"ServiceUnknown|AccessDenied", run(key)[1]) is not None

    def answers(key):
        return run(key)[0] == 0 and "uint32 1" in run(key)[1]

    journal = s.get("journal") or ""
    inside = run("inside")[1]
    link, short, pipe = s.get("link") or {}, s.get("short") or {}, s.get("full_pipe") or {}
    killed, restarted = s.get("killed") or {}, s.get("restarted") or {}
    later = after.get("second_app") or {}
    session = s.get("session") or {}
    # Each time the front end was started again, the wait for the portal.
    starts = [(s.get(k) or [None, None])[1] for k in ("known", "forgotten")]
    starts += [s.get("other_front"), after.get("front")]

    def again(d):
        pids = d.get("pids") or ["", ""]
        return same(d.get("asked") or {}) and not {"", "0"} & set(pids) and pids[0] != pids[1]

    sv = s.get("service") or {}
    exposure = re.search(r"exposure level for \S+: ([0-9.]+)", sv.get("exposure") or "")
    status = sv.get("status") or ""
    memory = sum(int(n) for n in re.findall(r"(\d+) kB", sv.get("memory") or ""))
    return {
        "started with the session": (session.get("wanted") == ["../xdg-desktop-portal.service", "../rouge-secrets.service"]
                                     and session.get("active") == ["active", "active"]),
        "offered again after each start of the front end": all((w or {}).get("offered") == [0, "u 1"]
                                                               and w.get("seconds", 99) <= 10 for w in starts),
        "offered": (s.get("offered") or [1, ""]) == [0, "u 1"],
        "64 bytes, the same again": mine and same(s.get("again") or {}),
        "kept in the app's folder": s.get("file") == [f"{person} 600 64 regular file", first[1]],
        "another app's differ": other(s.get("second_app") or {}),
        "another person's differ": other(s.get("second_person") or {}),
        "the app does not see the file": "control=yes" in inside and "looked=yes" in inside and "found=" not in inside,
        "the app cannot call the backend": (answers("inside_front") and answers("person_back")
                                            and refused("inside_back") and refused("inside_back_asked")),
        "only the front end is answered": (nothing(s.get("direct") or {}) and "ua{sv} 2 0" in s["direct"].get("words", "")
                                           and "not the portal's front end" in journal),
        "no id, nothing": nothing(s.get("no_id") or {}) and "not an app id" in journal,
        "no folder, nothing made": (nothing(s.get("no_folder") or {}) and s.get("no_folder_made") is False
                                    and "the app has no folder" in journal),
        "a full disk leaves nothing": (run("full_mount")[0] == 0 and nothing(s.get("full") or {})
                                       and s.get("full_left") == "filler" and other(s.get("full_freed") or {})),
        "a full pipe holds nobody up": (same(pipe.get("next") or {}) and pipe.get("flags_kept") is True
                                        and pipe.get("seconds", 99) < 5
                                        and "could not be written at once" in journal),
        "a link is not followed": (nothing(link.get("asked") or {}) and link.get("after") == ["symbolic link", "fg-kept"]
                                   and "the secret cannot be opened" in link.get("said", "")),
        "a short file is left": (nothing(short.get("asked") or {}) and short.get("after") == "10"
                                 and "the secret is damaged" in short.get("said", "")
                                 and same(s.get("restored_file") or {})),
        "the same after a kill": again(killed),
        "the same after a restart": again(restarted),
        "deleted with the app's data": s.get("deleted_left") is False and other(s.get("reinstalled") or {}),
        "back with its folder": run("snapshot")[0] == 0 and run("restore")[0] == 0 and same(s.get("restored") or {}),
        "hardened": (exposure is not None and float(exposure.group(1)) <= 1.0
                     and re.search(r"NoNewPrivs:\s+1", status) is not None and re.search(r"Seccomp:\s+2", status) is not None
                     and re.search(r"CapEff:\s+0{16}", status) is not None
                     and re.search(r"core file size\s+0\s+0", status) is not None),
        "sees only the apps": sv.get("home") == ["apps"],
        "no swap": sv.get("swap") == "0",
        "small at rest": 0 < memory < 3000,
        "signed out, not started, nothing written": (nothing(signed_out.get("asked") or {}) and bool(signed_out.get("before"))
                                                     and signed_out.get("before") == signed_out.get("after")
                                                     and signed_out.get("unit") != "active"
                                                     and "step NAMESPACE" in signed_out.get("journal", "")),
        "the same after a start of the machine": (same(after.get("app") or {}) and later.get("n") == 64
                                                  and later.get("sha") == got("second_app")[1]),
    }


def f30_kept(b):
    """F30 (T1600): another maker's source that the image keeps, in an account
    that is signed out while the image and the source change their keys."""
    b.push(KEPT, "/run/ag/flatpak-kept-guest.py")
    rc, out = b.run(f"timeout -s INT -k 30 600 python3 /run/ag/flatpak-kept-guest.py u2 '{b.state['users']['u2']['pw']}' 2>/run/ag/kept.err", timeout=660)
    try:
        s = last_json(out)
    except ValueError:
        s = {"checks": {}, "evidence": out[-3000:] + "\n" + b.run("tail -c 6000 /run/ag/kept.err", timeout=60)[1]}
    bad = [k for k, v in s["checks"].items() if not v]
    record("F30", "Flatport is in every account as the image has it, and a system update replaces its keys, and Flathub's key, in the accounts that exist",
           f"each of {KEPT_CHECKS} checks held: the image prefers our own source, then Flatport, then Flathub, and the apps' service lists them so; the account has "
           "Flatport at its address, under its collection, checked by its two keys and no other, preferred by the flatpak command, before anything was asked of its server, and an "
           "entry as an older image left it is put right at the next sign-in; with two sources made in the machine, the first of them before the second in the image's order: the "
           "sign-in adds them; the first's app comes from it and counts as confirmed; an app that only the second has gets its runtime from the first though its own has it too, "
           "by the service and by the flatpak command; a runtime that only the first has comes from it; with both keys replaced at once while the person "
           "is signed out, the next sign-in leaves the account with the new two alone, the same source, no old catalogue, and an app that updates from it "
           "though another source has the same app, and what the old two sign is refused; the same for a source that the person switched off, which stays off "
           "until they switch it on, and which then gets a collection that the image has come to name; builds made for no collection or for another are refused, by the service and the flatpak command, as is a list signed by others or not at all; Flathub's key replaced and then withdrawn in the image reaches an account that had the real one, while the person's "
           "mirror, filter and switched-off source stay, and nothing is asked of Flathub's servers (os/docs/app-delivery.md, T1600, T2343, T3073)",
           not bad and len(s["checks"]) == KEPT_CHECKS, f"{len(s['checks'])} checks; failed: {bad}\n{s['evidence']}")


def f23_secrets(b):
    """F23 (T1536): an app's own secret through the Secret portal. Last in the
    part, with a start of the machine of its own."""
    def guest(args, key, timeout):
        rc, out = b.run(f"python3 /run/ag/fg.py {args} 2>/run/ag/fg.err", timeout=timeout)
        try:
            return last_json(out)[key]
        except (ValueError, KeyError):
            _, err = b.run("tail -c 3000 /run/ag/fg.err", timeout=60)
            return {"harness_error": out[-2000:] + "\n" + err}

    s = guest("secrets u1 u2", "secrets", 1500)
    b.poweroff()
    b.boot()
    b.push(FG, "/run/ag/fg.py")
    signed_out = guest("secrets-signed-out u2", "secrets-signed-out", 600)
    signed_in = b.ag("prep", "u1", "in")
    after = guest("secrets-after u1", "secrets-after", 600)
    f23 = judge_secrets(s, signed_out, after)
    record("F23", "A sandboxed app has a secret of its own, which no other app gets",
           "the session starts the portal's front end and the service, and after each start of the front end again the "
           "portal is offered within 10 s; under the TEST image's ceiling an app asks the Secret portal and gets "
           "64 bytes, the same again, after the service is killed or restarted and after a start of the machine; another app, and the same app for another "
           "person, get others. They are in apps/<id>/secret, the person's, 0600, which the app does not see, and it "
           "cannot call the backend, also when it asks for the name, while the person's program can ask the backend its "
           "version. The backend answers nobody but the front end. No id, no folder, a full disk, a link or a short file "
           "in the file's place: nothing is written to the app's pipe and nothing made or changed; a full pipe holds no "
           "other app up. Deleting the app with its data deletes the secret; its folder put back from a snapshot brings "
           "it back. With the person signed out the service does not start and nothing is "
           "written in their folder. The service runs hardened (exposure at most 1.0, no capability, no core file), sees only the apps' folders of the person's, and holds "
           "under 3 MB of private memory",
           all(f23.values()), ", ".join(f"{k} {v}" for k, v in f23.items()) + f"; u1 signed in after the start: {signed_in}\n"
           + json.dumps({"secrets": s, "signed_out": signed_out, "after": after}, indent=1)[:12000])


def judge_message_size(m):
    """F24's verdicts, by name, from what flatpak-guest.py message_size() saw."""
    limit = 16 * 1024 * 1024

    def bus(name, saw, service):
        before, after = saw.get("before") or [], saw.get("after") or []
        both = len(before) == 2 and "0" not in before
        return {
            f"a message just under is answered on the {name} bus": saw.get("under") == [0, f"{limit - 1024} answered"],
            f"a message over is refused on the {name} bus": saw.get("over") == [0, f"{limit + 1024} refused"],
            f"the {name} bus and {service} go on": (both and before == after and saw.get("ping") == 0
                                                   and saw.get("ping_after") == 0),
        }
    return {
        "the session bus runs with our settings": "--config-file=/usr/share/rouge/session-bus.conf" in m.get("bus", ""),
        **bus("session", m, "the front end"),
        **bus("system", m.get("system") or {}, "the name resolver"),
    }


def judge_bus_limits(said, page):
    """F33's verdicts, by name, from what bus-limits-guest.py printed (its status
    and output) and the page os/docs/session-bus.md."""
    try:
        m = json.loads(said[1].strip().splitlines()[-1])
    except (ValueError, IndexError, TypeError):
        m = {}
    written = {k: int(v) for k, v in re.findall(r"^\| `(\w+)` \| (\d+) \|", page, re.M)}
    limits = m.get("limits") or {}
    refused = "org.freedesktop.DBus.Error.LimitsExceeded"

    def stops(what, taken):
        got = m.get(what) or {}
        return got.get("error") == refused and got.get("taken") == taken

    return {
        "the running bus's settings have the page's values": bool(limits) and all(
            written.get(k) == v for k, v in limits.items()),
        "the page names no limit that the settings lack": bool(written) and set(written) - set(limits) == {
            "max_message_unix_fds", "TasksMax"},
        "the unit has the page's task limit and no memory limit": (
            m.get("memory_high") == "infinity" and m.get("tasks_max") == str(written.get("TasksMax"))),
        "one connection gets no more match rules than the page says": stops(
            "match_rules", written.get("max_match_rules_per_connection")),
        # The bus counts a connection's own name among them.
        "one connection gets no more names than the page says": stops(
            "names", written.get("max_names_per_connection", 0) - 1),
        "one connection has no more calls waiting than the page says": stops(
            "replies", written.get("max_replies_per_connection")),
        "the bus goes on for others": (m.get("other_answers") is True and m.get("new_answers") is True
                                       and m.get("pid") not in (None, "0", "") and m.get("pid") == m.get("pid_after")),
    }


def judge_app_limits(r):
    """F34's verdicts, by name, from what flatpak-guest.py app_limits() saw."""
    try:
        # What the proxies say themselves may come before it or after.
        m = json.loads([line for line in r["said"][1].splitlines() if line.startswith("{")][-1])
    except (KeyError, ValueError, IndexError, TypeError):
        m = {}
    refused = "org.freedesktop.DBus.Error.LimitsExceeded"

    def stops(what, taken):
        return m.get(what) == {"taken": taken, "error": refused}

    return {
        "no more than 64 connections": m.get("connections") == 64,
        "no more than 2048 match rules": stops("match_rules", 2048),
        # One name is held already, by the service that never answers.
        "no more than 64 names": stops("names", 63),
        "no more than 1024 calls waiting": (m.get("calls_below") == "" and m.get("calls_at") == refused
                                            and m.get("still_refused") == refused),
        "what is given back can be taken again": m.get("calls_after") == "" and m.get("rules_after") == "",
        "a second app, the desktop and a new connection are answered meanwhile": (
            m.get("second") == ["", "", ""] and m.get("desktop") is True and m.get("new_connection") is True),
        "the bus is the same process": m.get("pid") not in (None, "", "0") and m.get("pid") == m.get("pid_after"),
        "one line in the journal, with the app's name": (
            r.get("journal") == ["xdg-dbus-proxy: org.rouge.Test reached its limit of 64 connections; refused"]),
    }


def f37_media(b):
    """F37 (T2628): the video player's way to the system's decoder, and nobody
    else's (os/tests/media-grant-guest.py)."""
    b.push(MEDIA_GRANT, "/run/ag/media.py")
    b.push(APPS_SOFTWARE, "/run/ag/software.py")
    rc, out = b.run("python3 /run/ag/media.py u1 2>/run/ag/media.err", timeout=1200)
    try:
        rows = last_json(out)["media"]
    except (ValueError, KeyError):
        _, err = b.run("tail -c 3000 /run/ag/media.err", timeout=60)
        rows = {"harness error": [False, out[-2000:] + "\n" + err]}
    record("F37", "The video player reaches the system's decoder, and no other app does",
           "with a stand-in for com.rougeos.Videos among the image's own apps: the image's grant and override give it "
           "the decoder's socket to read; a stream it opens is answered, by a decoder that starts at that connection; "
           "asking for the whole folder too, it cannot write, replace or remove anything there; another app that asks "
           "for the socket in its metadata, by flatpak run or by the person's override gets nothing; a line of the "
           "ceiling with a name that only begins like the listed one is refused",
           len(rows) == 7 and all(ok for ok, _ in rows.values()),
           ", ".join(f"{k}: {ok}" for k, (ok, _) in rows.items()) + "\n" + json.dumps(rows, indent=1)[:9000])


def part_fp():
    """F1 to F3 and F5 to F7 (F4, a real Flathub install, is later): the
    session's variables, an install from a small signed repository made in
    the guest into the user's folder and nothing written outside it, a
    second user who sees none of it, a run with our patched Flatpak (D108)
    under the folder's read-only root, the system's policy against an app
    that asks for everything, the account service's repair of what it
    finds in a folder, and the remotes it adds. The guest has no outside
    network (QEMU's restrict=on): no test downloads anything."""
    b = Box("FP")
    b.netdev = ",restrict=on"
    # Room for F31, which is u2's: Software installs nothing into a folder with
    # less than 2 GiB free beside the download (T516), so u2's holds more than
    # that, and the disk has it to give.
    sh("qemu-img", "resize", "-q", b.disk, "24G")
    b.boot()
    b.push(FG, "/run/ag/fg.py")
    b.push(FG_REPO, "/run/ag/flatpak-repo.sh")
    for name in ("bus-limits-guest.py", "bus-app-limits-guest.py", "mixed-open-guest.py", "now-playing-guest.py",
                 "links-guest.py"):
        b.push(os.path.join(os.path.dirname(FG), name), f"/run/ag/{name}")
    b.ag("grow")
    b.ag("setup", "u1", "u2:8G", "u3")
    for u in ("u1", "u2", "u3"):
        b.ag("prep", u, "in")
    pw = b.state["users"]["u1"]["pw"]
    pw3 = b.state["users"]["u3"]["pw"]
    rc, out = b.run(f"python3 /run/ag/fg.py all u1 '{pw}' u2 u3 '{pw3}' 2>/run/ag/fg.err", timeout=2400)
    try:
        r = last_json(out)
    except ValueError:
        _, err = b.run("tail -c 3000 /run/ag/fg.err", timeout=60)
        record("F1", "Flatpak tests (harness error)", "-", "error", out[-3000:] + "\n" + err)
        b.poweroff()
        return
    h = "/home/u1"
    want = {"XDG_CONFIG_HOME": f"{h}/config/xdg/config", "XDG_DATA_HOME": f"{h}/config/xdg/data",
            "XDG_STATE_HOME": f"{h}/config/xdg/state", "XDG_CACHE_HOME": f"{h}/config/cache",
            "FLATPAK_USER_DIR": f"{h}/config/flatpak", "FLATPAK_APP_DATA_DIR": f"{h}/apps/{{id}}",
            "GNUPGHOME": f"{h}/config/xdg/data/gnupg", "HISTFILE": f"{h}/config/xdg/state/bash/history"}

    # F1: the session.
    m = r.get("manager", {})
    env = m.get("env", {})
    uid = b.state["users"]["u1"]["uid"]
    menv_ok = all(env.get(k) == v for k, v in want.items())
    dirs = env.get("XDG_DATA_DIRS", "").split(":")
    data_dirs_ok = bool(dirs) and dirs[0] == f"{h}/config/flatpak/exports/share"
    run_ok = env.get("XDG_RUNTIME_DIR") == f"/run/user/{uid}" and "bus" in env.get("DBUS_SESSION_BUS_ADDRESS", "")
    pam = r.get("pam", {})
    penv = pam.get("env", {})
    pam_ok = pam.get("open_session") == 0 and all(penv.get(k) == v for k, v in want.items())
    subvol_ok = all(re.match(r"u1 700 256 directory", m.get(f"subvolume_{n}", "")) for n in ("cache", "flatpak"))
    remotes = m.get("remotes", [1, ""])
    remotes_ok = remotes[0] == 0 and re.search(r"^flathub\s+https://dl\.flathub\.org/repo/", remotes[1], re.M) is not None
    key_ok = m.get("flathub") == {"url": "https://dl.flathub.org/repo/", "key": [FLATHUB_KEY], "account_key": [FLATHUB_KEY]}
    # Read, and empty: the image has no source for the whole machine.
    none_ok = m.get("whole_machine_sources") == []
    so = r.get("system_override", {})
    so_ok = (so.get("resolves") == "/usr/share/rouge/flatpak/overrides/global"
             and re.search(r"^filesystems=!host:reset;", so.get("content", ""), re.M) is not None
             and "sysinit.target" in so.get("tmpfiles_before", "").split()
             and sorted(so.get("tmpfiles_result", "").split()) == ["active", "success"])
    record("F1", "A signed-in user's session has the folder's variables, a bus, and Flathub; the policy is in place before it",
           "the user's systemd manager (sign-in through the service) and a PAM session of rouge-signin both have "
           "XDG_CONFIG_HOME, XDG_DATA_HOME, XDG_STATE_HOME under config/xdg, XDG_CACHE_HOME=config/cache, "
           "FLATPAK_USER_DIR=config/flatpak and FLATPAK_APP_DATA_DIR=apps/{id} (spec 04 section 9.3); "
           "the manager also has XDG_RUNTIME_DIR, the session bus, and the installation's exports first on "
           "XDG_DATA_DIRS (Flatpak's generator ran after ours); config/flatpak and config/cache are subvolumes "
           "(inode 256) owned by the user, 0700; the user's installation has the flathub remote with its key, from "
           "the file in /usr, which has Flathub's address and its key by fingerprint, added when the session started "
           "(with no network); no source is there for the whole machine; the system's global override "
           "resolves to the image's file, starts with the reset (!host:reset), and is linked by "
           "systemd-tmpfiles-setup, which ran and is ordered before sysinit.target, so before any service or "
           "session",
           menv_ok and data_dirs_ok and run_ok and pam_ok and subvol_ok and remotes_ok and key_ok and none_ok and so_ok,
           f"manager vars {menv_ok}, data dirs {data_dirs_ok}, runtime/bus {run_ok}, PAM {pam_ok}, "
           f"subvolumes {subvol_ok}, remotes {remotes_ok}, key {key_ok}, no source for the whole machine {none_ok}, system override {so_ok}\n"
           + json.dumps(m, indent=1)[:5000] + "\nPAM: " + json.dumps(pam, indent=1)[:2500]
           + "\nsystem override: " + json.dumps(so, indent=1)[:3000])

    # F2: install; where every byte went; the other user.
    i = r.get("install", {})
    o = r.get("other", {})
    lk = r.get("leaks", {}).get("paths")
    inst_ok = (i.get("install", [1])[0] == 0 and i.get("install_greedy", [1])[0] == 0
               and "org.rouge.Test.Greedy" in i.get("list", [1, ""])[1]
               and "/active/files" in i.get("deploy", "") and "config/flatpak/app/" in i.get("deploy", ""))
    root_ok = i.get("root_before") == ["apps", "config", "files", "trash"] and i.get("root_after") == ["apps", "config", "files", "trash"]
    # The overrides' folder, and in it only links to the image's files of the
    # same name: the one for all apps, and those of our apps that need no
    # folder (os/files/flatpak/no-folders.list, T701).
    sys_have = i.get("system_installation") or []
    sys_ok = ("/var/lib/flatpak/overrides d" in sys_have
              and "/var/lib/flatpak/overrides/global l /usr/share/rouge/flatpak/overrides/global" in sys_have
              and all(l == "/var/lib/flatpak/overrides d"
                      or re.fullmatch(r"/var/lib/flatpak/overrides/([A-Za-z0-9._-]+) l /usr/share/rouge/flatpak/overrides/\1", l)
                      for l in sys_have)
              and i.get("var_tmp_flatpak_cache") == [])
    # Refused each time, and not by the time limit (124).
    whole, calls = i.get("whole_machine") or [], i.get("helper") or {}
    whole_ok = (i.get("bundle") == 0 and len(whole) == 3 and all(rc not in (0, 124) and "rror: " in out for rc, out in whole)
                and len(calls) == 2 and all(rc != 0 and "ServiceUnknown" in out for rc, out in calls.values()))
    one = r.get("one_flathub") or {}
    one_ok = (one.get("root") == [0, ""] and one.get("made") is True
              and [l.split() for l in (one.get("account") or [1, ""])[1].splitlines() if l.startswith("flathub")] == [["flathub", "user"]]
              and (one.get("add") or [1])[0] == 0 and (one.get("install") or [1])[0] == 0
              and "org.rouge.Test\tuser" in (one.get("list") or [1, ""])[1].splitlines())
    lks = r.get("leaks", {})
    leak_ok = lk == [] and lks.get("inside_count", 0) > 0 and lks.get("inside_outside_home") == []
    o_inst = (o.get("installation") or [1, ""])[1]
    other_ok = ("org.rouge.Test" not in o.get("list", [0, "org.rouge.Test"])[1] and o.get("info", [0])[0] != 0
                and o.get("read_folder", [0])[0] != 0 and o.get("read_installation", [0])[0] != 0
                and (o.get("remotes") or [1])[0] == 0 and "rouge-test" not in o["remotes"][1]
                and "org.rouge" not in o_inst and "/config/flatpak" in o_inst and f"{h}/" not in o_inst)
    record("F2", "An app installs into the user's folder, nothing is written outside it, another user sees nothing",
           "from a signed repository made in the machine: the two apps and their runtime install into "
           "config/flatpak (the user installation); the folder's root is still exactly apps, config, files, trash; "
           "outside the folder, nothing new or changed in /etc, /var, /tmp, /run or /home (the user's runtime "
           "directory, which is memory, and the system's own logs and state excepted; a directory in which an entry "
           "was only made and removed is listed, not judged), the system installation "
           "holds only links to the image's overrides and no /var/tmp/flatpak-cache-*; nothing is installed for the "
           "whole machine (nobody answers to the name of Flatpak's system helper, and a source, a bundle and an app "
           "given to it by the user end in an error); after root has run a Flatpak command, which makes the machine's own "
           "list of sources, an account still has one Flathub and an install that names it asks nothing; every path written since "
           "the marker (install, runs, data) is inside the user's folder; the second user's own installation (in "
           "their own folder) holds and lists nothing, their remotes do not include the first user's, and they "
           "cannot read the first user's folder",
           inst_ok and root_ok and sys_ok and whole_ok and one_ok and leak_ok and other_ok,
           f"install {inst_ok}, root {root_ok}, system installation {sys_ok}, not for the whole machine {whole_ok}, one Flathub {one_ok}, "
           f"nothing outside {leak_ok}, other user {other_ok}\nwritten outside the folder: {lk}\n"
           f"written inside the folder since the marker: {lks.get('inside_count')} paths, under {lks.get('inside_tops')}\n"
           f"searched outside: {lks.get('roots')}\n"
           f"directories only touched (an entry made and removed; recorded, not judged): "
           f"{r.get('leaks', {}).get('touched_dirs')}\n" + json.dumps(i, indent=1)[:5000]
           + "\none Flathub: " + json.dumps(one, indent=1)[:2000] + "\nother user: " + json.dumps(o, indent=1)[:2000])

    # F10: the kind of file the installed app declares is found for it
    # (T564): Flatpak's trigger built the cache of the exported entries.
    kd = r.get("kinds", {})
    gio_rc, gio_out = (kd.get("gio") or [1, ""])[:2]
    listed, inside_reg = [], False
    for line in gio_out.splitlines():
        if line.startswith("Registered applications:"):
            inside_reg = True
        elif inside_reg and line.startswith("\t"):
            listed.append(line.strip())
        else:
            inside_reg = False
    cache_ok = "application/x-rouge-test=org.rouge.Test.desktop;" in (kd.get("cache") or "").splitlines()
    # It declares programs too (T576): the image's list keeps them from it.
    prog = (kd.get("gio_program") or [1, ""])[1]
    opened = (kd.get("open_program") or [1, ""])[1]
    kept = (prog.splitlines() or [""])[0].endswith(": rouge-not-opened.desktop") and "org.rouge.Test.desktop" in prog
    refused = ("rc=0" in opened.splitlines() and "a file was not opened: no app opens this kind by a click" in opened
               and "hello from" not in opened)
    kinds_ok = gio_rc == 0 and "org.rouge.Test.desktop" in listed and cache_ok and kept and refused
    record("F10", "After an app is installed for the user, the kind of file it declares is found for it, and a "
           "program is not opened by it",
           "the app's exported desktop entry declares application/x-rouge-test; after the install, the user "
           "installation's exports/share/applications holds a mimeinfo.cache (written by Flatpak's trigger with "
           "the image's update-desktop-database) that names the entry for that kind, and gio mime for that kind, "
           "run in the user's session, lists org.rouge.Test.desktop among the registered applications; the entry also "
           "declares application/x-executable: gio mime registers it for that kind and names rouge-not-opened.desktop "
           "as the default, and gio open of a program runs that entry's program and not the app",
           kinds_ok,
           f"cache names it {cache_ok}; gio rc {gio_rc}, registered {listed}; programs kept from it {kept}, "
           f"gio open refused {refused}\n" + json.dumps(kd, indent=1)[:4000])

    # F3: run with the patch; remove.
    ru = r.get("run", {})
    rm = r.get("remove", {})
    inside = kv_lines(ru.get("run", [1, ""])[1])
    perms = ru.get("permissions", [1, ""])[1]
    run_ok = ru.get("run", [1])[0] == 0 and "hello from org.rouge.Test" in ru.get("hello", [1, ""])[1]
    ap = f"{h}/apps/org.rouge.Test"
    data_ok = (all(inside.get(k) == [f"{ap}/{v}"] for k, v in
                   (("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_CONFIG_HOME", "config"),
                    ("XDG_STATE_HOME", ".local/state"), ("TMPDIR", "tmp")))
               and set(inside.get("app_entry", [])) == {"data", "cache", "tmp", "config", ".local", "sandbox", "reserved"} and inside.get("wrote_data") == ["yes"]
               and "u1 " in ru.get("data_on_host", "") and "from-the-app" in ru.get("data_on_host", ""))
    seen = set(inside.get("visible", []))
    hidden = set(inside.get("hidden", []))
    reach_ok = (inside.get("wrote_user") == ["yes"] and {f"{h}/files", f"{h}/apps/org.rouge.Test/data"} <= seen
                and seen <= {f"{h}/files", f"{h}/apps/org.rouge.Test/data", f"{h}/config"}
                and {f"{h}/config/xdg", f"{ap}/app.toml", f"{ap}/.ld.so", f"{h}/apps/fg-other-app", f"{h}/.var"} <= hidden
                and not inside.get("config_file") and inside.get("apps_entry") == [f"{h}/apps/org.rouge.Test"]
                and granted_filesystems(perms) == STYLE_FILES + ["~/files"])
    root_ok = ru.get("root_after") == ["apps", "config", "files", "trash"]
    # The second patch: the host's GnuPG home and history files are not
    # passed in (the session sets all four), and an app may still set one.
    host_vars = ("GNUPGHOME", "HISTFILE", "PYTHON_HISTORY", "SQLITE_HISTORY")
    vars_ok = (all(inside.get(f"passed_{v}") == ["unset"] for v in host_vars)
               and "GNUPGHOME=/app-set" in ru.get("env_kept", [1, ""])[1].splitlines())
    rm_ok = (rm.get("uninstall", [1])[0] == 0 and not rm.get("left_files") and "org.rouge.Test" not in rm.get("list", [1, "org.rouge.Test"])[1])
    # The parser refuses every bad value, and nothing is made for it.
    g = r.get("greedy", {})
    bad = g.get("bad_templates", {})
    tmpl_ok = (len(bad) >= 11 and all("Ignoring FLATPAK_APP_DATA_DIR" in v[1] and "rc=0" not in v[1] for v in bad.values())
               and g.get("root_after") == ["apps", "config", "files", "trash"])
    # --delete-data with our layout.
    dd = r.get("delete_data", {})
    after = set(dd.get("after", "").splitlines())
    dd_all = (dd.get("all") or [1, ""])[1]
    dd_ok = (dd.get("one", [1])[0] == 0 and dd.get("greedy_folder_left") is False
             and dd.get("all", [1])[0] == 0 and "No app data to delete" in dd.get("again", [1, ""])[1]
             and {"./fg-no-data/keep", "./fg-other-app/secret",
                  "./notes/data/n", "./my notes/data", "./org.rouge.Linked/data"} <= after
             and "notes" not in dd_all and "Linked" not in dd_all and dd.get("linked_target", "").strip() == "l"
             and "./org.rouge.Gone" not in after and not any("Greedy" in a for a in after))
    sp = g.get("space", {})
    app = sp.get("app") or [1, ""]
    record("SPC7", "A Flatpak does not see the files of where the space is", "the app the policy gives most runs and finds "
           "no /run/rouge, while the account's file is there outside (task T803)",
           sp.get("file", "none") in sp.get("host", "").split() and app[0] == 0 and "ran" in app[1] and "SEEN" not in app[1], json.dumps(sp))
    record("F3", "The app runs under the folder's read-only root, keeps its files in apps/<id>, reaches only ~/files and the two style files",
           "with our patched Flatpak (D108): the app runs; its data, cache, config, state and temporary files are in "
           "apps/org.rouge.Test/{data,cache,config,.local/state,tmp}, it sees those, sandbox and reserved there and nothing else, and "
           "what it writes lands in the folder, owned by the user; the system's global override, in the "
           "system installation, applies to the user's installation: the app asked for the whole home folder and "
           "gets only ~/files (writable), the two GTK style files (F19), its own data folder, and none else of config/xdg, its app.toml, another app's "
           "folder or ~/.var (config/ appears only as the empty path to Flatpak's own hidden installation, with no "
           "file in it); the folder's root is still apps, config, files, trash; removing the app (spec 03 section 9) "
           "leaves no file that names it (empty directories of the OSTree repository are listed); every malformed "
           "FLATPAK_APP_DATA_DIR (an empty, . or .. component, a trailing slash, {id} twice, inside a component, "
           "first or missing, a relative path) is refused with a warning and the run fails without making anything; "
           "flatpak uninstall --delete-data removes an app's whole folder, its record included, skips entries of apps/ with no data folder, lists none of a name "
           "that is not an app ID (apps/notes/data a directory, apps/my notes/data a file) or an app ID whose data "
           "path is a link (the link's target untouched), and finds nothing the second time; with the second patch, "
           "GNUPGHOME, HISTFILE, PYTHON_HISTORY and SQLITE_HISTORY, set in the session, are unset inside the "
           "sandbox, and an app that sets GNUPGHOME itself (--env) still gets its own value",
           run_ok and data_ok and reach_ok and root_ok and rm_ok and tmpl_ok and dd_ok and vars_ok,
           f"run {run_ok}, data {data_ok}, reach {reach_ok}, root {root_ok}, removal {rm_ok}, templates {tmpl_ok}, "
           f"delete-data {dd_ok}, host variables {vars_ok}\n"
           f"host variables inside the sandbox: "
           f"{ {k: v for k, v in inside.items() if k.startswith('passed_')} }\n"
           + json.dumps(ru, indent=1)[:5000] + "\nremoval: " + json.dumps(rm, indent=1)[:2500]
           + "\ntemplates: " + json.dumps(bad, indent=1)[:4000] + "\ndelete-data: " + json.dumps(dd, indent=1)[:2500])

    # F5: the policy against an app that asks for everything; sub-sandboxes.
    gin = kv_lines(g.get("run", [1, ""])[1])
    gperms = g.get("permissions", [1, ""])[1]
    reached = gin.get("reached", [])
    gd = f"{h}/apps/org.rouge.Test.Greedy"
    policy_ok = (g.get("run", [1])[0] == 0 and not reached and len(gin.get("hidden", [])) == 10
                 and set(gin.get("visible", [])) == {f"{h}/files", f"{gd}/data"} and gin.get("wrote_user") == ["yes"]
                 and granted_filesystems(gperms) == STYLE_FILES + ["~/files"])
    spawned = g.get("spawned", "")
    spawn_ok = (gin.get("gdbus") != ["absent"]
                and re.search(rf"fg-spawn-plain: XDG_DATA_HOME={re.escape(gd)}/data TMPDIR=\S+ ROUGE_RESERVED_DIR={re.escape(gd)}/reserved sandbox=no$", spawned, re.M) is not None
                and re.search(rf"fg-spawn-clear: XDG_DATA_HOME=\S+ TMPDIR=\S+ ROUGE_RESERVED_DIR={re.escape(gd)}/reserved sandbox=no$", spawned, re.M) is not None
                and re.search(rf"fg-spawn-sandbox: XDG_DATA_HOME=(?!{re.escape(h)}/apps/)\S+ TMPDIR=unset ROUGE_RESERVED_DIR=unset sandbox=yes$", spawned, re.M) is not None)
    gap = {k: gin.get(k) for k in ("bus_address", "flatpak_session_helper", "dev_entries", "dev", "slash_home_entry")}
    record("F5", "An app that asks for every kind of file access gets only ~/files, the two style files and its own data; sub-sandboxes keep the layout",
           "an app whose manifest asks for home, host, xdg-cache, xdg-config, xdg-data, xdg-documents, ~/config, "
           "~/apps, /home, /var and xdg-run/systemd reaches none of ten marker files (config, config/cache, config/flatpak, "
           "config/xdg/config, data and state, another app's data folder, this folder's other app's data folder, "
           "/var/lib, /etc), sees ~/files (and writes there) and its own data folder, and flatpak info shows ~/files "
           "and the two GTK style files as its only granted filesystems; three sub-sandboxes started through the Flatpak portal (plain, "
           "clear-env, and --sandbox with a folder exposed, which is given neither the app's data folder nor a TMPDIR) "
           "start and write where the layout says, and the third alone is a --sandbox one by Flatpak's own record in "
           "it (/.flatpak-info) (each start "
           "fails if the layout is lost: the default ~/.var/app cannot be made); what the app gets of the session "
           "bus, Flatpak's bus name and devices, which the policy does not cover yet, is recorded, not judged",
           policy_ok and spawn_ok,
           f"policy {policy_ok}, sub-sandboxes {spawn_ok}\nnot covered by the policy (recorded): {json.dumps(gap)}\n"
           f"spawned: {spawned}\nspawn calls: {json.dumps(g.get('spawn_calls'))[:3000]}\n"
           + (f"portal log: {g.get('spawn_log')}\n" if g.get("spawn_log") else "")
           + f"journal where a spawn left no file: {json.dumps(g.get('spawn_missing'), indent=1)}\n"
           + json.dumps(g.get("run"), indent=1)[:4000] + "\npermissions: " + gperms[:1500])

    # F8: what an app gets of each kind of access the file policy does not
    # govern (recorded, the table of spec 03 section 5).
    ak = r.get("ask", {})
    rows, ask_ok = ask_table(ak)
    record("F8", "What an app gets per kind of access the file policy does not govern (recorded)",
           "one app per kind (nothing, the session bus, org.freedesktop.Flatpak, the system bus, all devices, X11, "
           "the ssh and GnuPG agents, PipeWire's socket under xdg-run), each probing from inside what it got and "
           "whether it reaches the user's ~/config marker and another app's data marker, directly or through a "
           "process started on the host; recorded, not judged (the probe itself must have run for every kind)",
           "recorded" if ask_ok else "error",
           "\n".join(rows) + "\n\n" + json.dumps(ak, indent=1)[:9000])

    # F9: the permission ceiling (our Flatpak's patch 0003).
    ce = r.get("ceiling", {})
    checks = ce.get("checks") or {}
    want_checks = ["manifest_wildcard", "manifest_session_bus", "user_override", "run_flags", "system_dir_env",
                   "update_adds_name", "spawn_from_sandbox", "devel", "other_runtime"]
    escaped = [k for k in want_checks if (checks.get(k) or {}).get("escaped") is not False]
    reader_ok = all((ce.get(k) or {}).get("ok") is True for k in ("bad_ceiling", "grant", "bad_grant"))
    wild = kv_lines((checks.get("manifest_wildcard") or {}).get("out", ""))
    nets = wild.get("net", [""])[0].split()
    net_ok = "lo" in nets and len(nets) > 1
    # What the ceiling still gives, in its finer forms: a name under one of
    # its wildcards (org.mpris.MediaPlayer2.*), a listed interface of the
    # desktop portal and not an unlisted one, and "all devices" as dri.
    refused = ("AccessDenied", "ServiceUnknown", "not allowed")
    given_ok = (wild.get("own_wild", [""])[0].startswith("(uint32 1,)")
                and wild.get("own_app_id", [""])[0].startswith("(uint32 1,)")
                and wild.get("own_own_mpris", [""])[0].startswith("(uint32 1,)")
                and not any(x in wild.get("portal_listed", [""])[0] for x in refused)
                and any(x in wild.get("portal_unlisted", [""])[0] for x in refused))
    image = kv_lines((ce.get("image_list") or {}).get("out", ""))
    every = kv_lines((ce.get("image_every_player") or {}).get("out", ""))
    owned = lambda said, key: said.get(key, [""])[0].startswith("(uint32 1,)")
    denied = lambda said, key: any(x in said.get(key, [""])[0] for x in refused)
    image_ok = (all(owned(image, k) for k in ("own_own_mpris", "own_declared_mpris", "own_declared_many_mpris"))
                and denied(image, "own_undeclared_mpris")
                and owned(every, "own_own_mpris")
                and all(denied(every, k) for k in ("own_declared_mpris", "own_declared_many_mpris", "own_undeclared_mpris")))
    r1 = ce.get("review1") or {}
    want_r1 = ["own_portal_id", "portal_any_documents", "portal_service_any", "no_dri_kept", "dri_conditions", "user_dirs",
               "fifo", "portal_interface_name", "metadata_name", "portal_other_path",
               "request_close_session_path", "never_dirs", "never_open_any"]
    review_before = [k for k in want_r1 if (r1.get(k) or {}).get("before") is not False]
    review_ok = not review_before and (r1.get("metadata_name") or {}).get("edited") is True
    # A second name (D414). Given is the bus's answer 1 and nothing else;
    # refused is a refusal we know, not a line that is missing.
    office, bleach = "org.rouge.Names.Office", "org.bleachbit.BleachBit"
    said, lines, by_id = ce.get("names") or {}, ce.get("names_lines") or {}, ce.get("names_id") or {}
    yes = lambda reply: (reply or "").startswith("(uint32 1,)")
    no = lambda reply: any(x in (reply or "") for x in refused)
    names_given = {office: ["org.rouge.Names.OfficeIpc0", "org.rouge.Names.OfficeFam.one",
                            "org.rouge.names.officeCaps", "org.rouge.Names.Fam.one"],
                   bleach: ["org.gnome.Bleachbit"]}
    never = ["org.freedesktop.secrets", "org.freedesktop.ReserveDevice1.Audio0", "org.kde.fgOther"]
    names_refused = never + ["org.rouge.Names.Officepart", "org.rouge.Names.OfficeOther",
                             "org.rouge.Names.OfficeOther.Sub", "org.rouge.Names.OfficeOTHER",
                             "org.rouge.Names.OfficeOtherIpc", "org.rouge.Names.OfficeZ.one",
                             "org.gnome.Bleachbit"]
    names_wrong = ([f"{n} not given to {app}" for app, ns in names_given.items() for n in ns
                    if not yes((said.get(app) or {}).get(n))]
                   + [f"{n} not refused to {office}" for n in names_refused if not no((said.get(office) or {}).get(n))]
                   + [f"{n} not refused despite a line" for n in never if not no(lines.get(n))]
                   + [f"{n} not refused to the app of that id" for n in ("org.freedesktop.secrets", "org.freedesktop.secrets.x")
                      if not no(by_id.get(n))])
    if not yes(lines.get("org.rouge.Names.OfficeIpc0")):
        names_wrong.append("nothing given beside the lines for the three")
    bad_line = ce.get("names_bad_line") or ""
    names_ok = (not names_wrong and "Nothing is granted to" in bad_line
                and '"org.freedesktop.secrets" is given to no app' in bad_line)
    gperm = (ce.get("greedy_permissions") or [1, ""])[1]
    dri_ok = re.search(r"^devices=dri;$", gperm, re.M) is not None
    ceil_ok = (not escaped and reader_ok and net_ok and given_ok and dri_ok and image_ok and review_ok and names_ok and (ce.get("mount") or [1])[0] == 0
               and (ce.get("umount") or [1])[0] == 0 and (ce.get("upd_update") or [1])[0] == 0
               and (ce.get("image_ceiling") or "").startswith("root 644"))
    record("F9", "The permission ceiling caps every way an app was seen to widen its sandbox",
           "with a strict ceiling in place of the TEST image's (network, Wayland, sound, the GPU, ~/files, three "
           "portals), none of these reaches a host process, more than 20 device nodes, or a portal's name: an app's "
           "own manifest asking for every org.freedesktop name and to own a portal's name; one asking for the session "
           "bus, Flatpak's name and every device; a per-user override; flags on flatpak run; FLATPAK_SYSTEM_DIR "
           "moved; an update that adds org.freedesktop.systemd1; a sub-sandbox asked of the Flatpak portal from a "
           "--sandbox start; --devel and --runtime= are refused. What the ceiling allows is still given: the network, "
           "a name under one of its wildcards, the app's own id and its own MPRIS name, the one desktop-portal interface it "
           "lists (and not another, nor the same on another object), and the graphics card to an app that asks for "
           "every device. The first review's findings, each seen to fail before: an app whose id is under the portals' "
           "names does not own it; portal OPEN-ANY does not open other portal services and portal-service OPEN-ANY is "
           "refused; an explicit no to dri and dri's own conditions are kept; user-dirs names, a FIFO and a portal line "
           "that is no interface name are refused (the FIFO at once); flatpak info "
           "takes the id from the ref; Request.Close only on request objects. Of xdg-run an app is given what is under "
           "rouge-apps and nothing else: every other part of it, and the paths that lead there, are refused in the ceiling and "
           "in a grant file, and a ceiling open for every folder does not give them. Under the TEST list itself an app keeps "
           "its own MPRIS name and owns the player names its package declares, one by one or a family of them (name.*), "
           "and no other; an app that asks for every player's name gets none by it (D408). "
           "A ceiling writable by its group grants nothing and says so; a grant file adds to the ceiling, and one "
           "not owned by root grants nothing and says so. A second name (D414), asked of the bus under the strict ceiling "
           "with the image's own own-for lines: an app owns one that begins with its id, capitals aside, a family of them, "
           "and one a line ties to it; not one where a lowercase letter continues the id's last word, not another "
           "installed app's id, a name under it, the id in other capitals, a name that begins with a longer id of it or "
           "a family over it, not one a line ties to another app; and nobody owns the keyring's name, a sound card's "
           "or all of KDE's, by any line or by the app's own id, and an own-for line that names one makes the ceiling "
           "grant nothing. Each of the nine was an escape on Flatpak without the patch",
           ceil_ok,
           f"escaped: {escaped}; reader {reader_ok}; network allowed {net_ok}; finer grants {given_ok}; "
           f"all devices as dri {dri_ok}; the TEST list's MPRIS names {image_ok}; review 1 as before: {review_before}; "
           f"second names wrong: {names_wrong}, a line naming the keyring: {bad_line[-120:]!r}\n"
           + json.dumps(ce, indent=1)[:9000])

    # F25: a build set aside twice (patch 0011, T1916).
    rounds = r.get("aside", {}).get("rounds") or []
    kept = rounds[-1].get("aside", []) if rounds else []
    commits = {o.get("commit") for o in rounds}
    aside_ok = (len(rounds) == 2 and all(o.get("running", 0) >= i and o.get("still_running", 0) >= i
                                         and (o.get("remove") or [1])[0] == 0 for i, o in enumerate(rounds, 1))
                and len(commits) == 1 and all(commits)
                and len([n for n in kept if n.startswith(f"org.rouge.Test.Ceil.None-{max(commits)}")]) == 2)
    record("F25", "A running app's build is set aside a second time without an error",
           "an app is installed, opened and removed while it runs, then installed, opened and removed again while both "
           "copies run: both removals end well, both copies run on, and two set-aside folders of the same commit are kept under .removed (our Flatpak's "
           "patch 0011; without it the second ends with \"Directory not empty\")",
           aside_ok, json.dumps(rounds, indent=1)[:4000])

    # F26: the standard folders told to an app (patch 0012, T1958).
    di = r.get("dirs", {})
    given, not_given = kv_lines(di.get("given", "")), kv_lines(di.get("not_given", ""))
    said = lambda d, k: d.get(k, [""])[0]
    single = di.get("single", {})
    folders = kv_lines(single.get("told", ""))
    single_ok = (said(folders, "videos").endswith("/files/Videos") and said(folders, "save_videos") == "yes"
                 and said(folders, "music").endswith("/files/Music") and said(folders, "save_music") == "no"
                 and [l.split("/files/")[-1] for l in single.get("files", "").splitlines()] == ["Videos/fg-video"])
    dirs_ok = (single_ok and said(given, "told") == "yes" and said(given, "download").endswith("/files/Downloads")
               and said(given, "save") == "yes" and said(given, "wrote") == "no"
               and "saved" in di.get("file", "").splitlines()
               and di.get("before") and di.get("before") == di.get("after")
               and said(not_given, "told") == "no")
    record("F26", "An app that is given the person's folder is told where Downloads is, and what it saves there is kept",
           "a test app reads user-dirs.dirs at its own XDG_CONFIG_HOME, takes XDG_DOWNLOAD_DIR from it, saves a file "
           "there and ends: the file is in the person's Downloads; the app cannot write what it was told, and the "
           "person's own user-dirs.dirs is unchanged; an app started without ~/files is told nothing (our Flatpak's "
           "patch 0012; without it the app is told nothing and Downloads is a folder of its Home, lost when it ends). "
           "An app that is given Videos and not Music is told both at their own places, saves into Videos and cannot "
           "save into Music (patch 0026; without it both are the empty ~/files and nothing is saved)",
           bool(dirs_ok), json.dumps(di, indent=1)[:4000])

    # F29: an app's own Home (patch 0016, D448).
    oh = r.get("own_home", {})
    f29 = judge_own_home(oh)
    record("F29", "What an app saves in its Home is kept, and it sees no more of the person's Home",
           "an app from before the change, with data and a declared folder: what it saves in its Home is there at the next "
           "start, in home/ of its own folder (the person's, 0700, an ordinary folder, so in a snapshot), where of the "
           "folders mounted in its Home only the names are left; the declared folder is found again, in data/. It finds in its Home "
           "what it was always shown (apps with its own folder, config, and user, which is empty where it is not given that) and no marker laid in the person's; "
           "given ~/files, it writes the person's and is told where the standard folders are, else it is told nothing. At a start without "
           "~/files after one with it, a write to ~/files fails and does not land in home/, also while a copy that has the folder runs, "
           "and that copy still writes the person's; files of the app's own in home/files are set aside, not hidden, when the person's "
           "folder comes there, but not while another copy runs. A copy that the "
           "portal starts has the same Home, one shut off with --sandbox does not; two running at once share it. A link "
           "or a file that the app left where a folder it declares has to be is set aside, and not followed; with a link "
           "in the place of home/ or config/ it does not start, and the link's target is untouched. With --persist=. its Home is data/, as "
           "before. --delete-data deletes it (our Flatpak's patch 0016; without it the Home is in memory and lost when the app ends)",
           bool(oh) and all(f29.values()), ", ".join(f"{k} {v}" for k, v in f29.items()) + "\n" + json.dumps(oh, indent=1)[:14000])

    # F27: the video decoder's files (patch 0013, D442).
    vd = r.get("video_decoder", {})
    seen = lambda key: vd.get(key, "").split()
    both, none = ["video200", "media200", "done"], ["done"]
    f27 = {"with": seen("with") == both, "no_folder": seen("no_folder") == none, "taken": seen("taken") == none,
           "without": seen("without") == none, "sub_plain": seen("sub_plain")[-3:] == both,
           "sub_sandbox": seen("sub_sandbox")[-1:] == none and not set(both[:2]) & set(seen("sub_sandbox")),
           "sub_gpu": seen("sub_gpu")[-3:] == both}
    record("F27", "An app that may use the graphics card is given the video decoder's files and no other",
           "with files made by hand, two of them linked in /dev/rouge/video-decoder: an app with the graphics card sees "
           "those two, not the one without a link (the camera's stand-in), nor what a link gives under another name, "
           "that leads nowhere or that is no device; an app without the card, the app with --nodevice=dri and a "
           "--sandbox sub-sandbox see none; a sub-sandbox that keeps the card sees the two; without the folder "
           "nothing changes (our Flatpak's patch 0013; without it no app sees them)",
           all(f27.values()), ", ".join(f"{k} {v}" for k, v in f27.items()) + "\n" + json.dumps(vd, indent=1)[:4000])

    # F38: a linked app (T2356, D457).
    ln = r.get("links", {})
    f33 = judge_links(ln)
    record("F38", "An app that the person linked to a dev environment has its folders and runs its host commands there",
           "with dev mode on for an administrator: an app whose package asks for host commands is refused while not linked, "
           "has none of the folder, and one request for it is told to the desktop; an app has a shell of the image's as SHELL only while linked, which at a terminal is the "
           "environment's, in the folder it was in, also where it has no bash, and without one the app's own; "
           "linked, its command runs in the "
           "environment's container, in the folder it was in, with its variable and exit code, a signal of the app's "
           "reaches it, and the app has the folder; it can neither see nor write its own link; a folder swapped "
           "for a link between Flatpak's look and its mount is still the folder that was looked at; another app that asks is refused and has no folder; after a rename "
           "and after a restart of the service and the engine it still runs there; a command started in a folder of the environment that is not its "
           "first runs there; 200 commands that end at once are each told as ended; a call longer than a command may be, "
           "from an app with no link, is refused and the service goes on; with two environments linked and one taken "
           "away, the command in the other goes on; unlinked while its environment starts, a command does not run; "
           "unlinked while a command runs, the "
           "command ends, nothing of it runs on, and the next is refused; with dev mode off, refused and no folder "
           "(T2356; our Flatpak's patch 0021)",
           bool(ln) and all(f33.values()), ", ".join(f"{k} {v}" for k, v in f33.items()) + "\n" + json.dumps(ln, indent=1)[:8000])

    # F32: who answers org.freedesktop.Flatpak (T2355, D457).
    en = r.get("environments", {})
    f32 = judge_environments(en)
    record("F32", "Starting an app is answered by a service of ours, which runs nothing on the computer",
           "org.freedesktop.Flatpak is rouge-environments.service's and Flatpak's own helper is not in the image; a "
           "running app is told of a new time zone and resolver; an authority added to the computer is in the app's "
           "trust store; killed or stopped, the running app keeps its files and that authority; HostCommand and "
           "flatpak-spawn --host are refused, from the person's session and from an app with a grant for the name, and "
           "nothing runs; with no server for the certificates the app has its runtime's own and not none, and with no "
           "service at all it still starts; after a new sign-in the name is ours and no other helper runs",
           all(f32.values()), ", ".join(f"{k} {v}" for k, v in f32.items()) + "\n" + json.dumps(en, indent=1)[:9000])

    # F19: the two GTK style files (patch 0008, T1188).
    st = r.get("styles", {})
    f19 = judge_styles(st)
    record("F19", "A sandboxed app reads the account's two GTK style files, and cannot change them",
           "with gtk-4.0/gtk.css and gtk-3.0/gtk.css in the person's config, an app started for the first time reads both "
           "at its own XDG_CONFIG_HOME and at the person's path, started as a unit of the user's manager, by the bus and "
           "as a copy asked of the Flatpak portal; it can neither write nor remove them, and sees nothing else of gtk-3.0, "
           "bookmarks included; with no file there is no error and nothing is made. A link or a file that the app puts "
           "in the place of its gtk-4.0 folder, or a link in the place of gtk.css there, is not followed: that entry is "
           "left out with a line that says so, and nothing is made where the link leads. The person's own gtk.css as a "
           "link, or its folder as a link, is given at neither path, said once, and the other file is read",
           all(f19.values()), ", ".join(f"{k} {v}" for k, v in f19.items()) + "\n" + json.dumps(st, indent=1)[:9000])

    # F20: an app makes its own list of the person's fonts (patch 0009, T1176).
    fl = r.get("font_list", {})
    f20 = judge_font_list(fl)
    record("F20", "A sandboxed app is shown the person's fonts and not the person's cache of them",
           "with a font and a font cache in the person's folders, /run/host/user-fonts holds the font and "
           "/run/host/user-fonts-cache is an empty folder that cannot be written: a cache written by a newer "
           "fontconfig is not read by an older one in an app's runtime",
           all(f20.values()), ", ".join(f"{k} {v}" for k, v in f20.items()) + "\n" + json.dumps(fl, indent=1)[:3000])

    # F22: what opening a socket loads, from inside an app (task T513).
    kr = r.get("kernel_reach", {})
    got = kv_lines(kr.get("inside", [None, ""])[1])
    f22 = {"the module was not loaded before": kr.get("before") is False,
           "the kernel has the module": kr.get("module") is True,
           "the kernel says there is no nbd family": got.get("nbd") == ["255"] and "No such file or directory" in kr.get("inside", [None, ""])[1],
           "asking for nbd loads nothing": kr.get("after") is False}
    record("F22", "A sandboxed app loads no unused module by opening a socket",
           "an app with no permission asks netlink for the nbd family, which the kernel has as a module: nothing is "
           "loaded, and the kernel answers that there is no such family (task T513)",
           all(f22.values()), ", ".join(f"{k} {v}" for k, v in f22.items()) + "\n" + json.dumps(kr, indent=1)[:3000])

    # F24: the size of one message on a bus (T1538, T1698).
    ms_ = r.get("message_size", {})
    f24 = judge_message_size(ms_)
    record("F24", "A message far larger than any program needs is refused by the session bus and the system bus",
           "the person's bus runs with our settings; on it a call of the portal's front end, and on the system bus "
           "one of the name resolver, of just under 16 MiB is answered, one just over is refused with its sender's "
           "connection, and each bus and the service called are the same processes and answer on",
           all(f24.values()), ", ".join(f"{k} {v}" for k, v in f24.items()) + "\n" + json.dumps(ms_, indent=1)[:3000])

    # F33: the session bus's limits (T2443).
    said = r.get("bus_limits") or [1, ""]
    with open(os.path.join(os.path.dirname(FG), "..", "docs", "session-bus.md")) as f:
        f33 = judge_bus_limits(said, f.read())
    record("F33", "The session bus has the limits of its page, and one greedy connection is refused while others go on",
           "the running bus is started with our settings, whose values and the unit's task limit are "
           "those of os/docs/session-bus.md, and the unit has no memory limit; one connection of the person's is refused a match rule, a name and a call "
           "waiting for its reply at those values with LimitsExceeded; another connection and a new one are "
           "answered, by the same bus process",
           all(f33.values()), ", ".join(f"{k} {v}" for k, v in f33.items()) + f"\n{said[1][-3000:]}")

    # F34: the limits for each app (T2619).
    al = r.get("app_limits", {})
    f34 = judge_app_limits(al)
    record("F34", "An app has a limit of its own on the session bus, and others go on when it reaches it",
           "through the proxy Flatpak started for an app, connections, match rules, names and calls waiting for a "
           "reply stop at 64, 2048, 64 and 1024, with one line in the journal that names the app; a second app, "
           "a call of the person's and a new connection are answered meanwhile by the same bus process, and what "
           "is given back can be taken again",
           all(f34.values()), ", ".join(f"{k} {v}" for k, v in f34.items()) + "\n" + json.dumps(al, indent=1)[:3000])

    # F17: the ids kept for the image's own apps (patch 0007).
    ke = r.get("kept", {})
    f17 = judge_kept(ke)
    record("F17", "An id kept for the image's own apps is started and installed from the image's own installation only",
           "an app (from its source, a bundle, an image, a folder, or a file that names its source), a platform and an extension "
           "under com.rougeos cannot be installed "
           "in an account, and leave nothing there. Three that came in under another list do not start: by the command, by Flatpak's library, by the "
           "Flatpak portal (asked by a copy that was running), or with a grant file; none is updated; and an app of "
           "another name starts as before. An app that a source names as the new name of one of them is not installed "
           "in its place nor downloaded, and one that was gets none of its data; a former name that is no name is refused. With a stand-in for the image's installation at its path, the image's app "
           "starts while an account's copy beside it is refused as another copy of it, and one of a branch that the image "
           "does not have is named with its branch; it takes its platform and the "
           "extensions of both from there and none of the account's, by markers in the files of each; another folder "
           "for /app or /usr, or an empty /app, is refused, and no variable makes the account's folder the image's; its sub-sandbox "
           "starts. With a list that is missing, empty, a link, its group's to write, or wrong in one of three ways, "
           "the image's app starts and no other starts or is installed",
           all(v is True for v in f17.values()), ", ".join(f"{k}: {v}" for k, v in f17.items()) + "\n" + json.dumps(ke, indent=1)[:9000])

    # F18: which of an app's D-Bus service files are exported (patch 0007).
    sf = r.get("service_files", {})
    f18 = judge_service_files(sf)
    record("F18", "Which of an app's D-Bus service files are exported follows the names it may own here",
           "of an app's five service files, the three for its id, a name under it and a player's name that the ceiling lets "
           "it own are exported, and a call to the first two starts the app; the image's own service answers its name as "
           "before, and no app is started for it, whether an app declares that name, has it for its id, or has an id that "
           "it begins with (D414): that app gets its other second name and not this one, and an app whose id is one of the "
           "image's but for the capitals does not get the image's. A name that a grant file gives is exported when the app "
           "is installed again",
           all(v is True for v in f18.values()), ", ".join(f"{k}: {v}" for k, v in f18.items()) + "\n" + json.dumps(sf, indent=1)[:9000])

    # F12: each app's folders (patch 0005).
    fo = r.get("folders", {})
    f12 = judge_folders(fo, h)
    record("F12", "Each app has its data, cache, temporary and reserved folders; a snapshot leaves out the last three",
           "two apps, each in apps/<id>: data, cache, tmp, config, .local/state, sandbox and reserved are each a mount of their own "
           "inside, the person's, 0700; cache, tmp and reserved are subvolumes (inode 256), reserved with the no-copy-on-write mark and named in ROUGE_RESERVED_DIR; a sub-sandbox of --sandbox has no such variable (F5); /var/tmp and /tmp are tmp; a second start finds "
           "what the first left, cache and /tmp included, and neither app sees the other's folder. A snapshot of apps holds the "
           "record, the data, the configuration and the state, and none of the files in cache, tmp and reserved; a start with the "
           "snapshot in place of apps repairs its placeholders. Plain folders become subvolumes at the next start, and a plain reserved is said to be made anew. "
           "--persist keeps its folders in data, --persist=. does not show the record, and --persist=.ld.so does not reach "
           "Flatpak's cache of the app's libraries. An app its maker renamed "
           "finds its data and cache under the new name, and the old path leads there. A killed app finds its /tmp; "
           "a copy started with --sandbox does not see it; a link left at tmp/.X11-unix is cleared and not followed. "
           "tmp keeps young files at the daily cleaning (whose timer is active), and old ones while the app runs, "
           "when the app beside it loses its own; closed, it loses them once past the age (a second for 10 days) "
           "but not the folder Flatpak mounts over; keeps them through a sign-out and sign-in; and is empty, hidden files included, at the first sign-in after a restart (the "
           "mark of another boot), while cache and data are kept. An app of one copy that was killed with its lock in /tmp starts again (T2802): "
           "at a first start the lock and process number files and sockets at the top of tmp go, files for later stay, no link is followed, "
           "and a second copy still finds the first one's lock; a start waits for another's clearing a few seconds at most, "
           "and the clearing ends when a copy begins to run",
           all(f12.values()), ", ".join(f"{k} {v}" for k, v in f12.items()) + "\n" + json.dumps(fo, indent=1)[:9000])

    # F39: several files opened at once, with different rights (T2782).
    mo = r.get("mixed_open", {})
    checks = mo.get("checks") or {}
    record("F39", "Of several files opened at once, the app is given every one and may save those the person can",
           "a sandboxed app with no files of its own asks the image's portal front end to open; a stand-in in the "
           "desktop's place answers with several files and writable yes: two the person can save, one without a write "
           "bit, one of root's and one on a file system mounted read-only. The app is given every one through the "
           "document portal, saves the first two, and is refused the save of the others, which are unchanged. The same "
           "for several folders, where no file can be made in the two that cannot be written. With writable no, "
           "every file is refused the save",
           len(checks) == 14 and all(checks.values()),
           ", ".join(f"{k}: {v}" for k, v in checks.items()) + "\n" + json.dumps(mo.get("seen"), indent=1)[:9000])

    # F15: the desktop's portal service (T341).
    po = r.get("portal", {})
    f15 = judge_portal(po, r.get("portal_folder", {}).get("after"))
    def ms(run):
        return ((po.get(run) or {}).get("settings") or {}).get("ms")
    record("F15", "A sandboxed app reads the desktop's appearance through the portal, and waits for nothing",
           "the service starts and stops with graphical-session.target. Asked before that target is up and before the manager "
           "knows the desktop's name, and again while the compositor is down, the front end answers, and the same process "
           "then serves the session with every portal, by name and version, that one started in it offers. Under the TEST image's ceiling, an app reads light or dark, the accent and the fonts' names through the "
           "settings portal, and has the font files; the name it is told for the interface font and the one for code each lead to our own "
           "file inside the sandbox; with the person's file replaced, it is told within a second. "
           "A file that is broken, of 1 MB, a link or a pipe leaves what was understood while the service runs and gives "
           "the defaults at its start, a missing one the defaults, each answered within a second by the same process. "
           "The front end runs under a memory limit of 512 MB with no swap; with it ended, the next question starts another "
           "and is answered. With the service stopped, killed, or killed six times within ten seconds, the next question starts it again; with it masked an app gets an answer "
           "without its values or an error, also when the front end itself has to start, within 5 s. The file dialog "
           "is offered, and the call answers within a second; after a start with the service masked it is refused within one. The app cannot reach the service's own name, also "
           "when it asks for it, while the person's program can. ~/config/desktop is there at sign-in, the person's, "
           "0700, and is made again at the next sign-in. Recorded: the front end's start with the service and with it "
           "masked, and a question while the service is frozen",
           all(f15.values()), ", ".join(f"{k} {v}" for k, v in f15.items())
           + f"\nms, first question of an app: front end to start, service there {ms('front_start')}; service masked "
           f"{ms('masked_front_start')}; front end running, service masked {ms('masked')}; service frozen {ms('frozen')}; "
           f"a change told after {[s[0] for s in (po.get('change') or {}).get('signals') or []]} s; "
           f"the told fonts' names lead to {font_names(po)}\n"
           + json.dumps(po, indent=1)[:14000])

    # F13: what an app would get, before it is installed (patch 0006).
    lo = r.get("would_get", {})
    f13 = judge_would_get(lo)
    record("F13", "What an app would get here is known before it is installed, with what is refused",
           "for eleven apps that are not installed, flatpak remote-info --show-permissions and --show-refused print, byte "
           "for byte, what flatpak info prints once they are: under the TEST image's ceiling, a strict one, the strict one "
           "with a grant, and with the person's override. What is refused is what the metadata asks for less what is given, "
           "and less the app's own names, but for an app whose id is a portal's name, which does not own it. "
           "An unknown app, an unknown source, a source that is down and a source not read yet (--cached) are each an "
           "error that names it, with nothing on standard output; an app that is installed is answered. Nothing in the "
           "account is written but the cache. The examples in os/tests/flatpak-would-get are what is printed",
           all(v is True for v in f13.values()), ", ".join(f"{k}: {v}" for k, v in f13.items())
           + f"; {lo.get('before_ms_each')} ms a question before, {lo.get('after_ms_each')} ms after\n" + json.dumps(lo, indent=1)[:9000])

    # F16: what the next session runs (T255).
    se = r.get("session_places", {})
    f16 = judge_session_places(se)
    record("F16", "A sandboxed app that asks for every file cannot change what the next session runs",
           "one script writes a file in each place that a person's session is built from: a unit and a drop-in of "
           "pipewire.service in the runtime folder, an autostart entry, a D-Bus service file in the person's data "
           "folder and in Flatpak's exports, a PipeWire configuration, and a unit, a drop-in and an environment.d file "
           "in config/xdg/config; a desktop entry in the person's own applications folder and their list of default "
           "apps; and one in ~/files. Run by the person, every write succeeds, and the service manager "
           "and the bus know the unit, the drop-in, the autostart entry and the export's service file once they have "
           "looked again, GIO takes the entry that the list names, and the bus does not know the data folder's (which of the others they know is recorded). "
           "~/.config, the one folder of the person's where environment.d files are read, cannot be made. Run by an app "
           "that asks for home, host, xdg-config, xdg-data, xdg-cache, ~/config, ~/apps and xdg-run/systemd, in its "
           "manifest, by the person's override or on the command line, every write but the one in ~/files fails and "
           "leaves no file (a write of the list of default apps may succeed in a folder that only the sandbox sees: "
           "there, too, no file is left)",
           all(f16.values()), ", ".join(f"{k}: {v}" for k, v in f16.items()) + f"; read by the session: {se.get('read')}\n"
           + json.dumps(se, indent=1)[:9000])

    # F11: an app without a scope of its own does not start (patch 0004).
    sc = r.get("scope", {})

    def in_scope(key, app, extra=""):
        s = sc.get(key) or {}
        return (s.get("rc") == 0 and "started" in s.get("out", "") and extra in s["out"]
                and re.search(rf"^cgroup=0::\S*/app-flatpak-{re.escape(app)}-\d+\.scope$", s["out"], re.M) is not None)

    def no_start(key, app, why):
        s = sc.get(key) or {}
        out = s.get("out", "")
        return (s.get("rc") not in (0, None) and "started\n" not in out + "\n" and why in out
                and f"{app} is not started, because it got no scope of its own" in out)
    app, runtime = "org.rouge.Test", "org.rouge.Test.Platform"
    starts = {"normal": in_scope("normal", app), "runtime": in_scope("runtime", runtime),
              "granted": in_scope("granted", app, "granted=yes")}
    stops = {"hidden": no_start("hidden", app, "No systemd user session available"),
             "hidden_runtime": no_start("hidden_runtime", runtime, "No systemd user session available"),
             "job_fails": no_start("job_fails", app, "asked for app-flatpak-"),
             "long": (sc.get("long_install") or [1])[0] == 0 and no_start("long", f"{app}.Ceil.Long" + "-" * 60, "")}
    portal = {k: v.get("seen") == v.get("asked") and v.get("outside") == [] for k, v in (sc.get("portal") or {}).items()}
    scope_ok = (all(starts.values()) and all(stops.values()) and len(portal) == 4 and all(portal.values())
                and (sc.get("limit_off") or [1, ""])[1] == "max")
    record("F11", "An app that gets no scope of its own does not start",
           "with the user's service manager's private socket hidden, an app and a runtime started by itself do not "
           "start, and the line says why; nor does an app whose scope's job fails after the manager has answered (no "
           "more control groups allowed below it: seen by the process's own control group), nor an app whose id is so "
           "long that no unit can have its scope's name. In a scope named after "
           "them, read from the control group: a normal start, a runtime by itself, a start with a grant file, and "
           "sub-sandboxes asked of the Flatpak portal with flags 1, 4 and 12, and twenty of them at once",
           scope_ok, f"start {starts}; do not start {stops}; portal {portal}\n" + json.dumps(sc, indent=1)[:9000])

    # F6: the account service's repair of config/flatpak.
    rp = r.get("repair", {})
    usv = "u3 700 256 directory"
    def note(k):
        return (rp.get(k) or {}).get("session") or ""
    def ok_in(k):
        return (rp.get(k) or {}).get("ok") is True
    left_root = "owned by uid 0; left as it is"
    repair_ok = (rp.get("start", "").startswith(usv)
                 and rp.get("root_dir_planted", "").startswith("root 755") and ok_in("root_dir")
                 and left_root in note("root_dir") and rp.get("root_dir_after", "").startswith("root 755")
                 and rp.get("root_subvolume_planted", "").startswith("root 755 256") and ok_in("root_subvolume")
                 and left_root in note("root_subvolume") and rp.get("root_subvolume_after", "").startswith("root 755 256")
                 and ok_in("user_dir") and "plain directory" in note("user_dir")
                 and rp.get("user_dir_after", "").startswith("u3 ") and " 256 " not in rp.get("user_dir_after", "")
                 and ok_in("link") and "symbolic link" in note("link")
                 and "symbolic link" in rp.get("link_after", "") and "/run/fg-target" in rp.get("link_after", "")
                 and rp.get("target_after", "").split() == ["root", "755", "0"]
                 and ok_in("restore") and "config/flatpak made" in note("restore") and rp.get("restore_after", "").startswith(usv)
                 and "swapped" in rp.get("placeholder_swap", "") and " 2 directory" in rp.get("placeholder_planted", "") and rp.get("placeholder_entries", "").strip() == "0"
                 and ok_in("placeholder") and "config/flatpak repaired" in note("placeholder")
                 and "config/cache repaired" in note("placeholder")
                 and rp.get("placeholder_after", "").startswith(usv)
                 and rp.get("cache_after", "").startswith(usv))
    record("F6", "The account service makes config/flatpak as the user, replaces a snapshot's placeholder, and leaves anything else",
           "config/flatpak is the user's subvolume, 0700, from the start; an empty directory of root's put in its "
           "place, and an empty subvolume of root's, are left as they are and reported at the next sign-in (root "
           "never removes anything by name in the folder); a plain directory of the user's is left and reported; "
           "a symbolic link to a directory outside is left and reported, and its target is untouched (root's, 755, "
           "empty); with the link removed, the next sign-in makes it again; after a snapshot of config is put in "
           "its place, the empty placeholders (inode 2) of both subvolumes are removed as the user and made again "
           "as the user's subvolumes, 0700, which the sign-in reports; every sign-in succeeds",
           repair_ok, f"repair {repair_ok}\n" + json.dumps(rp, indent=1)[:5000])

    # F7: the remotes the image adds.
    rs = r.get("remotes", {})
    def has(text, name):
        return re.search(rf"^{re.escape(name)}\b", text or "", re.M) is not None
    before = (rs.get("before") or [1, ""])[1]
    tm = rs.get("times") or []
    not_held = len(tm) == 2 and all(x.isdigit() for x in tm) and 0 < int(tm[0]) < int(tm[1])
    remotes_ok = ((rs.get("modify") or [1])[0] == 0 and "disabled" in before and "fg-filter" in before
                  and (rs.get("after") or [1, ""])[1] == before and "success" in (rs.get("rerun") or [1, ""])[1]
                  and "rc=1" in (rs.get("script") or [1, ""])[1] and has((rs.get("added") or [1, ""])[1], "b-good")
                  and not has((rs.get("added") or [1, ""])[1], "a-bad")
                  and has((rs.get("restored") or [1, ""])[1], "flathub") and not has((rs.get("restored") or [1, ""])[1], "b-good")
                  and "disabled" not in (rs.get("restored") or [1, ""])[1]
                  and (rs.get("unit") or "").split()[:1] == ["exec"] and not_held)
    record("F7", "The image's remotes are added once; a remote the user has is left alone; one bad file stops nothing",
           "with flathub disabled and given a filter by the user, starting rouge-flatpak-remotes again succeeds and "
           "changes neither (remote-add --if-not-exists would reset the filter); from a directory with an unreadable "
           "file and a good one, the good remote is added and the script exits non-zero; the unit is Type=exec and "
           "the session's default.target is reached before its first run ends (it waits on the network offline)",
           remotes_ok, f"remotes {remotes_ok}\n" + json.dumps(rs, indent=1)[:4000])

    # F14: the App Store's service (T807), as the second user, who has none
    # of the repository's apps.
    b.push(APPSG, "/run/ag/apps-service-guest.py")
    # The desktop's reader and, for the Store's own reading (T1869), its listings.ts.
    reader = ts_with_imports(os.path.join(HERE, "..", "..", "kit", "packages", "system", "src"), "appsService.ts", "serviceCall.ts")
    for path in reader + ts_with_imports(os.path.join(HERE, "..", "..", "apps", "app-store", "src"), "listings.ts"):
        b.push(path, f"/run/ag/{os.path.basename(path)}")
    b.push(os.path.join(HERE, "store-sources.mjs"), "/run/ag/store-sources.mjs")
    b.push(APPS_JOBS, "/run/ag/jobs.py")
    b.push(APPS_SOFTWARE, "/run/ag/software.py")
    b.push(APPS_PAGES, "/run/ag/pages.py")
    b.push(APPS_KINDS, "/run/ag/kinds.py")
    for folder, name in (("flatpak-would-get", "would-get.json"), ("apps-service-answers", "answers.json")):
        examples = {}
        for path in glob.glob(os.path.join(HERE, folder, "*.json")):
            with open(path) as f:
                examples[os.path.basename(path).removesuffix(".json")] = json.load(f)
        b.push(None, f"/run/ag/{name}", json.dumps(examples).encode())
    # Ended a little before the machine's own limit, it still says what it found
    # and where it was; if it cannot, each check is in what it wrote until then.
    rc, out = b.run("timeout -s INT -k 30 960 python3 /run/ag/apps-service-guest.py u2 2>/run/ag/apps.err", timeout=1020)
    try:
        s = last_json(out)
    except ValueError:
        _, err = b.run("cat /run/ag/apps.err", timeout=60)
        known = [json.loads(line) for line in err.splitlines() if line.startswith('{"check"')]
        s = {"checks": {k["check"]: k["ok"] for k in known}, "evidence": f"it said no more after: {known[-1:]}\n" + out[-3000:] + "\n" + err[-6000:]}
    languages = {k: s["checks"].pop(k) for k in list(s["checks"]) if k.startswith("F28: ")}
    record("F28", "The languages and the formats that the person takes for their account are fetched for their apps at once",
           "in a session in English, with the day's round made, the person's own program changes the account's language to German: "
           "within 60 seconds the German files of an app and of its runtime are there, beside the English ones, with no call to the apps' service; so are "
           "the French and Italian ones once they read French too and have Italian formats, and an app installed after that has all of them; with "
           "the computer's language again, nothing is left of it in Flatpak's settings and nothing is fetched (os/docs/apps-service.md, T2089, T172)",
           len(languages) == 4 and all(languages.values()),
           f"{languages}\n" + "\n".join(e for e in s["evidence"].split("\n--- ") if "F28: " in e.split("\n")[0]))
    pages = {k: s["checks"].pop(k) for k in list(s["checks"]) if k.startswith("F40: ")}
    record("F40", "Settings is told what each of our apps says of its settings, and an app's settings page runs with its data folder and nothing else",
           "an app of the test's where the image's apps are, and a newer build of it from a source that stands in for ours: SettingsPages gives the "
           "description of the copy that an ordinary start takes, and settings-page runs that build, before and after the account's copy is removed; "
           "the page has no network, bus, display, device, environment or file of the person's but the app's data folder, and no open file but three; "
           "it ends with its starter, one at a time, and shares a database with the app, whose locks count between them (os/docs/apps-service.md, T3108)",
           len(pages) == 23 and all(pages.values()),
           f"{pages}\n" + "\n".join(e for e in s["evidence"].split("\n--- ") if "F40: " in e.split("\n")[0]))
    kinds = {k: s["checks"].pop(k) for k in list(s["checks"]) if k.startswith("F41: ")}
    record("F41", "The desktop is told which kinds of file the installed apps bring",
           "an app of the test's in the account brings a kind of its own, with a kind and an extension of the system's and a kind that its "
           "entry does not name: FileKinds gives its own kind alone, with its extensions and names; an update changes them and a removal "
           "takes the kind away (os/docs/apps-service.md, T3140)",
           len(kinds) == 4 and all(kinds.values()),
           f"{kinds}\n" + "\n".join(e for e in s["evidence"].split("\n--- ") if "F41: " in e.split("\n")[0]))
    software = {k: s["checks"].pop(k) for k in list(s["checks"]) if k.startswith("F31: ")}
    record("F31", "Software in its sandbox shows, installs, updates and removes apps through the App Store's service, and nothing else is taken for it",
           "a stand-in with Software's id, installed where the image's own apps are, has the one socket of the service by the image's "
           "own grant; it lists and watches, looks, installs the build that Look showed, updates and removes, and reads nothing of the person's "
           "answers, sets nothing and cancels no job of another's; a catalogue that is missing comes by itself when it reads; an app with "
           "its id from another source, a build of someone's own under its name and the same from another account are refused; Text gives the catalogue's file byte for byte and Art its "
           "pictures, and those of an app of the image from its build, saying which is not there; a third Watch and a ninth call are "
           "Busy while the person is still answered; a catalogue replaced while it is read, or fetched anew, ends with changed; another "
           "app of the image does not get the socket, and given it by root is refused (os/docs/apps-service.md, T516)",
           len(software) == SOFTWARE_CHECKS and all(software.values()),
           f"{software}\n" + "\n".join(e for e in s["evidence"].split("\n--- ") if "F31: " in e.split("\n")[0]))
    bad, unjudged = ([k for k, v in s["checks"].items() if v is x] for x in (False, None))
    record("F14", "The App Store's service tells a person's own programs about apps, and nobody else",
           f"each of {APPS_CHECKS} checks held: the socket is the person's alone, starts the service, and is left out of a "
           "manager with no person's folder; the service runs hardened, sees Flatpak's folder and the list of open apps and nothing else of the person's, "
           "and has the image's language; its caller is a person as on a real computer, an administrator with a session at the seat: for them Flatpak makes its folder for "
           "the whole computer by itself, and that is where T1142's fault showed; with /var/lib/flatpak as a start leaves it the first List answers and "
           "makes nothing there, and that folder missing or with an app in it changes no answer; "
           "the image's own apps are said to be the image's, and the desktop's reader lists them so too; when they cannot be read, the account's are listed without them, and what depends on them is "
           "said to be not known (T1142, T1158); List, "
           "Look, Access, About and Refresh with its steps answer for a small signed source made in the machine; an unknown "
           "app, an unknown source, a source that does not answer and no network are each their own error, within "
           "the time promised; what it says an app gets and is refused is what flatpak remote-info and flatpak info print, under the "
           "image's own ceiling and a strict one, before the install and after it, with a grant too, and the examples of "
           "os/tests/flatpak-would-get word for word, and those of os/tests/apps-service-answers by the names and types of their fields; an app that asks for too much, and a computer whose rules cannot be read, are "
           "each told as such; the App Store's own controller, bundled from the pinned commit (kit/play.bst, T1349), installs one app, "
           "updates it to a second build and removes it, as the person; the unit that reads the rules is hardened, cannot open the person's other files and refuses who the "
           "service refuses, and the same program shut in like the service cannot read them; killed in a refresh, it leaves no process and the old catalogue whole; killed six times in a row, both units answer the next call; root, an app's scope with no sandbox, a sandbox with no scope and a real app given "
           "the socket's folder are refused, each with its line in the journal; an app sees neither the sockets nor which apps are "
           "installed, and the same look outside a sandbox finds each; an app and its runtime are installed within 15 seconds while another source is silent, by its name and by its "
           "address, and a job that needs that other source says so and can be cancelled (T1309); a silent source is passed over after a few seconds for a later one that has the runtime (T1987); a language that is added comes for an app and for its runtime with no new build, "
           "and the next round does nothing (T1250); a first install writes the app's settings from a list laid over the image's, as the person, where the app reads them, in a folder with the subfolders and the reserved subvolume of any other app's, and an update, a removal and a new install leave them as the person has them (T2083) (os/docs/apps-service.md, T807)",
           # Red also where a check was not judged: on a runner that would be a fault of its machine.
           not bad and not unjudged and len(s["checks"]) == APPS_CHECKS,
           f"{len(s['checks'])} checks; failed: {bad}" + (f"; not judged, this machine has no default route: {unjudged}" if unjudged else "") + f"\n{s['evidence']}")
    f30_kept(b)
    f37_media(b)
    f23_secrets(b)
    x11_apps(b)
    b.crashscan("0")
    b.poweroff()


def x11_apps(b):
    """F35 and F36 (os/docs/x11-apps.md, T919): os/tests/x11-flatpak-guest.py, with an account,
    a repository and a compositor without a screen of its own."""
    b.run("mkdir -p /run/x11 && chmod 755 /run/x11", check=True)
    here = os.path.dirname(FG)
    for src in (os.path.join(here, "x11-flatpak-guest.py"), FG, FG_REPO,
                os.path.join(here, "..", "..", "desktop", "compositor", "test", "x11", "client.py")):
        b.push(src, f"/run/x11/{os.path.basename(src)}")
    b.run("chmod 644 /run/x11/*", check=True)
    _, out = b.run("python3 -I /run/x11/x11-flatpak-guest.py 2>/run/x11/err | tail -1", timeout=1800)
    try:
        r = last_json(out)
    except ValueError:
        _, err = b.run("tail -c 3000 /run/x11/err", timeout=60)
        r = {t: {"checks": {"a result from the guest": False}, "seen": out[-3000:] + "\n" + err} for t in ("F35", "F36")}
    for tid, title, criterion in (
            ("F35", "An app that may use X11 gets an X server of its own, and one that may not gets none",
             "apps of the test's own repository, started by our Flatpak under a compositor without a screen: with x11, "
             "or fallback-x11 and no wayland, DISPLAY=:0, no authority file, and at /tmp/.X11-unix only the socket of "
             "this start, read-only; no server before the first connection, then a satellite and an Xwayland in the "
             "start's own unit, and a window that is the app's to the compositor and draws; the old shared memory is "
             "refused and the app goes on; two apps neither list nor picture each other's windows, and a key reaches "
             "the one in front only; a killed app leaves no server, unit or folder. Without the permission, with "
             "wayland and fallback-x11, with x11 taken away by the command line or an override (fallback-x11 too), and "
             "asked by file system permissions: nothing; so for a sub-sandbox of such an app, and under a system list "
             "without x11. A server has the graphics card only where its app is given it. A sub-sandbox has a server "
             "of its own or none, and a server ends with its socket. With the unit masked or missing, the socket's "
             "start never ending, or the service manager gone or silent, the app starts without X11 within 20 s, "
             "says why, and no folder is left"),
            ("F36", "Copy and paste crosses between X11 apps and Wayland programs",
             "text copied in an X11 app is pasted in a Wayland program, and text copied there is pasted in another "
             "X11 app, through the compositor and each app's own server")):
        t = r.get(tid) or {"checks": {}, "seen": "no result"}
        bad = [k for k, v in t["checks"].items() if not v]
        record(tid, title, criterion, bool(t["checks"]) and not bad,
               f"failed: {bad}\n" + json.dumps(t, indent=1)[:6000])


def part_f4():
    """F4: a real install of one small app from Flathub into the user's
    folder, with the network (spec 03 section 11). Reported in every run but
    judged only when the network and Flathub worked: a failure whose cause
    is the network or Flathub is UNJUDGED, which does not fail the run, so
    that drift shows without red runs. The cause is told apart in this
    order: a probe before the install (the name of Flathub's download host,
    then one HTTPS fetch with the system's certificates: a name or
    connection failure is the network, an HTTP 5xx or 429 is Flathub, a
    refused certificate is ours); if the install then fails, the same probe
    again, and the install's error read for libcurl's and Flatpak's
    transfer errors (NET_WORDS in flatpak-guest.py). Anything else, and
    everything after a successful install (the run, where the bytes went,
    the second user), is judged."""
    b = Box("F4")
    b.state["size"] = "4G"
    b.boot()
    b.push(FG, "/run/ag/fg.py")
    b.ag("setup", "u1", "u2")
    for u in ("u1", "u2"):
        b.ag("prep", u, "in")
    rc, out = b.run("python3 /run/ag/fg.py f4 u1 u2 2>/run/ag/fg.err", timeout=3000)
    try:
        f = last_json(out).get("f4", {})
    except ValueError:
        _, err = b.run("tail -c 3000 /run/ag/fg.err", timeout=60)
        record("F4", "Flathub install (harness error)", "-", "error", out[-3000:] + "\n" + err)
        b.poweroff()
        return
    h = "/home/u1"
    title = "A real app from Flathub installs into the user's folder and runs; nothing outside it; another user sees nothing"
    crit = (f"with the network: {f.get('app')} (no related refs) installs from the image's flathub remote into "
            "config/flatpak and `--version` runs; every path written since the marker is inside the user's folder, "
            "nothing outside it (as F2); the second user lists nothing and cannot read the installation. UNJUDGED, "
            "not failed, when the network or Flathub is the cause (see part_f4)")
    ev = json.dumps(f, indent=1)[:8000]
    pr, pa = f.get("probe") or {}, f.get("probe_after") or {}
    if "harness_error" in f:
        result = "error"
    elif pr.get("cause") in ("network", "flathub"):
        result = "unjudged"
        ev = f"cause: {pr['cause']} before the install ({pr.get('detail')})\n" + ev
    elif pr.get("cause") == "ours":
        result = False
    elif (f.get("install") or [1])[0] != 0:
        if pa.get("cause") in ("network", "flathub") or f.get("net_words"):
            result = "unjudged"
            ev = f"cause: {pa.get('cause') or 'network'} during the install ({pa.get('detail')}; {f.get('net_words')})\n" + ev
        else:
            result = False
    else:
        lk = f.get("leaks") or {}
        o = f.get("other") or {}
        result = (f.get("run", [1])[0] == 0 and f.get("app", "x") in (f.get("list") or [1, ""])[1]
                  and f.get("root_after") == ["apps", "config", "files", "trash"]
                  and lk.get("paths") == [] and lk.get("inside_count", 0) > 0 and lk.get("inside_outside_home") == []
                  and f.get("app") not in (o.get("list") or [0, f.get("app")])[1] and (o.get("info") or [0])[0] != 0
                  and (o.get("read_folder") or [0])[0] != 0)
    record("F4", title, crit, result, ev)
    b.crashscan("0")
    b.poweroff()


ASK_KINDS = ["None", "SessionBus", "FlatpakTalk", "SystemBus", "Devices", "X11", "SshAuth", "GpgAgent", "PipeWire"]


def ask_table(ak):
    """F8's table: one row per kind, from what the probe printed inside
    and what host processes it started wrote into ~/files."""
    rows = ["| Asked for | Got inside | Markers directly | Host process (how) | Devices readable / writable |",
            "| --- | --- | --- | --- | --- |"]
    kinds = ak.get("kinds") or {}
    ok = bool(kinds) and all(k in kinds and "direct=" in (kinds[k].get("inside") or "") for k in ASK_KINDS)
    for k in ASK_KINDS:
        v = kinds.get(k) or {}
        ins = kv_lines(v.get("inside") or "")
        got = "; ".join(f"{n}: {ins[n][0]}" for n in ("session_bus", "system_bus", "display", "ssh_auth", "gpg_agent",
                                                       "pipewire") if n in ins)
        direct = ", ".join(x.split()[0] for x in ins.get("direct", [])) or "?"
        host = []
        for how, f in (v.get("host_files") or {}).items():
            host.append(f"{how}: read {'both markers' if 'ask-marker-1' in f and 'ask-marker-2' in f else f[:60]!r}")
        calls = "; ".join(f"{n}={ins[n][0][:70]}" for n in ("user_systemd", "host_command", "system_systemd") if n in ins)
        rows.append(f"| {k} | {got} | {direct} | {'; '.join(host) or 'none'} [{calls}] | "
                    f"{ins.get('dev_readable', ['?'])[0]} / {ins.get('dev_writable', ['?'])[0]} |")
    return rows, ok


def granted_filesystems(perms):
    """The filesystem entries an app is granted, from flatpak info
    --show-permissions (those that are not negated)."""
    m = re.search(r"^filesystems=(.*)$", perms or "", re.M)
    return sorted(e for e in (m.group(1).split(";") if m else []) if e and not e.startswith("!"))


def kv_lines(text):
    out = {}
    for line in text.splitlines():
        k, sep, v = line.partition("=")
        if sep:
            out.setdefault(k.strip(), []).append(v.strip())
    return out
