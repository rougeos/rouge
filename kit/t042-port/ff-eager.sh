#!/usr/bin/env bash
# T042, temporary (removed before landing): first-frame on the desktop entries, four times with a
# following template list mounted in one pass (VirtualFill::Eager). Run from kit/ in the container.
set -u
cd "$(dirname "$0")/.."
npm ci --no-audit --no-fund >/dev/null 2>&1
python3 - <<'PY'
p = "crates/backend-rune/src/template.rs"
s = open(p).read()
a = "        .virtual_rows_version(ver);\n"
assert s.count(a) == 1
s = s.replace(a, a + "    let rows = if follow { rows.virtual_fill(rune::VirtualFill::Eager) } else { rows };\n")
open(p, "w").write(s)
print("eager for following lists")
PY
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; grep -E '^error' -A8 /tmp/addon.log | head -40; exit 1; }
eval "$(tests/lib/session.sh start 1)"
for i in 1 2 3 4; do
  timeout 300 python3 tests/conformance/first_frame.py "Prototypes/Desktop/" 2>&1 | grep -E '^(PASS|FAIL)|"entry"' | cut -c1-200
done
tests/lib/session.sh stop >/dev/null 2>&1
git checkout -q crates/backend-rune/src/template.rs
