"""A trial, never lands (T1922): each fault put into the source, the step run, its red lines read."""
import subprocess
import sys

TI, TY = "src/text_input.rs", "src/typing.rs"
# Name: what is replaced in which file, and a part of the line it is to turn red.
FAULTS = {
    "r1": ([(TY, "field.filter(|f| self.typing_field() == Some(*f))", "self.typing_field()")], "a password's field for a moment"),
    "r13": ([(TY, "field.filter(|f| self.typing_field() == Some(*f))", "field.and(self.typing_field())")], "nor is what was typed in the field before"),
    "r2": ([(TI, "if was.is_secret != field.kind.is_secret {", "if false && was.is_secret != field.kind.is_secret {")], "a word does not go on after it"),
    "r3": ([(TY, "is_put && (is_taken || letter.is_some())", "is_taken || (is_put && letter.is_some())")], "the app's after all"),
    "r4": ([(TY, " && !(held.ctrl || held.alt || held.logo)", "")], "is not repeated under Control"),
    "r5": ([(TY, "since.elapsed() > ANSWERS_WITHIN", "since.elapsed() > ENDED_AFTER * 9")], "takes 240 ms for each key"),
    "r6": ([(TY, "self.typing.lates == LATES", "self.typing.lates == 99 * LATES")], "third late answer in a row"),
    "r7": ([(TY, "Waiting::Button(..) | Waiting::Pointer(..)", "Waiting::Button(..)")], "a move behind one that still waits"),
    "r8": ([("src/lock.rs", "            self.typing_settles();\n", "")], "as the screen locks, what was typed"),
    "r9": ([("src/lock.rs", " && !self.typing.is_going_on", "")], "before the key that locks and three behind it"),
    "r12": ([("src/lock.rs", " && self.lock.stage.after(event).is_shut()", "")], "a word begun while the lock still goes away"),
    "r10": ([(TY, "if !answer.is_sound() {", "if false && !answer.is_sound() {")], "the key goes on (mark)"),
    "r11": ([(TY, "text.len() + char::MAX.len_utf8() <= TEXT_MAX", "text.len() <= TEXT_MAX")], "the key goes on (long)"),
}


def run(step):
    r = subprocess.run([sys.executable, "-I", "test/headless-check.py", "--renderer", "pixman", "--only", step, "--target", "target/checked"],
                       capture_output=True, text=True)
    lines = (r.stdout + r.stderr).splitlines()
    return r.returncode, [l for l in lines if l.startswith("PASS pixman")], [l for l in lines if l.startswith(("FAIL ", "Traceback"))], lines


step, names = sys.argv[1], sys.argv[2:] or list(FAULTS)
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
