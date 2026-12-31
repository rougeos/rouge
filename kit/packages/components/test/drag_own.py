#!/usr/bin/env python3
"""A program hears of its own drags (`onOfferStart`, `onOfferEnd`; T2903), under our compositor
with its test input: what each carries and how it ended, onto a panel of the desktop (which hands
the paths back on a socket, as a dock would), another program's window and a GTK 4 window
(DRAG_TOOLKITS, as drag_out.py). Then the order of the end and the panel's request, as it comes
and with the program or the panel held up.

After building test/app/dragOwn.tsx and dropSurface.tsx. Linux, in the shard's session:

    python3 packages/components/test/drag_own.py
"""
import glob, os, re, signal, statistics, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drag_out  # noqa: E402
from drag_out import DIST, ESCAPE, NOTHING, Desk, said, wait_for  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from kitapp import PAINTER_ENV, Inspect, find, inspect_path  # noqa: E402

ROUNDS = 8
HELD = 0.6  # seconds a process is stopped
LINE = re.compile(r"^own: (start|end|request) (.*) at (\d+)$", re.M)


def heard(app, since):
    """What the program's log says since: `(word, rest, ms)` in the order it processed them."""
    return [(word, rest, int(ms)) for word, rest, ms in LINE.findall(said(app, since))]


def drags(lines):
    """The starts and ends as `(word, rest without the number)`, and the numbers in order."""
    kept = [(word, *rest.split(" ", 1)) for word, rest, _ in lines if word != "request"]
    return [(word, what) for word, _, what in kept], [int(n) for _, n, _ in kept]


