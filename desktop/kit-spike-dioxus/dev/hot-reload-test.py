#!/usr/bin/env python3
"""Hot-reload measurement on the tasks screen.

Run while `dx serve` (template hot reload, or `--hotpatch`) is running the demo
in the headless session with ROUGE_AGENT_SOCKET set. For each edit kind it:

  1. types a draft into the "New task" field (component-local state),
  2. edits a source file and records the time,
  3. polls the app's semantic tree until the edit is visible,
  4. checks whether the draft survived,
  5. reverts the edit and times that too.

  dev/hot-reload-test.py [--repeat N] [--only NAME[,NAME]] [--timeout SECS]

Prints one line per measurement and a summary. Source files are restored even
when a case fails.
"""
import argparse
import json
import os
import socket
import sys
import time

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOCK = os.environ.get("ROUGE_AGENT_SOCKET", "/tmp/dx-session/agent.sock")
TASKS = os.path.join(HERE, "crates/demo/src/tasks.rs")
CSS = os.path.join(HERE, "crates/demo/src/style.css")
LIVEDB = os.path.join(HERE, "crates/livedb/src/lib.rs")
DRAFT = "keep me"


def request(obj, timeout=2.0):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(SOCK)
    s.sendall((json.dumps(obj) + "\n").encode())
    buf = b""
    while not buf.endswith(b"\n"):
        chunk = s.recv(1 << 20)
        if not chunk:
            break
        buf += chunk
    s.close()
    return json.loads(buf)


def nodes():
    """All nodes with an author id, by id. Raises if the app is not reachable."""
    out = {}

    def walk(ns):
        for n in ns:
            if "id" in n:
                out[n["id"]] = n
            walk(n.get("children", []))

    walk(request({"cmd": "tree"})["tree"])
    return out


def try_nodes():
    try:
        return nodes()
    except (OSError, ValueError, KeyError):
        return None


def wait_until(pred, timeout):
    t0 = time.monotonic()
    while time.monotonic() - t0 < timeout:
        ns = try_nodes()
        if ns is not None:
            try:
                if pred(ns):
                    return time.monotonic() - t0, ns
            except (KeyError, IndexError, TypeError):
                pass
        time.sleep(0.05)
    return None, try_nodes()


def edit(path, old, new):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    if text.count(old) != 1:
        raise SystemExit(f"{os.path.basename(path)}: expected exactly one {old!r}")
    with open(path, "w", encoding="utf-8") as f:
        f.write(text.replace(old, new))


def name(ns, i):
    return ns[i].get("name", "")


def summary_y(ns):
    return ns["task-summary"]["bounds"][1]


def heading_x(ns):
    return ns["tasks-heading"]["bounds"][0]


def task_ids(ns):
    return sorted(int(k.split("-")[1]) for k in ns if k.startswith("task-") and k.endswith("-select"))


def make_cases(base):
    """base: the tree before any edit, for relative checks."""
    hx, sy = heading_x(base), summary_y(base)
    a, b = task_ids(base)[:2]
    title_a = name(base, f"task-{a}-select")

    def probe(ns):
        # Select B, then tick A's checkbox. With the edited handler, ticking
        # also selects A; the detail pane's title field shows which is selected.
        request({"cmd": "click", "id": f"task-{b}-select"})
        request({"cmd": "click", "id": f"task-{a}-done"})
        time.sleep(0.15)
        ns = try_nodes()
        return ns is not None and ns.get("detail-title", {}).get("value") == title_a

    def probe_undo(ns):
        return not probe(ns)

    return [
        # 1. Styling and layout.
        dict(name="rsx-text", kind="1 style/layout: literal text in rsx!", file=TASKS,
             old='"Tasks" }', new='"Tasks (edited)" }',
             check=lambda ns: name(ns, "tasks-heading") == "Tasks (edited)",
             undo=lambda ns: name(ns, "tasks-heading") == "Tasks"),
        dict(name="rsx-style", kind="1 style/layout: inline style attribute in rsx!", file=TASKS,
             old='style: "margin-left: 0px"', new='style: "margin-left: 40px"',
             check=lambda ns: abs(heading_x(ns) - (hx + 40)) < 1,
             undo=lambda ns: abs(heading_x(ns) - hx) < 1),
        dict(name="css-file", kind="1 style/layout: style.css (include_str!)", file=CSS,
             old="#task-summary { margin-top: 0px; }", new="#task-summary { margin-top: 30px; }",
             check=lambda ns: abs(summary_y(ns) - (sy + 30)) < 1,
             undo=lambda ns: abs(summary_y(ns) - sy) < 1),
        # 2. Logic inside an event handler: ticking a task also selects it.
        dict(name="handler", kind="2 logic in an event handler", file=TASKS,
             old="move |_| model::set_done(&db, id, !done)",
             new="move |_| { model::set_done(&db, id, !done); model::select_task(&db, Some(id)) }",
             probe=True, check=probe, undo=probe_undo),
        # 3. The shape of a component's state: a new signal in NewTask, shown in the button.
        dict(name="state-shape", kind="3 new state in a component", file=TASKS,
             old='let mut draft = use_signal(String::new);',
             new='let mut draft = use_signal(String::new);\n    let shape = use_signal(|| 7u32);',
             extra=('"Add" }', '"Add {shape}" }'),
             check=lambda ns: name(ns, "add-task-button") == "Add 7",
             undo=lambda ns: name(ns, "add-task-button") == "Add"),
        # Cross-crate: a change in the livedb workspace crate.
        dict(name="cross-crate", kind="cross-crate: livedb::use_count", file=LIVEDB,
             old="use_live(query.map(Query::count)).unwrap_or(0)",
             new="use_live(query.map(Query::count)).unwrap_or(0) + 1000",
             check=lambda ns: name(ns, "task-summary").split()[0].isdigit()
             and int(name(ns, "task-summary").split()[0]) >= 1000,
             undo=lambda ns: int(name(ns, "task-summary").split()[0]) < 1000),
    ]


