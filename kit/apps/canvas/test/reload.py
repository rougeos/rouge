"""The canvas keeps its tree through every kind of hot reload (T278).

Twice the owner's canvas (dev mode, hot reload from the checkout) went blank and stayed blank after
a reload: the inspect interface's tree held the root and the overlay layer only, and the log held
host errors (`patch: unknown node N`, `insert: unknown parent N`, `insert: unknown child N`). This
runs the canvas in dev mode as the owner does, on the components' entries, and puts it through the
sequences seen then, one after the other:

- an edit to a component;
- the components' barrel file (`index.ts`) and a component saved together;
- an entry file added, then deleted, while the canvas runs;
- three saves a few hundred milliseconds apart, so that a reload arrives while one is applied;
- an edit to a module of the canvas that nothing accepts (a program reload: every module is
  loaded again, the renderer's too);
- an edit to the renderer's own modules;
- many files saved at once (a landing pulled into the checkout);
- all of them put back at once.

Then a table is left open over a program reload: each of its rows must draw the icon it drew before.

Then what left a design round's window blank until the next save (T823): a hook in a plain
TypeScript file that calls one more hook (an app's controller, and the canvas's own `use-stage.ts`)
must start its component anew, with no error; an entry that throws shows its error in its place and
is drawn again when repaired; and a component of the canvas itself that throws, which takes the
whole tree down, leaves the error in the window and not a blank one, and the canvas is drawn again
at the save that repairs it.

Then the safety net (packages/react/src/reconciler.ts, "out of step"): an entry, added for the
check, hands the renderer a report as the host makes it when it does not hold a node the renderer
named (`patch: unknown node N`), when it mounts. In dev mode the canvas must be mounted again from
nothing once ({"event":"remount"}), and the report that the remounted entry makes again at once
must not start a second remount ({"event":"host-fault"}, once): no loop. That the host makes such
a report for an op on a node it does not hold is the core's own test (crates/core/tests/tree.rs).

After each, once the log is quiet, the tree must still hold the canvas (its list of entries, and
at least half of the elements it held before) and the log no host error, no app error, and no
warning that listeners pile up on the process. Every
file is put back however the check ends.

Run inside a headless session (tests/lib/session.sh), from kit/: part `canvas-reload` of
packages/components/test/behaviour.sh.
"""
import glob, json, os, re, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import Inspect, InspectError  # noqa: E402

