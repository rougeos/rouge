#!/usr/bin/env bash
# Hot-reload measurement on the Tasks screen: three kinds of edit, time from saving the file
# to seeing the change through the accessibility tree, and whether in-memory state survived.
#
#   MODE=hotpatch  the app runs under `dx serve --hot-patch` (subsecond); edits are patched in.
#   MODE=restart   the app runs under plain `dx serve`: every Rust edit is an incremental
#                  rebuild and a restart of the app (the baseline).
#
# Run inside the test session. The source file is restored at the end.
set -uo pipefail
MODE=${MODE:-hotpatch}
SRC=src/bin/kit-demo.rs
K=./target/release/kitctl
LOG=/tmp/kit-hot.log
cp "$SRC" /tmp/kit-demo.rs.orig
trap 'cp /tmp/kit-demo.rs.orig "$SRC"' EXIT
now() { date +%s.%N; }
tree() { $K tree 2>/dev/null; }
field() { tree | jq -r --arg id "$1" ".. | objects | select(.id? == \$id) | $2" 2>/dev/null; }
edit() { python3 - "$SRC" "$1" "$2" <<'PY'
import sys
p, old, new = sys.argv[1:]
s = open(p).read()
assert old in s, old
open(p, 'w').write(s.replace(old, new, 1))
PY
}
start_app() {
  pkill -x dx; pkill -x kit-demo; pkill -f "linux/app/kit-demo"; sleep 1
  local flags=""
  [ "$MODE" = hotpatch ] && flags="--hot-patch"
  (KIT_NO_ATSPI=1 setsid dx serve $flags --bin kit-demo --features hotpatch --platform linux \
     --interactive false > "$LOG" 2>&1 < /dev/null &)
  until $K ids >/dev/null 2>&1; do sleep 0.5; done
  sleep 2
}
restart_if_needed() { :; }
set_state() {
  $K click tab-tasks >/dev/null; sleep 0.3
  $K set new-task "unsaved text in new-task" >/dev/null
  $K click task-2-select >/dev/null; sleep 0.2
  $K set task-title-editor "draft not yet saved" >/dev/null
}
check_state() {
  # new-task text lives only in memory (AppState.new_title). The editor draft is in memory
  # too, but it is saved to the database after 400 ms, so a restart can bring it back.
  local a; a=$(field new-task .value)
  if [ "$a" = "unsaved text in new-task" ]; then echo "in-memory state kept"
  else echo "in-memory state lost (new-task now \"$a\")"; fi
}
wait_for() { # timeout-seconds jq-condition-command...
  local deadline=$(( $(date +%s) + $1 )); shift
  until "$@"; do [ "$(date +%s)" -ge $deadline ] && return 1; sleep 0.05; done
}

start_app
echo "mode=$MODE"
# The debounced saver would save the draft after 400 ms: stop it by re-setting the draft
# right before each edit (the check reads the editor field, which only holds local state).

# 1. Style/layout: root padding 16 -> 40 (tab buttons move right).
set_state
t0=$(now); edit '.padding(16.px());
    state.db.end_render();' '.padding(40.px());
    state.db.end_render();'
restart_if_needed
pad_ok() { [ "$(field tab-widgets '.bounds[0]')" = "40" ]; }
if wait_for 300 pad_ok; then t1=$(now); echo "style/layout edit: $(echo "$t1 - $t0" | awk '{print $1-$3}' ) s, $(check_state)"; else echo "style/layout edit: not visible after 300 s"; fi

# 2. Logic inside an event handler: add_task prefixes the title.
set_state
t0=$(now); edit 'fn add_task(&mut self) {' 'fn add_task(&mut self) {
        self.new_title = format!("[hot] {}", self.new_title);'
restart_if_needed
st=$(check_state)
probe() { $K set new-task probe >/dev/null; $K click add-task >/dev/null
  tree | jq -e '[.. | objects | select((.id? // "") | test("^task-[0-9]+-done$")) | .name] | any(startswith("[hot]"))' >/dev/null; }
if wait_for 300 probe; then t1=$(now); echo "handler logic edit: $(awk -v a=$t0 -v b=$t1 'BEGIN{print b-a}') s (probe resolution ~0.3 s), $st"; else echo "handler logic edit: not visible after 300 s"; fi

# 3. Shape of state: a new field in AppState, shown in a label.
set_state
t0=$(now)
edit '    draft: Option<Draft>,
}' '    draft: Option<Draft>,
    hot_note: String,
}'
edit '        draft: None,
    };' '        draft: None,
        hot_note: "new state field".into(),
    };'
edit 'label(format!("Clicked {} times", state.count))' 'label(format!("Clicked {} times {}", state.count, state.hot_note))'
edit '.padding(40.px());
    state.db.end_render();' '.padding(41.px());
    state.db.end_render();'
restart_if_needed
pad41() { [ "$(field tab-widgets '.bounds[0]')" = "41" ]; }
if wait_for 300 pad41; then t1=$(now); echo "state-shape edit: $(awk -v a=$t0 -v b=$t1 'BEGIN{print b-a}') s, $(check_state)"; else echo "state-shape edit: not visible after 300 s"; fi
pgrep -f "linux/app/kit-demo" >/dev/null && echo "app still running" || echo "app NOT running"
grep -E "hot patch applied|panic|error|Error|full rebuild|Rebuild|patch" "$LOG" | tail -20
