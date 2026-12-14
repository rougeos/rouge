#!/usr/bin/env bash
# Hot update timings for the TSX demo on the GTK dev host (`nsh run --target linux`), output scale 1.
#
# The desktop dev hosts do not apply a build as it comes: they show an "Update ready · Reload" pill
# and apply it on a click or Ctrl+R. So each run measures, by polling screenshots of a region until
# its pixels change:
#   save -> pill: from just before the file is written until the pill shows;
#   Ctrl+R -> screen: from the real Ctrl+R key press until the edited region changes;
# then reads the state back (`nsh test --attach`, read-only query). For each kind of edit, three runs:
# set state through real input (top-level count, component-local count, a text field), save the
# edit, wait for the pill, press Ctrl+R, read the state, revert the edit (applied the same way).
# Inside the machine, after `source env.sh`, with `nsh run --target linux` in ~/nsh/apps/demots on
# the Basics tab.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
I=$here/input.sh
app=~/nsh/apps/demots
f=$app/src/basics.tsx
out=${1:-$here/results/hotreload.jsonl}
pill="540,5 200x35"
q() { (cd "$app" && echo 'console.log("STATE " + JSON.stringify(app.texts().slice(6, 12)))' | timeout 30 nsh test --attach 2>&1 | sed -n 's/^STATE //p'); }
now() { date +%s%N; }
wait_change() { # region hash0 -> prints the time of the first changed capture, or nothing
  local tries=0
  while [ $tries -lt 300 ]; do
    if [ "$(grim -g "$1" - | md5sum)" != "$2" ]; then now; return; fi
    tries=$((tries + 1))
  done
}
apply() { # sed expression, target region -> "save_to_pill_ms ctrlr_to_screen_ms"
  local p0 r0 t0 t1 t2 t3
  p0=$(grim -g "$pill" - | md5sum); r0=$(grim -g "$2" - | md5sum)
  t0=$(now); sed -i "$1" "$f"
  t1=$(wait_change "$pill" "$p0")
  sleep 0.2
  t2=$(now); printf 'key ctrl+r\n' >"$BENCH_STATE/vptr.fifo"
  t3=$(wait_change "$2" "$r0")
  echo "$([ -n "$t1" ] && echo $(( (t1 - t0) / 1000000 )) || echo null) $([ -n "$t3" ] && echo $(( (t3 - t2) / 1000000 )) || echo null)"
}

run() {
  local kind=$1 region=$2 edit=$3 revert=$4 n=$5
  for _ in 1 2 3; do $I click 145 125; done
  $I click 215 125; $I click 215 125
  $I click 300 265; $I key ctrl+a; $I type "keep me"
  $I click 900 20   # leave the field
  sleep 0.5
  local before; before=$(q)
  local r; r=$(apply "$edit" "$region")
  sleep 0.5
  local after; after=$(q)
  local extra=null
  if [ "$kind" = handler ]; then
    $I click 145 125; sleep 0.3
    extra=$(q)
  fi
  # A full reload makes the dev host show its hidden host window (blank, titled "nsh") over the
  # app; it is recorded and moved to the scratchpad so the next run can see the app.
  local hostwin; hostwin=$(python3 "$here/tools/windows.py" | grep -c "'nsh'" || true)
  [ "$hostwin" != 0 ] && swaymsg -q '[title="^nsh$"] move scratchpad' || true
  printf '{"kind":"%s","run":%d,"save_to_pill_ms":%s,"ctrl_r_to_screen_ms":%s,"before":%s,"after":%s,"after_click":%s,"host_window_shown":%s,"load":"%s"}\n' \
    "$kind" "$n" ${r% *} ${r#* } "${before:-null}" "${after:-null}" "${extra:-null}" "$hostwin" "$(cut -d' ' -f1 /proc/loadavg)" | tee -a "$out"
  apply "$revert" "$region" >/dev/null
  sleep 1
  [ "$(python3 "$here/tools/windows.py" | grep -c "'nsh'" || true)" != 0 ] && swaymsg -q '[title="^nsh$"] move scratchpad' || true
}

for n in 1 2 3; do
  # A style edit: the + button's colour.
  run style "100,100 80x50" 's/bg-indigo-600 px-4/bg-emerald-600 px-4/' 's/bg-emerald-600 px-4/bg-indigo-600 px-4/' "$n"
  # A handler logic edit: + adds 10 instead of 1, plus a marker in the parity line so that the
  # moment it applies shows; after_click shows the new handler at work.
  run handler "20,150 300x25" 's/count.update((c) => c + 1)/count.update((c) => c + 10)/; s/`double: /`double (edited): /' 's/count.update((c) => c + 10)/count.update((c) => c + 1)/; s/`double (edited): /`double: /' "$n"
  # New state in a component: a signal and a text that shows it.
  run newstate "20,150 300x25" 's|^  const local = signal(0);.*$|&\n  const added = signal(42);|; s/`double: \${count() \* 2}/`added ${added()}, double: ${count() * 2}/' '/^  const added = signal(42);$/d; s/`added \${added()}, double: /`double: /' "$n"
done