NODE = os.environ.get("KIT_NODE", "node")
CANVAS = os.path.join(KIT, "packages", "canvas", "node", "cli.mjs")
COMPONENTS = os.path.join(KIT, "packages", "components", "src")
TOOLBAR = os.path.join(COMPONENTS, "toolbar.tsx")
BARREL = os.path.join(COMPONENTS, "index.ts")
BUTTON_ENTRY = os.path.join(COMPONENTS, "Button.canvas.tsx")
PROBE_ENTRY = os.path.join(COMPONENTS, "zzReloadProbe.canvas.tsx")
CANVAS_STATE = os.path.join(KIT, "apps", "canvas", "src", "state.ts")
CANVAS_APP = os.path.join(KIT, "apps", "canvas", "src", "canvas.tsx")
CANVAS_STAGE = os.path.join(KIT, "apps", "canvas", "src", "use-stage.ts")
RENDERER = os.path.join(KIT, "packages", "react", "src", "reconciler.ts")
MANY = sorted(
    f for d in ("packages/components/src", "packages/canvas/src", "packages/react/src", "apps/canvas/src")
    for f in glob.glob(os.path.join(KIT, d, "*.ts")) + glob.glob(os.path.join(KIT, d, "*.tsx"))
    if not f.endswith(".d.ts")
)
PROBE_SOURCE = '''import { entry } from "@rouge-kit/canvas";
import { Text } from "./text.tsx";

export const Probe = entry("Reload probe", () => <Text>A file the reload check adds and deletes</Text>, { group: "Lab/Reload probe", hidden: true });
'''
# The report is handed to the renderer's event callback as the host's event would arrive.
FAULT_SOURCE = '''import { useEffect } from "react";
import { entry } from "@rouge-kit/canvas";
import { Text } from "./text.tsx";

const Fault = () => {
  useEffect(() => {
    (globalThis as any).__kitWindow?.dispatch?.(JSON.stringify({ t: "error", message: "patch: unknown node 999999999 (apps/canvas/test/reload.py)" }));
  }, []);
  return <Text>An entry that reports a node the host does not hold</Text>;
};

export const Report = entry("Reload fault", () => <Fault />, { group: "Lab/Reload fault" });
'''
FAULT_ENTRY = os.path.join(COMPONENTS, "zzReloadFault.canvas.tsx")
# Rows that differ in nothing but their icon, so a picture of one tells which icon it draws.
ICONS_SOURCE = '''import { entry } from "@rouge-kit/canvas";
import { file, folder } from "@rouge-kit/icons";
import { Table } from "./table.tsx";

const ROWS = [folder, file, file, file, folder].map((icon, i) => ({ id: `r${i}`, icon }));
const COLUMNS = [{ id: "name", title: "Name", value: () => "The same", icon: (r: (typeof ROWS)[number]) => r.icon }];

export const Icons = entry("Reload icons", () => <Table testID="reload-icons" label="Files" rows={ROWS} rowKey={(r) => r.id} columns={COLUMNS} />, { group: "Lab/Reload icons" });
'''
ICONS_ENTRY = os.path.join(COMPONENTS, "zzReloadIcons.canvas.tsx")
# An app's component and its controller, in files of their own as an app has them: a component in the
# entry's file starts anew at each of its updates, and shows nothing of what a refresh keeps.
HOOKED_SOURCE = '''import { entry } from "@rouge-kit/canvas";
import { ReloadProbe } from "./zzReloadProbe.tsx";

export const HookedEntry = entry("Reload hook", () => <ReloadProbe />, { group: "Lab/Reload hook" });
'''
PROBE_COMPONENT_SOURCE = '''import type { FC } from "react";
import { Text } from "./text.tsx";
import { useReloadProbe } from "./useReloadProbe.ts";

export const ReloadProbe: FC = () => {
  const said = useReloadProbe();
  return <Text testID="reload-hooked">{said}</Text>;
};
'''
PROBE_COMPONENT = os.path.join(COMPONENTS, "zzReloadProbe.tsx")
HOOKED_ENTRY = os.path.join(COMPONENTS, "zzReloadHook.canvas.tsx")
HOOK_SOURCE = '''import { useMemo, useState } from "react";
import { controller } from "@rouge-kit/react";

export const useReloadProbe = controller(function useReloadProbe(): string {
  const [a] = useState("one");
  return useMemo(() => `hook ${a}`, [a]);
});
'''
HOOK_ONE_MORE = HOOK_SOURCE.replace('  return useMemo(() => `hook ${a}`, [a]);', '  const [b] = useState("two");\n  return useMemo(() => `hook ${a} ${b}`, [a, b]);')
HOOK_THROWS = HOOK_SOURCE.replace("  return useMemo", '  if (a) throw new Error("reload.py: an entry that throws");\n  return useMemo')
HOOK = os.path.join(COMPONENTS, "useReloadProbe.ts")
failures = []


def check(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + json.dumps(detail)[:1200], flush=True)
    if not ok:
        failures.append(name)


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def log_lines(path):
    out = []
    for l in open(path, errors="replace"):
        l = l.strip()
        if l.startswith("{"):
            try:
                out.append(json.loads(l))
                continue
            except ValueError:
                pass
        out.append({"text": l})
    return out