def run():
    work = tempfile.mkdtemp(prefix="drag-own-")
    os.chmod(work, 0o700)
    for name in ["dragged.txt", "v-thing", "w-thing", "v-mute", "g-a", "g-b", "l-a", "l-b"] + [f"t-{k}" for k in "abcdef"]:
        with open(os.path.join(work, name), "w") as f:
            f.write("dragged\n")
    os.environ["OWN_SOCK"] = os.path.join(work, "own.sock")
    inspect = Inspect(inspect_path(os.path.join(work, "bar.sock")))
    desk = None
    try:
        desk = Desk(work, os.path.join(DIST, "dropSurface.mjs"),
                    dict(PAINTER_ENV["cpu"], KIT_SHELL="1", KIT_INSPECT=inspect.path, DO_NOT_TRACK="1", OWN_SOCK=os.environ["OWN_SOCK"]))

        def node(id):
            try:
                return find(inspect.tree(), id)
            except Exception:  # not serving yet
                return None

        if not wait_for(lambda: node("bin"), 40, 0.2):
            raise RuntimeError("no panel")
        x, y, wide, high = node("bin")["bounds"]
        bin_at = (int(x + wide / 2), int(800 - 160 + y + high / 2))
        def another(size):
            """A second instance of the program, which serves no socket of its own."""
            socket = os.environ.pop("OWN_SOCK")
            try:
                return desk.app("dragOwn", size)
            finally:
                os.environ["OWN_SOCK"] = socket

        # The other one first and larger, so that the program's own window lies over its middle.
        other = another("900x600")
        source = desk.app("dragOwn", "360x640")
        app, window = source

        def one(row, to=bin_at, at_end=None, of=None):
            """A drag of `row` to `to`, ended by `at_end`; what the program heard of it."""
            mark = os.path.getsize(app.err_path)
            _, began = desk.begin(of or source, row)
            desk.move((to[0] - 1, to[1]))
            desk.move(to)
            time.sleep(0.6)
            (at_end or (lambda at: desk.button(at, "release")))(to)
            wait_for(lambda: any(word == "end" for word, _, _ in heard(app, mark)), 5)
            time.sleep(0.5)
            return began, heard(app, mark)

        def told(name, what, end, request, row, **how):
            began, lines = one(row, **how)
            said_, numbers = drags(lines)
            asked = [rest for word, rest, _ in lines if word == "request"]
            check(f"drag-own.{name}", began and said_ == [("start", what), ("end", end)] and len(set(numbers)) == 1
                  and asked == ([what] if request else []) and lines and lines[0][0] == "start", {"began": began, "heard": lines})
            return numbers[:1]

        numbers = []
        numbers += told("selected", "t-a,t-c", "dropped", True, "table-a")
        numbers += told("unselected", "t-b", "dropped", True, "table-b")
        numbers += told("grid", "g-a", "dropped", True, "grid-a")
        numbers += told("list", "l-b", "dropped", True, "files-b")
        numbers += told("view", "v-thing", "dropped", True, "thing")
        check("drag-own.numbers", len(numbers) == 5 and numbers == sorted(set(numbers)), {"numbers": numbers})

        def escape(at):
            desk.ok(cmd="test_key", code=ESCAPE)
            time.sleep(0.5)
            desk.button(at, "release")

        told("escape", "v-thing", "canceled", False, "thing", at_end=escape)
        told("nothing", "v-thing", "canceled", False, "thing", to=NOTHING)

        # A window of another program that takes nothing: refused.
        told("refused", "v-thing", "canceled", False, "thing", to=drag_out.aim(other[1], window))

        # A drag from that program, let go over ours, tells ours nothing.
        mark = os.path.getsize(app.err_path)
        _, began = desk.begin(other, "thing")
        over = (window["x"] + 6, window["y"] + window["height"] - 6)
        assert not drag_out.inside(over, other[1]), (over, window, other[1])
        desk.move(over)
        time.sleep(0.5)
        desk.button(over, "release")
        time.sleep(1)
        check("drag-own.another-program", began and heard(app, mark) == [], {"began": began, "heard": heard(app, mark)})
        other[0].stop()
        desk.apps.remove(other[0])
        desk.click(source, "thing")

        # The order of the program's end and the panel's request.
        def order(label, hold=lambda: None, of=None, holder=None):
            gaps, wrong = [], []
            for _ in range(ROUNDS):
                mark = os.path.getsize(holder.err_path if holder else app.err_path)
                log = holder or app
                _, began = desk.begin(of or source, "thing")
                desk.move((bin_at[0] - 1, bin_at[1]))
                desk.move(bin_at)
                time.sleep(0.6)
                release = hold()
                desk.button(bin_at, "release")
                if release:
                    time.sleep(HELD)
                    release()
                wait_for(lambda: {"end", "request"} <= {word for word, _, _ in heard(log, mark)}, 6)
                time.sleep(0.3)
                lines = heard(log, mark)
                words = [word for word, _, _ in lines]
                if sorted(words) != ["end", "request", "start"] or words[0] != "start" or " dropped" not in lines[words.index("end")][1]:
                    wrong.append(lines)
                    continue
                at = {word: ms for word, _, ms in lines}
                gaps.append((words.index("end") < words.index("request"), at["end"] - at["request"]))
            check(f"drag-own.order.{label}", began and not wrong and len(gaps) == ROUNDS, {"wrong": wrong[:2]})
            if gaps:
                print("ORDER %-12s end first %d of %d; end minus request, ms: least %d, median %d, most %d"
                      % (label, sum(first for first, _ in gaps), len(gaps), min(g for _, g in gaps),
                         statistics.median(g for _, g in gaps), max(g for _, g in gaps)), flush=True)

        def stopped(pid):
            def hold():
                os.kill(pid, signal.SIGSTOP)
                return lambda: os.kill(pid, signal.SIGCONT)
            return hold

        def pid_of(pattern):
            found = subprocess.run(["pgrep", "-f", pattern], capture_output=True, text=True).stdout.split()
            return [int(p) for p in found]

        order("as-it-comes")
        order("source-held", stopped(app.p.pid))
        panels = [p for p in pid_of("start --bundle .*dropSurface.mjs") if os.path.basename(os.readlink(f"/proc/{p}/exe")).startswith("node")]
        if not panels:
            raise RuntimeError("the panel's process was not found")
        order("panel-held", stopped(panels[-1]))

        # The row is far out of view when it is let go: its element is no longer built. The renderer
        # at today's pin then tells no end (patches/rune/proposed/drag-out-ends-with-its-element-gone),
        # and the next drag's beginning says it as canceled; with the patch it is told as dropped at
        # once. Then the same row again, dropped and canceled, each under its own number.
        def lines_of(since):
            return [(word, *rest.split(" ", 1)) for word, rest, _ in heard(app, since) if word != "request"]

        def far(of_row="table-f"):
            mark = os.path.getsize(app.err_path)
            one(of_row, at_end=lambda at: (time.sleep(1.5), desk.button(at, "release")))
            return mark, lines_of(mark)

        mark, first = far()
        is_open = len(first) == 1
        desk.click(source, "near")
        _, second = one("table-f")
        _, third = one("table-f", at_end=escape)
        now = lines_of(mark)
        n = [int(x[1]) for x in now if x[0] == "start"]
        ends = {int(x[1]): x[2] for x in now if x[0] == "end"}
        check("drag-own.row-out-of-view", first[0][0] == "start" and len(n) == 3 and n == sorted(set(n))
              and len([x for x in now if x[0] == "end"]) == 3
              and ends == {n[0]: "canceled" if is_open else "dropped", n[1]: "dropped", n[2]: "canceled"}
              and [x[0] for x in now] == ["start", "end", "start", "end", "start", "end"], {"heard": now})
        print("END of a row out of view: %s" % ("told at the next drag" if is_open else "told at once"), flush=True)
        # A drag from a node that does not listen closes it too, and is itself not told.
        desk.click(source, "far")
        mark, first = far()
        _, lines = one("mute")
        now = lines_of(mark)
        check("drag-own.closed-by-a-deaf-one", len(now) == 2 and now[0][0] == "start" and now[1][0] == "end"
              and now[1][1] == now[0][1] and now[1][2] == ("canceled" if len(first) == 1 else "dropped"), {"heard": now})

        app.stop()
        desk.apps.remove(app)
        source = desk.app("dragOwn", "360x640")
        app, window = source

        # Ends that the renderer cannot tell: the row goes, the table goes, the window closes.
        def gone(name, what, row):
            began, lines = one(row, to=NOTHING, at_end=lambda at: (time.sleep(1.5), seen.append(drags(heard(app, seen_from[0]))[0]), desk.button(at, "release")))
            said_, numbers = drags(lines)
            check(f"drag-own.{name}", began and said_ == [("start", what), ("end", "canceled")] and seen[-1] == said_,
                  {"began": began, "heard": lines, "before_release": seen[-1]})

        seen, seen_from = [], [0]
        seen_from[0] = os.path.getsize(app.err_path)
        gone("row-removed", "t-d", "table-d")
        seen_from[0] = os.path.getsize(app.err_path)
        gone("table-removed", "t-e", "table-e")
        before, mark = desk.windows(), os.path.getsize(app.err_path)
        desk.click(source, "open")
        try:
            second = desk.opened(before)
        except RuntimeError:
            print("--- the program's log\n" + "\n".join(line for line in said(app, mark).splitlines() if not line.startswith("["))[-3000:], flush=True)
            raise
        mark = os.path.getsize(app.err_path)
        at = (second["x"] + 30, second["y"] + 30)
        desk.move(at)
        desk.button(at, "press")
        for step in (6, 14, 24):
            desk.move((at[0] + step, at[1]))
            time.sleep(0.1)
        time.sleep(2)
        before_release = drags(heard(app, mark))[0]
        desk.button((at[0] + 24, at[1]), "release")
        time.sleep(0.5)
        check("drag-own.window-closed", before_release == [("start", "w-thing"), ("end", "canceled")] and len(desk.windows()) == len(before),
              {"heard": heard(app, mark), "second": second})

        # And the next drag is heard as any other.
        told("after", "v-thing", "dropped", True, "thing")

        # The program's own code held up, again and again.
        app.stop()
        desk.apps.remove(app)
        os.environ["BUSY_MS"] = "400"
        busy = desk.app("dragOwn", "360x640")
        os.environ.pop("BUSY_MS")
        order("code-held", of=busy, holder=busy[0])

        root = os.environ.get("DRAG_TOOLKITS")
        if root:
            gtk(desk, os.path.join(os.path.abspath(root), "root"))
        elif os.environ.get("GITHUB_ACTIONS"):
            check("drag-own.gtk", False, "no GTK (DRAG_TOOLKITS), and a run on GitHub must have it")
        else:
            print("UNJUDGED drag-own.gtk: SKIPPED, no GTK (DRAG_TOOLKITS)", flush=True)
    except Exception as error:  # noqa: BLE001: a step that got stuck is a failure of its own
        import traceback
        traceback.print_exc()
        check("drag-own.ran-to-its-end", False, f"{type(error).__name__}: {error}")
    finally:
        if desk:
            if failures and os.path.exists(desk.log_path):
                print("--- %s\n%s" % (desk.log_path, open(desk.log_path, errors="replace").read()[-3000:]), flush=True)
            desk.stop()


