"""Trial only (T1111): one fault put into the hold. `told-late`: the held window is not laid out, so the
app is told its size once it is shown (as before T865). `shown-early`: the wait is 30 ms."""
import sys
p = "crates/backend-rune/src/first_content.rs"
s = open(p).read()
a, b = {
    "told-late": ("pub(crate) fn lay_out_held() {\n", "pub(crate) fn lay_out_held() {\n    if state().window != 0 {\n        return;\n    }\n"),
    "shown-early": ("LOADING_WAIT: Duration = Duration::from_millis(150)", "LOADING_WAIT: Duration = Duration::from_millis(30)"),
}[sys.argv[1]]
assert s.count(a) == 1
open(p, "w").write(s.replace(a, b))
