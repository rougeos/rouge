#!/usr/bin/env bash
# The components' behaviour and accessibility tests (Linux, inside the build machine): builds the
# test apps, starts a headless session at scale 1, runs its parts in that session, stops the
# session. The exit status is the number of failures.
#
#   packages/components/test/behaviour.sh                    # every part
#   packages/components/test/behaviour.sh --only lists,blur  # the parts named (or KIT_ONLY=lists,blur)
#   packages/components/test/behaviour.sh --list             # the parts, in the order they run
#
# The parts are the unit CI splits the suite by: each is declared in a file of its own in
# packages/components/test/parts/, its name, its shard and how it runs, so that two branches that
# each add a part touch no line in common (T436). A part's file:
#
#   # What it checks, in a sentence or two (T123).
#   part NAME SHARD                    # one line a part; a file may declare several
#   build() { ... }                    # optional: builds its test app, before the session starts
#   run() { timeout 300 python3 packages/components/test/name.py; }
#
# run's exit status is the part's number of failures; a script that stops before its end adds a
# FAIL line of its own (`stopped`, below). The files run in their names' order
# (NNN-NAME.sh): a new part takes a free number below 990, which blur holds (it must run last).
# Its shard is the shortest by measured time (kit/docs/ci.md, "Evening the shards").
# tests/ci/shards.py check fails a run where a part is in no shard or in two.
set -euo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
partdir="$kit/packages/components/test/parts"
partfiles=()
while IFS= read -r f; do partfiles+=("$f"); done < <(LC_ALL=C ls "$partdir"/*.sh)
parts=()
part() { parts+=("$1"); declared+=("$1"); }
# The parts each file declares, in run order. Sourcing a part's file only declares: what it
# does is in its functions.
file_parts=()
for f in "${partfiles[@]}"; do
  declared=()
  unset -f run build
  # shellcheck source=/dev/null
  source "$f"
  declare -F run >/dev/null || { echo "behaviour.sh: $f has no run()" >&2; exit 2; }
  [ ${#declared[@]} -gt 0 ] || { echo "behaviour.sh: $f declares no part" >&2; exit 2; }
  file_parts+=("${declared[*]}")
done
part() { :; }
only=${KIT_ONLY:-}
while [ $# -gt 0 ]; do
  case $1 in
  --only) only=${2:?--only names parts, comma-separated}; shift 2 ;;
  --only=*) only=${1#--only=}; shift ;;
  --list) printf '%s\n' "${parts[@]}"; exit 0 ;;
  *) echo "usage: $0 [--only PART,...] | --list" >&2; exit 2 ;;
  esac
done
for p in ${only//,/ }; do
  [[ " ${parts[*]} " == *" $p "* ]] || { echo "behaviour.sh: no part named $p (--list)" >&2; exit 2; }
done
export KIT_ONLY=$only
want() { [ -z "$only" ] || [[ ",$only," == *",$1,"* ]]; }
# The file at index $1 runs when one of the parts it declares is wanted.
wanted() { local p; for p in ${file_parts[$1]}; do want "$p" && return 0; done; return 1; }
cli="$kit/packages/cli/node/cli.mjs"

node "$kit/packages/cli/node/fonts.mjs" check "the behaviour tests"
# The kernel counts a mapped file as an app's private memory until the file is on the disk: a native
# module linked seconds ago would add its 32 MB to what lifetime and decoded-pixels read (T1011).
module=${KIT_ADDON:-$kit/target/addon/kit_node_host.node}
[ ! -f "$module" ] || sync "$module"
cd "$kit/packages/components/test/app"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry main.tsx --css app.css --out dist/app.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry menus.tsx --css app.css --out dist/menus.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry desktop.tsx --css app.css --out dist/desktop.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry tables.tsx --css app.css --out dist/tables.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry focusring.tsx --css app.css --out dist/focusring.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry lists.tsx --css app.css --out dist/lists.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry longLists.tsx --css app.css --out dist/longLists.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry chosenResult.tsx --css app.css --out dist/chosenResult.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry caret.tsx --css app.css --out dist/caret.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry selection.tsx --css app.css --out dist/selection.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry fade.tsx --css app.css --out dist/fade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry inlineText.tsx --css app.css --out dist/inlineText.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry truncateFade.tsx --css app.css --out dist/truncateFade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry edgeFade.tsx --css app.css --out dist/edgeFade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry shell.tsx --css app.css --out dist/shell.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry shellAppearance.tsx --css app.css --out dist/shellAppearance.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry focusAtStart.tsx --css app.css --out dist/focusAtStart.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry images.tsx --css app.css --out dist/images.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry pictures.tsx --css app.css --out dist/pictures.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry picturesBench.tsx --css app.css --out dist/picturesBench.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry painter.tsx --css app.css --out dist/painter.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry appWindow.tsx --css app.css --out dist/appWindow.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry animatedNumber.tsx --css app.css --out dist/animatedNumber.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry crossFade.tsx --css app.css --out dist/crossFade.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry dialogs.tsx --css app.css --out dist/dialogs.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry spelling.tsx --css app.css --out dist/spelling.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry fallbackFonts.tsx --css app.css --out dist/fallbackFonts.mjs
timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry wordBreaks.tsx --css app.css --out dist/wordBreaks.mjs
(cd "$kit/apps/shell" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry test/app/launcherHeard.tsx --css src/app.css --out test/app/dist/launcherHeard.mjs)
(cd "$kit/apps/shell-background" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
(cd "$kit/apps/shell-painter" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
(cd "$kit/apps/dev-strip" && timeout 120 node "$kit/packages/cli/node/cli.mjs" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
"$kit/apps/prototypes/test/behaviour.sh" --build-only
# The parts' own builds, for the parts that run.
for i in "${!partfiles[@]}"; do
  wanted "$i" || continue
  unset -f run build
  # shellcheck source=/dev/null
  source "${partfiles[$i]}"
  if declare -F build >/dev/null; then build; fi
done
cd "$kit"
eval "$(tests/lib/session.sh start 1)"
trap 'tests/lib/session.sh stop' EXIT
# Every part's run() goes through `stopped`. A script that stops on an error (an exception, a
# timeout) prints no line for the checks it did not reach, and its exit status alone did not say
# so: a part that died after 397 PASS lines read as 397 PASS and 0 FAIL (T440). When run() exits
# with a failing status and either printed no FAIL line, was stopped by `timeout`, or printed a
# traceback, `stopped` adds a FAIL line of its own that names the script, the error, the script's
# line it was on, and the last check it printed: the checks after that one were not run.
stopped() {
  local out code=0
  out=$(mktemp)
  "$@" 2>&1 | tee "$out" || code=${PIPESTATUS[0]}
  if [ "$code" -ne 0 ] && { [ "$code" -ge 124 ] || ! grep -q '^FAIL' "$out" || grep -q '^Traceback (most recent call last)' "$out"; }; then
    local scripts script s last error at
    # The scripts run() names: the one a traceback is in, else the first.
    scripts=$(declare -f "$1" | grep -oE '[A-Za-z0-9_./-]+\.(py|mjs|sh)\b' || true)
    script=${scripts%%$'\n'*}
    for s in $scripts; do
      if grep -qE "^ +File \"[^\"]*/${s##*/}\", line" "$out"; then script=$s; break; fi
    done
    last=$(grep -E '^(PASS|FAIL|KNOWN|FIXED|UNJUDGED) [^:]+:' "$out" | tail -1 | sed -E 's/^[A-Z]+ ([^:]+):.*/\1/' || true)
    error=$(grep -E '^[A-Za-z_][A-Za-z0-9_.]*(Error|Exception|Interrupt)\b' "$out" | tail -1 | cut -c1-200 || true)
    at=$(grep -E "^ +File \"[^\"]*/${script##*/}\", line [0-9]+, in " "$out" | tail -1 | sed -E 's/.*\/([^/"]+)", line ([0-9]+), in (.*)/\1:\2 in \3/' || true)
    [ "$code" -eq 124 ] && error="stopped by its timeout"
    echo "FAIL stopped.${script:-$part_names}: exit $code after ${last:-its start}${at:+, at $at}: ${error:-no error printed}; the checks after that were not run"
  fi
  rm -f "$out"
  return "$code"
}
failed=0
for i in "${!partfiles[@]}"; do
  wanted "$i" || continue
  unset -f run build
  # shellcheck source=/dev/null
  source "${partfiles[$i]}"
  t0=$SECONDS
  part_names=${file_parts[$i]// /,}
  stopped run || failed=$((failed + $?))
  # Each file's time, which the shards are evened by (kit/docs/ci.md, "The behaviour shards").
  echo "behaviour.sh: part ${file_parts[$i]// /, } took $((SECONDS - t0)) s"
done
exit "$failed"
