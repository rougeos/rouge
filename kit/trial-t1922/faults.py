"""A trial, never lands (T1922): each fault put into the source, the step run, its red lines read."""
import subprocess
import sys

TI, TY = "src/text_input.rs", "src/typing.rs"
# Name: what is replaced in which file, and a part of the line it is to turn red.
FAULTS = {
    "any-field": ([(TY, "field.filter(|f| self.typing_field() == Some(*f))", "field.and(self.typing_field())")], "a password's field for a moment"),
    "same-field": ([(TI, "if was.is_secret != field.kind.is_secret {", "if false && was.is_secret != field.kind.is_secret {")], "a word does not go on after it"),
    "taken-key-lost": ([(TY, "is_put && (is_taken || letter.is_some())", "is_taken || (is_put && letter.is_some())")], "the app's after all"),
    "repeat-under-control": ([(TY, " && !(held.ctrl || held.alt || held.logo)", "")], "is not repeated under Control"),
    "asked-however-late": ([(TY, "since.elapsed() > ANSWERS_WITHIN", "since.elapsed() > ENDED_AFTER * 9")], "takes 240 ms for each key"),
    "late-for-ever": ([(TY, "self.typing.lates == LATES", "self.typing.lates == 99 * LATES")], "third late answer in a row"),
    "move-overtakes": ([(TY, "Waiting::Button(..) | Waiting::Pointer(..)", "Waiting::Button(..)")], "a move behind one that still waits"),
    "lock-overtakes": ([("src/lock.rs", "            self.typing_settles();\n", "")], "as the screen locks, what was typed"),
    "lock-lets-by": ([("src/lock.rs", " && !self.typing.is_going_on", "")], "before the key that locks and three behind it"),
    "unsound-used": ([(TY, "if !answer.is_sound() {", "if false && !answer.is_sound() {")], "the key goes on (mark)"),
    "no-room": ([(TY, "text.len() + char::MAX.len_utf8() <= TEXT_MAX", "text.len() <= TEXT_MAX")], "the key goes on (long)"),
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
