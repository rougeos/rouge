#!/usr/bin/env bash
# One stage of a CI job: runs COMMAND in the container (box.sh run), keeps its output in
# $KIT_CI_LOGS/NAME.log, notes its exit status and time in $KIT_CI_LOGS/stages.tsv, and exits
# with the command's status.
#   kit/tests/ci/stage.sh NAME COMMAND...
set -uo pipefail
name=$1; shift
here=$(cd "$(dirname "$0")" && pwd)
logs=${KIT_CI_LOGS:?KIT_CI_LOGS names the log folder}
mkdir -p "$logs"
t=$(date +%s)
"$here/box.sh" run "$@" 2>&1 | tee "$logs/$name.log"
code=${PIPESTATUS[0]}
printf '%s\t%s\t%s\n' "$name" "$code" "$(( $(date +%s) - t ))" >>"$logs/stages.tsv"
exit "$code"
