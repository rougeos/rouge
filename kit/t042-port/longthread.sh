#!/usr/bin/env bash
# T042, temporary: longthread.py with the long conversation at 10,000 messages; `eager` asks for a
# following template list mounted in one pass. Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
npm ci --no-audit --no-fund >/dev/null 2>&1
sed -i 's/^export const LONG_COUNT = .*/export const LONG_COUNT = 10000;/' apps/prototypes/messages/fixture.ts
grep -n 'LONG_COUNT =' apps/prototypes/messages/fixture.ts
if [ "${1:-}" = eager ]; then
python3 - <<'PY'
p = "crates/backend-rune/src/template.rs"
s = open(p).read()
a = "        .virtual_rows_version(ver);\n"
assert s.count(a) == 1
s = s.replace(a, a + "    let rows = if follow { rows.virtual_fill(rune::VirtualFill::Eager) } else { rows };\n")
open(p, "w").write(s)
print("eager for following lists")
PY
fi
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; grep -E '^error' -A8 /tmp/addon.log | head -40; exit 1; }
(cd apps/prototypes/test/app && timeout 300 node ../../../../packages/cli/node/cli.mjs build --entry messages.tsx --css app.css --out dist/messages.mjs >/dev/null 2>&1 || echo "app build failed")
eval "$(tests/lib/session.sh start 1)"
timeout 600 python3 t042-port/longthread.py 2>&1 | grep -E '^LONGTHREAD|Error|error' | cut -c1-400
tests/lib/session.sh stop >/dev/null 2>&1
git checkout -q crates/backend-rune/src/template.rs apps/prototypes/messages/fixture.ts
