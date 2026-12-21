#!/usr/bin/env bash
# T042, temporary (removed before landing): traces the scroll to the end that the Messages thread
# asks for, on the one entry whose first frame fails at the port. Run from kit/ in the container.
set -u
cd "$(dirname "$0")/.."
npm ci --no-audit --no-fund >/dev/null 2>&1
bash t042-port/use-fork.sh patched-2026-12-21 | tail -2
R=/src/build/t042-rune/crates/rune-runtime/src/runtime
python3 - "$R/scroll/bottom.rs" "$R/scroll/requests.rs" crates/backend-rune/src/host.rs "$R/motion/tracks/scrolling.rs" <<'PY'
import sys
b, r, h = sys.argv[1:4]
def ms(): return "std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() % 100000)"
s = open(b).read()
a = "        self.resolve_stale_virtuals_for_viewports(app, requests.iter().map(|(k, _)| k.as_str()));\n"
assert a in s
s = s.replace(a, f'        eprintln!("T042T {{}} bottom requests {{:?}} settled={{}}", {ms()}, requests, self.settled);\n' + a, 1)
a = "            let Some(i) = self.scroll_viewport(&key) else {\n                continue;\n            };\n"
assert a in s
s = s.replace(a, f'            let Some(i) = self.scroll_viewport(&key) else {{\n                eprintln!("T042T {{}} bottom: no viewport for {{}}", {ms()}, key);\n                continue;\n            }};\n', 1)
a = "            let Some(st) = self.scroll.scrolls.get_mut(&id) else {\n                continue;\n            };\n            let prev_disarmed"
assert a in s
s = s.replace(a, f'            let Some(st) = self.scroll.scrolls.get_mut(&id) else {{\n                eprintln!("T042T {{}} bottom: no scroll state for {{}}", {ms()}, key);\n                continue;\n            }};\n            eprintln!("T042T {{}} bottom: {{}} offset {{}} max {{}} view_h {{}}", {ms()}, key, st.offset, st.max, view_h);\n            let prev_disarmed', 1)
open(b, "w").write(s)
s = open(h).read()
a = "                kit_core::props::ScrollPlace::End => tx.scroll_to_bottom_instant(key),\n"
assert a in s
s = s.replace(a, f'                kit_core::props::ScrollPlace::End => {{ eprintln!("T042T {{}} backend Show End {{}}", {ms()}, key); tx.scroll_to_bottom_instant(key) }},\n', 1)
open(h, "w").write(s)
k = open(sys.argv[4]).read()
a = "                    let prev_max = st.max;\n                    st.max = overflow.max(0.0);\n"
assert a in k
k = k.replace(a, a + f'                    if keep_end && (st.max - prev_max).abs() > 1e-6 {{ eprintln!("T042T {{}} keep_end extent {{}} -> {{}} offset {{}} mode_rest {{}} direct {{}}", {ms()}, prev_max, st.max, st.offset, matches!(st.mode, ScrollMode::Rest(_)), was_direct); if prev_max > 1.0 && st.max > prev_max && st.max < 400.0 {{ static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3 {{ eprintln!("T042BT {{}}", std::backtrace::Backtrace::force_capture()); }} }} }}\n', 1)
open(sys.argv[4], "w").write(k)
s = open(b).read()
a = "        for _ in 0..3 {\n            if !self.virtual_window_changed() {\n                break;\n            }\n"
assert a in s
s = s.replace(a, f'        for _pass in 0..3 {{\n            let _ch = self.virtual_window_changed();\n            eprintln!("T042T {{}} bottom pass {{}} window changed {{}}", {ms()}, _pass, _ch);\n            if !_ch {{\n                break;\n            }}\n', 1)
a = "        let mut restored = Vec::with_capacity(targets.len());\n"
assert a in s
s = s.replace(a, f'        for t in &targets {{ if let Some(st) = self.scroll.scrolls.get(&t.id) {{ eprintln!("T042T {{}} bottom after passes: offset {{}} max {{}}", {ms()}, st.offset, st.max); }} }}\n' + a, 1)
open(b, "w").write(s)
print("traced")
PY
export CARGO_PROFILE_RELEASE_STRIP=none
crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { echo "addon build failed"; grep -E '^error' -A6 /tmp/addon.log | head -40; exit 1; }
eval "$(tests/lib/session.sh start 1)"
for i in 1; do
  timeout 300 python3 tests/conformance/first_frame.py "Prototypes/Desktop/" 2>&1 | grep -E '^(PASS|FAIL)|"entry"' | cut -c1-200
  echo "== trace $i"; grep -h 'T042T\|first-frame\|entry' tests/run/first-frame/canvas.log | grep T042T | grep -B2 -A12 'task-messages-thread' | head -40; grep -A80 'T042BT' tests/run/first-frame/canvas.log | grep -E 'T042BT|^ +[0-9]+: ' | grep -vE 'std::|core::|__libc|_start|tokio|node::|napi' | head -90
done
tests/lib/session.sh stop >/dev/null 2>&1
rm -f .cargo/config.toml; git checkout -q crates/backend-rune/src/host.rs