class Files:
    """Saves files as an editor would, and puts every one back at the end."""

    def __init__(self):
        self.orig = {}

    def keep(self, path):
        if path not in self.orig:
            self.orig[path] = open(path).read() if os.path.exists(path) else None

    def touch(self, path, n):
        self.keep(path)
        base = self.orig[path] or ""
        with open(path, "w") as f:
            f.write(base + f"\n// a hot reload (apps/canvas/test/reload.py, {n})\n")

    def write(self, path, text):
        self.keep(path)
        with open(path, "w") as f:
            f.write(text)

    def delete(self, path):
        self.keep(path)
        if os.path.exists(path):
            os.remove(path)

    def restore(self):
        for path, text in self.orig.items():
            if text is None:
                if os.path.exists(path):
                    os.remove(path)
            elif not os.path.exists(path) or open(path).read() != text:
                with open(path, "w") as f:
                    f.write(text)


def main():
    work = tempfile.mkdtemp(prefix="kit-canvas-reload-")
    sock = os.path.join(work, "inspect.sock")
    log = os.path.join(work, "canvas.log")
    env = dict(os.environ, KIT_CANVAS_RUN=os.path.join(work, "run"), KIT_CANVAS_STATE=os.path.join(work, "state.json"),
               KIT_INSPECT=sock, RUNE_CPU_FIRST="only")
    for k in ("KIT_CANVAS_MODE", "KIT_CANVAS_CONTROL", "KIT_CANVAS_SESSION", "KIT_CANVAS_SESSION_NAME"):
        env.pop(k, None)
    files = Files()
    err = open(log, "w")
    p = subprocess.Popen([NODE, CANVAS, "dev", COMPONENTS, "--size", "1200x760"], cwd=KIT, env=env,
                         stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
    ins = Inspect(sock)

    def tree():
        try:
            return ins.call("tree", wait=10)
        except (OSError, InspectError, ValueError):
            return None

    def shape():
        t = tree()
        if t is None:
            return {"nodes": 0, "entries": 0}
        ns = list(walk(t))
        return {"nodes": len(ns), "entries": sum(1 for x in ns if (x.get("id") or "").startswith("entry:"))}

    def quiet(timeout=90, still=2.5):
        """Waits until the log has not grown for `still` seconds, then for the window to be idle."""
        end = time.time() + timeout
        size, since = -1, time.time()
        while time.time() < end:
            s = os.path.getsize(log)
            if s != size:
                size, since = s, time.time()
            elif time.time() - since >= still:
                break
            time.sleep(0.2)
        try:
            ins.call("idle", wait=10, timeout=5)
        except (OSError, InspectError, ValueError):
            pass
        time.sleep(0.3)

    def bad_lines(start):
        ls = log_lines(log)[start:]
        # A listener added to the process by each load of a module piles up across reloads.
        return [l for l in ls if "host error" in l.get("text", "") or "MaxListenersExceededWarning" in l.get("text", "")
                or l.get("event") in ("app-error", "app-exit", "app-gone", "hmr-error")]

    def uncaught(start):
        return [l["text"] for l in log_lines(log)[start:] if l.get("text", "").startswith("uncaught")]

    def caught(start):
        """Errors that a boundary caught: an entry's is drawn anew after a reload, so the tree alone hides them."""
        return [l["text"] for l in log_lines(log)[start:] if l.get("text", "").startswith("caught")]

    def node(id):
        return next((x for x in walk(tree() or {}) if x.get("id") == id), None)

    def said(id):
        n = node(id)
        return n and " ".join(str(x.get("label") or x.get("value") or "") for x in walk(n)).strip()

    def events(start, name):
        return sum(1 for l in log_lines(log)[start:] if l.get("event") == name)

    try:
        end = time.time() + 120
        while time.time() < end and shape()["entries"] < 3:
            time.sleep(0.5)
        quiet()
        base = shape()
        if base["entries"] < 3:
            raise RuntimeError("the canvas did not list its entries: " + open(log).read()[-3000:])
        print(f"canvas up: {base}", flush=True)

        def step(name, act, entries=None):
            start = len(log_lines(log))
            act()
            quiet()
            now = shape()
            bad = bad_lines(start)
            want = base["entries"] if entries is None else entries
            detail = {"tree": now, "before": base, "program_reloads": events(start, "program-reload"),
                      "remounts": events(start, "remount"), "errors": len(bad), "first_errors": [l.get("text") or l for l in bad[:4]]}
            check(f"reload.{name}", now["entries"] >= want and now["nodes"] * 2 >= base["nodes"] and not bad, detail)

        step("component", lambda: files.touch(TOOLBAR, 1))
        step("barrel-and-component", lambda: (files.touch(BARREL, 2), time.sleep(0.05), files.touch(TOOLBAR, 2)))
        # Hidden entries are not listed in the sidebar: the list keeps its length.
        step("entry-added", lambda: files.write(PROBE_ENTRY, PROBE_SOURCE))
        step("entry-deleted", lambda: files.delete(PROBE_ENTRY))
        step("overlapping", lambda: (files.touch(TOOLBAR, 3), time.sleep(0.4), files.touch(BARREL, 3), time.sleep(0.4), files.touch(BUTTON_ENTRY, 3)))
        step("program-reload", lambda: files.touch(CANVAS_STATE, 4))
        step("renderer", lambda: files.touch(RENDERER, 5))
        step("many-files", lambda: [files.touch(f, 6) for f in MANY])
        step("all-put-back", files.restore)
        # A table left open: the app's modules start again, and each row still draws its own icon.
        files.write(ICONS_ENTRY, ICONS_SOURCE)
        quiet()

        def rows_drawn(when):
            """The pictures of three rows: two with a folder, and one with a file between them."""
            pictures = []
            for row in ("r0", "r2", "r4"):
                path = os.path.join(work, f"icons-{when}-{row}.png")
                ins.call("snapshot", path=path, id=f"reload-icons-{row}")
                with open(path, "rb") as f:
                    pictures.append(f.read())
            return pictures

        start = len(log_lines(log))
        try:
            ins.call("act", id="entry:zzReloadIcons.canvas.tsx#Icons", action="press")
            quiet()
            before = rows_drawn("before")
            files.touch(CANVAS_STATE, 7)
            quiet()
            after = rows_drawn("after")
            detail = {"told_apart": before[0] == before[2] != before[1], "same_after": after == before,
                      "program_reloads": events(start, "program-reload"), "errors": bad_lines(start)[:4]}
            ok = detail["told_apart"] and detail["same_after"] and detail["program_reloads"] >= 1 and not detail["errors"]
        except (OSError, InspectError, ValueError) as e:
            ok, detail = False, str(e)
        check("reload.rows-keep-their-icons", ok, detail)
        files.restore()
        quiet()
        # T823. The hook of an entry's component, in its own file, calls one more hook.
        files.write(HOOK, HOOK_SOURCE)
        files.write(PROBE_COMPONENT, PROBE_COMPONENT_SOURCE)
        files.write(HOOKED_ENTRY, HOOKED_SOURCE)
        quiet()
        try:
            ins.call("act", id="entry:zzReloadHook.canvas.tsx#HookedEntry", action="press")
            quiet()
            start, first = len(log_lines(log)), said("reload-hooked")
            files.write(HOOK, HOOK_ONE_MORE)
            quiet()
            then = said("reload-hooked")
            check("reload.hook-calls-one-more", first == "hook one" and then == "hook one two" and not caught(start) and not uncaught(start) and not bad_lines(start),
                  {"first": first, "then": then, "caught": caught(start)[:2], "uncaught": uncaught(start)[:2], "errors": bad_lines(start)[:4]})
            # It throws: its error in its place, the canvas around it as it was; then it is repaired.
            start = len(log_lines(log))
            files.write(HOOK, HOOK_THROWS)
            quiet()
            shown, now = said("canvas-error"), shape()
            files.write(HOOK, HOOK_SOURCE)
            quiet()
            again = said("reload-hooked")
            check("reload.entry-throws", "an entry that throws" in (shown or "") and now["entries"] >= base["entries"] and again == "hook one"
                  and not node("canvas-error") and not uncaught(start), {"shown": shown, "tree": now, "repaired": again, "uncaught": uncaught(start)[:2]})
        except (OSError, InspectError, ValueError) as e:
            check("reload.hook-calls-one-more", False, str(e))
        # The canvas's own hook calls one more.
        stage = open(CANVAS_STAGE).read()
        start = len(log_lines(log))
        files.write(CANVAS_STAGE, re.sub(r"(export function useStage\([^{]*\{\n)", r"\1  useState(0);\n", stage, count=1))
        quiet()
        now = shape()
        check("reload.canvas-hook-calls-one-more", open(CANVAS_STAGE).read() != stage and now["entries"] >= base["entries"] and not uncaught(start)
              and not bad_lines(start), {"tree": now, "uncaught": uncaught(start)[:2], "errors": bad_lines(start)[:4]})
        # The canvas itself throws, at every mount; then it is repaired.
        app = open(CANVAS_APP).read()
        start = len(log_lines(log))
        files.write(CANVAS_APP, re.sub(r"(export const Canvas: [^\n]*=> \{\n)", r'\1  if (props.files) throw new Error("reload.py: the canvas throws");\n', app, count=1))
        quiet()
        shown, tries = said("kit-uncaught"), events(start, "remount")
        files.write(CANVAS_APP, app)
        quiet()
        now = shape()
        check("reload.canvas-throws", "the canvas throws" in (shown or "") and tries == 1 and now["entries"] >= base["entries"] and not node("kit-uncaught"),
              {"shown": shown, "tries": tries, "repaired": now, "remounts": events(start, "remount")})
        files.restore()
        quiet()
        # The safety net: one remount, and no second one for the report made again at once.
        files.write(FAULT_ENTRY, FAULT_SOURCE)
        quiet()
        start = len(log_lines(log))
        fault_row = "entry:zzReloadFault.canvas.tsx#Report"
        try:
            ins.call("act", id=fault_row, action="press")
        except (OSError, InspectError, ValueError) as e:
            print(f"could not open the fault entry: {e}", flush=True)
        quiet(60, 3)
        now = shape()
        remounts = [l for l in log_lines(log)[start:] if l.get("event") == "remount"]
        faults = [l for l in log_lines(log)[start:] if l.get("event") == "host-fault"]
        reports = sum(1 for l in log_lines(log)[start:] if "unknown node 999999999" in l.get("text", ""))
        check("reload.remount-once-on-host-fault", len(remounts) == 1 and len(faults) == 1 and reports >= 2
              and now["entries"] >= base["entries"] + 1 and now["nodes"] * 2 >= base["nodes"],
              {"remounts": remounts, "host_faults": faults, "reports": reports, "tree": now})
        files.delete(FAULT_ENTRY)
        quiet()
        # The window still answers: a press on another entry selects it.
        rows = [x["id"] for x in walk(tree() or {}) if (x.get("id") or "").startswith("entry:")]
        answered = False
        if len(rows) >= 2:
            try:
                ins.call("act", id=rows[1], action="press")
                quiet(10, 1)
                answered = any(x.get("id") == rows[1] and "selected" in (x.get("states") or []) for x in walk(tree() or {}))
            except (OSError, InspectError, ValueError) as e:
                answered = str(e)
        check("reload.answers-after", answered is True, {"pressed": rows[1] if len(rows) > 1 else None, "selected": answered})
    finally:
        files.restore()
        p.terminate()
        try:
            p.wait(10)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, 9)
            p.wait()
        if failures:
            print("the canvas's log (last 60 lines):", flush=True)
            for l in open(log, errors="replace").read().splitlines()[-60:]:
                print("  " + l[:300], flush=True)
    print(f"{len(failures)} failed" if failures else "all passed", flush=True)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
