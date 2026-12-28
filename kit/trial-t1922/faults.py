"""A trial, never lands (T1922): each fault put into the source, the step run, its red lines read."""
import subprocess
import sys

TI = "src/text_input.rs"
# Name: what is replaced in which file, and a part of the line it is to turn red.
FAULTS = {
    "before-commit": ([(TI, "        if !is_commit {\n            return;\n        }\n", "")], "a field counts from its commit"),
    "password": ([(TI, " && !now.kind.is_secret", "")], "a field that becomes a password's"),
    "caret-not-cut": ([(TI, "cut(app_scale::rect_holding(caret, shape::sane_rect(w.geometry()).loc, k), shape::geometry(&w))",
                        "app_scale::rect_holding(caret, shape::sane_rect(w.geometry()).loc, k)")], "a caret outside the window"),
    "goes-unseen": ([("src/state.rs", "        self.text_moves();\n", "        if focused.is_some() {\n            self.text_moves();\n        }\n")], "as the screen locks"),
    "comes-unseen": ([("src/state.rs", "        self.text_moves();\n", "        if focused.is_none() {\n            self.text_moves();\n        }\n")], "another window of the app"),
    "counts-asked-only": ([(TI, "        if is_commit {\n", "        if is_commit && self.is_asked {\n")], "its commits were counted"),
    "zero-byte": ([(TI, " && !t.contains('\\0')", "")], "Traceback|what the protocol can't carry"),
    "later-untold": ([(TI, "            input.enter(surface);\n        }\n    }\n}\n\nimpl Dispatch2<ZwpTextInputV3", "        }\n    }\n}\n\nimpl Dispatch2<ZwpTextInputV3")],
                     "one that it makes while it has the keyboard"),
    "no-bound": ([(TI, "PER_CLIENT: usize = 32", "PER_CLIENT: usize = 64")], "text inputs of an app"),
    "keeps-text": ([(TI, "    sent: Sent,\n    field: Option<Kept>,", "    sent: Sent,\n    heap: Vec<String>,\n    field: Option<Kept>,"),
                    (TI, "            _ => {}\n        }\n        if !is_commit", "            input::Request::SetSurroundingText { text, .. } => self.heap.push(text),\n            _ => {}\n        }\n        if !is_commit")],
                   "never committed (20 MB)"),
}


def run(step):
    r = subprocess.run([sys.executable, "-I", "test/headless-check.py", "--renderer", "pixman", "--only", step, "--target", "target/checked"],
                       capture_output=True, text=True)
    lines = (r.stdout + r.stderr).splitlines()
    return r.returncode, [l for l in lines if l.startswith("PASS pixman")], [l for l in lines if l.startswith(("FAIL ", "Traceback"))], lines


step, names = sys.argv[1], sys.argv[2:]
code, passed, failed, lines = run(step)
print(f"== clean: exit {code}, {len(passed)} passed, {len(failed)} failed", flush=True)
if code or not passed:
    print("\n".join(lines[-40:]))
    sys.exit("BROKEN: red with the clean build")
seen = 0
for name in names:
    edits, line = FAULTS[name]
    before = {}
    for path, old, new in edits:
        text = open(path).read()
        before.setdefault(path, text)
        assert text.count(old) == 1, (name, path, text.count(old))
        open(path, "w").write(text.replace(old, new))
    try:
        b = subprocess.run(["cargo", "build", "--locked", "--profile", "checked", "--features", "test-hooks", "--bins"], capture_output=True, text=True)
        if b.returncode:
            print(f"== {name}: DOES NOT BUILD\n{b.stderr[-1500:]}", flush=True)
            continue
        code, passed, failed, lines = run(step)
        hit = [l for l in failed if any(p in l for p in line.split("|"))]
        seen += bool(hit)
        print(f"== {name}: exit {code}, {'SEEN' if hit else 'NOT SEEN'}: {len(failed)} red", flush=True)
        print("\n".join("   " + l[:400] for l in failed), flush=True)
    finally:
        for path, text in before.items():
            open(path, "w").write(text)
print(f"== faults: {seen} of {len(names)} seen")
sys.exit(seen != len(names))
