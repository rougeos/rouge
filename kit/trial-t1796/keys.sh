#!/usr/bin/env bash
# Trial (T1796), from kit/: the compositor reads keyboard.json, at its start and as it changes.
# $1: the compositor's program.
set -uo pipefail
bin=$1; d=$(mktemp -d); mkdir -m 700 "$d/run" "$d/keys"; log=$d/log
echo '{"shortcutKey":"control"}' > "$d/keys/keyboard.json"
RUST_LOG=info XDG_RUNTIME_DIR=$d/run ROUGE_SHORTCUT_KEY_FOLDER=$d/keys "$bin" --headless --size 200x200 --scale 1 --renderer pixman --socket sk --no-shell-folders > "$log" 2>&1 &
pid=$!
failed=0
# $1: how many lines that say so there must come to be; $2: the key; $3: the step.
said() {
  for _ in $(seq 200); do [ "$(grep -c "the key for shortcuts: $2" "$log")" -ge "$1" ] && break; sleep 0.05; done
  if [ "$(grep -c "the key for shortcuts: $2" "$log")" -eq "$1" ]; then echo "PASS $3"; else echo "FAIL $3"; failed=$((failed+1)); fi
}
said 1 Control keys.read-at-start
rm "$d/keys/keyboard.json"; said 1 Command keys.deleted-is-command
echo '{"shortcutKey":"control"}' > "$d/keys/new"; mv "$d/keys/new" "$d/keys/keyboard.json"; said 2 Control keys.a-new-file-is-read
echo '{' > "$d/keys/keyboard.json"; echo '{"shortcutKey":"command"}' > "$d/keys/keyboard.json"; said 2 Command keys.a-change-in-place-is-read
kill -0 $pid && echo "PASS keys.still-running" || { echo "FAIL keys.still-running"; failed=$((failed+1)); tail -20 "$log"; }
kill $pid; wait $pid 2>/dev/null
rm -r "$d"
echo "keys: $failed failed"
