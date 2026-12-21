#!/usr/bin/env bash
# T042, temporary (removed before landing): first-frame on the desktop entries, four times with
# the scroll to the end's virtual passes committed at once (Commit::Instant) instead of animated.
# Run from kit/ in the workflow's container.
set -u
cd "$(dirname "$0")/.."
npm ci --no-audit --no-fund >/dev/null 2>&1
bash t042-port/use-fork.sh patched-2026-12-21 | tail -2
f=/src/build/t042-rune/crates/rune-runtime/src/runtime/scroll/bottom.rs
python3 - "$f" <<'PY'
import sys
p = sys.argv[1]
s = open(p).read()
i = s.index("pub fn scroll_to_bottom(")
j = s.index("/// `Tx::scroll_page`", i)
body = s[i:j]
n = body.count("self.commit_virtual_scroll(app, &Tx::default());")
assert n == 2, n
body = body.replace("self.commit_virtual_scroll(app, &Tx::default());", "self.commit_virtual_scroll(app, &Tx { commit: Commit::Instant, ..Tx::default() });")
open(p, "w").write(s[:i] + body + s[j:])
print("instant passes:", n)
PY
grep -n 'use .*Commit\|Commit::Instant' /src/build/t042-rune/crates/rune-runtime/src/runtime/scroll/requests.rs | head -3
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; grep -E '^error' -A8 /tmp/addon.log | head -40; rm -f .cargo/config.toml; exit 1; }
eval "$(tests/lib/session.sh start 1)"
for i in 1 2 3 4; do
  timeout 300 python3 tests/conformance/first_frame.py "Prototypes/Desktop/" 2>&1 | grep -E '^(PASS|FAIL)|"entry"' | cut -c1-200
done
tests/lib/session.sh stop >/dev/null 2>&1
rm -f .cargo/config.toml
