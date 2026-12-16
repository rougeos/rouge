#!/usr/bin/env bash
# Run inside the Linux machine: sets up the Rune demo (the kit-rune proof's app, desktop/kit-spike-rune/app
# on branch spike/kit-rune, copied from the machine's build of it) with the styled! rewrite, and
# builds it. The originals stay; DEMO_STYLED=1 switches the task row and the button to styled!.
#   dev/rust-setup.sh [SRC_APP] [WORK]
#     SRC_APP  the kit-rune demo workspace (default ~/rune-spike/app)
#     WORK     where to put the copy (default ~/tiwi-spike/rust)
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
src=${1:-$HOME/rune-spike/app}
work=${2:-$HOME/tiwi-spike/rust}
rune_root=$(cd "$src/../rune" && pwd)
mkdir -p "$work"
rsync -a --exclude target "$src/" "$work/app/"
app=$work/app
# Rune by absolute path, so the copied build cache of the original stays valid.
sed -i "s#\"\.\./rune/#\"$rune_root/#g" "$app/Cargo.toml"
# The adapter crate lives in the demo workspace (it uses the workspace's `rune`).
rm -rf "$app/tw-rune" && cp -r "$here/rust/tw-rune" "$app/tw-rune"
sed -i "s#path = \"\.\./tw-style\"#path = \"$here/rust/tw-style\"#" "$app/tw-rune/Cargo.toml"
grep -q '"tw-rune"' "$app/Cargo.toml" || sed -i 's/^members = \[/members = ["tw-rune", /' "$app/Cargo.toml"
grep -q '^tw-rune' "$app/demo/Cargo.toml" || cat >>"$app/demo/Cargo.toml" <<EOF
tw-rune = { path = "../tw-rune" }
tw-style = { path = "$here/rust/tw-style" }
EOF
cp "$here/rust/demo/styled.rs" "$app/demo/src/styled.rs"
cp "$here/rust/demo/tailwind.css" "$app/demo/tailwind.css"
# Three small hooks in the originals (idempotent).
python3 - "$app/demo/src" <<'EOF'
import sys, re
d = sys.argv[1]
m = open(f"{d}/main.rs").read()
if "mod styled;" not in m:
    m = m.replace("mod visual;", "mod visual;\nmod styled;", 1)
    m = m.replace("    s.views.set(s.views.get() + 1);", "    s.views.set(s.views.get() + 1);\n    styled::set_dark(cx.system_dark());", 1)
    m = m.replace("pub fn button(key: impl Into<String>, label: &str, t: Theme) -> El {\n",
                  "pub fn button(key: impl Into<String>, label: &str, t: Theme) -> El {\n    if styled::on() { return styled::button(key, label, styled::dark()) }\n", 1)
    open(f"{d}/main.rs", "w").write(m)
t = open(f"{d}/tasks.rs").read()
if "styled::on()" not in t:
    t = t.replace("fn task_row(task: &Rc<Task>, selected: bool, t: Theme, dark: bool) -> El {\n",
                  "fn task_row(task: &Rc<Task>, selected: bool, t: Theme, dark: bool) -> El {\n    if crate::styled::on() { return crate::styled::task_row(task, selected, dark) }\n", 1)
    open(f"{d}/tasks.rs", "w").write(t)
EOF
cd "$app"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$work/target} CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
if [ "${BUILD:-1}" = 1 ]; then
  timeout 3600 nice cargo build --release -p rune-demo 2>&1 | grep -E "^(error|warning: unused)|-->|^\s+\||Finished" | head -60
fi