def set_draft():
    request({"cmd": "set_value", "id": "new-task-input", "value": DRAFT})


def draft_kept_later():
    """Whether the draft survived, read 1 s after the change appeared (the
    frame that shows a change can precede the input being refilled)."""
    time.sleep(1.0)
    return draft_kept(try_nodes())


def draft_kept(ns):
    return ns is not None and ns.get("new-task-input", {}).get("value") == DRAFT


def apply(case, forward):
    a, b = (case["old"], case["new"]) if forward else (case["new"], case["old"])
    edit(case["file"], a, b)
    if "extra" in case:
        x, y = case["extra"] if forward else case["extra"][::-1]
        edit(case["file"], x, y)


def run_case(case, timeout):
    results = []
    for forward in (True, False):
        set_draft()
        time.sleep(0.3)
        t_edit = time.monotonic()
        apply(case, forward)
        pred = case["check"] if forward else case["undo"]
        if case.get("probe") and not forward:
            # "Old behaviour" is indistinguishable from "not reloaded yet", so the
            # revert of a handler edit cannot be timed; give it time to land.
            time.sleep(15)
            ns = try_nodes()
            print(f"  {case['name']:12} revert (not timed)  draft kept: {draft_kept(ns)}", flush=True)
            continue
        if case.get("probe"):
            # The edit is only visible when the handler runs: probe every 0.5 s.
            # Resolution is therefore about half a second.
            elapsed, ns = None, None
            while time.monotonic() - t_edit < timeout:
                ns = try_nodes()
                if ns is not None:
                    try:
                        if pred(ns):
                            elapsed = time.monotonic() - t_edit
                            break
                    except (OSError, ValueError, KeyError):
                        pass
                time.sleep(0.5)
            ns = try_nodes()
            kept = draft_kept_later()
        else:
            elapsed, ns = wait_until(pred, timeout)
            elapsed = None if elapsed is None else time.monotonic() - t_edit
            kept = draft_kept_later()
        results.append((forward, elapsed, kept))
        label = "edit  " if forward else "revert"
        shown = "TIMEOUT" if elapsed is None else f"{elapsed:6.2f} s"
        print(f"  {case['name']:12} {label} {shown}  draft kept: {kept}", flush=True)
        if elapsed is None and forward:
            apply(case, False)
            results.append((False, None, None))
            print(f"  {case['name']:12} reverted after timeout", flush=True)
            wait_until(case["undo"], timeout)
            break
        time.sleep(1.0)
    return results


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--only", default="")
    ap.add_argument("--timeout", type=float, default=300)
    args = ap.parse_args()

    base = nodes()
    if "tasks-heading" not in base:
        request({"cmd": "click", "id": "tab-tasks"})
        time.sleep(0.5)
        base = nodes()
    cases = make_cases(base)
    if args.only:
        wanted = args.only.split(",")
        cases = [c for c in cases if c["name"] in wanted]
    for i in range(args.repeat):
        print(f"round {i + 1}", flush=True)
        for case in cases:
            print(f"- {case['kind']}", flush=True)
            run_case(case, args.timeout)


if __name__ == "__main__":
    sys.exit(main())
