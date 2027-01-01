"""What is kept of a Cosmos page on image 43: pictures at 5, 20 and 60 s, the journal since the start, processes, the tree."""
import time
from pathlib import Path


def watch(p, out, tag, since, marks=(5, 20, 60)):
    from common import say
    began = time.monotonic()
    for mark in marks:
        time.sleep(max(0, mark - (time.monotonic() - began)))
        p.ui()
        p.shot(f"{tag}-{mark:02d}s")
        node = lambda i: (p.node(i, "Cosmos") or [0, 0, None])[2]
        say(tag, "at", mark, "s: tab", node("cosmos-tab"), "address", node("cosmos-address"), "stop", bool(p.node("cosmos-stop", "Cosmos")))
    root = lambda code: p.d.call("root", code, timeout=150)["out"]
    Path(out, f"{tag}-journal.txt").write_text(root(f"journalctl -o short-precise --since=@{since} --no-pager | grep -v probe.py | cut -c1-600 | tail -1500"))
    Path(out, f"{tag}-procs.txt").write_text(root(
        "ps -eo pid,ppid,user,etimes,stat,rss,args --no-headers | grep -E 'cosmos|Cosmos|kit-web|cef|zygote|bwrap|rouge-person' | grep -v grep | cut -c1-500; "
        "coredumpctl list --no-pager 2>&1 | tail -10"))
    Path(out, f"{tag}-tree.txt").write_text("\n".join(repr(n) for n in p.nodes("Cosmos")))
    say(tag, "engine and faults:", root(f"journalctl -o cat --since=@{since} --no-pager | grep -iE 'cosmos|web-engine|cef|denied|avc|seccomp|segfault|crash|dumped|exited|killed|ERROR' | grep -v probe.py | cut -c1-300 | tail -30"))