def gtk(desk, root):
    """The same on a GTK 4 window."""
    desk.close()
    lib = os.path.join(root, "usr/lib64")
    with open(os.path.join(root, "libdirs")) as f:
        more = f.read().split()
    out_path = os.path.join(desk.work, "gtk.txt")
    before = desk.windows()
    env = dict(os.environ, **desk.environment(), GDK_BACKEND="wayland", GSK_RENDERER="cairo", GTK_A11Y="none", NO_AT_BRIDGE="1",
               LD_LIBRARY_PATH=":".join([lib] + more), PYTHONPATH=":".join(glob.glob(os.path.join(root, "usr/lib*/python3*/site-packages"))),
               GI_TYPELIB_PATH=os.path.join(lib, "girepository-1.0"), XDG_DATA_DIRS=os.path.join(root, "usr/share") + ":/usr/share",
               GSETTINGS_SCHEMA_DIR=os.path.join(root, "usr/share/glib-2.0/schemas"), HOME=desk.work)
    with open(out_path, "w") as out:
        target = subprocess.Popen(["python3", os.path.join(HERE, "drag_target_gtk.py")], env=env, stdout=out, stderr=subprocess.STDOUT)
    try:
        taking = desk.opened(before)
        source = desk.app("dragOwn", "360x640")
        app = source[0]
        mark = os.path.getsize(app.err_path)
        began = desk.drag(source, "thing", drag_out.aim(taking, source[1]))
        wait_for(lambda: len(heard(app, mark)) >= 2 and "v-thing" in open(out_path).read(), 8)
        said_, _ = drags(heard(app, mark))
        check("drag-own.gtk", began and said_ == [("start", "v-thing"), ("end", "dropped")] and "v-thing" in open(out_path).read(),
              {"began": began, "heard": heard(app, mark), "gtk": open(out_path).read()[-300:]})
    finally:
        target.terminate()
        target.wait(10)
        desk.close()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(drag_out.KIT, "target", "compositor", "required")):
            check("drag-own.compositor", False, "no compositor, and this run must have one (arm64 in the workflow)")
        else:
            print("UNJUDGED drag-own: SKIPPED, no compositor (KIT_COMPOSITOR)", flush=True)
        return len(failures)
    run()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
