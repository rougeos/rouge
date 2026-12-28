#!/usr/bin/env bash
# A trial, never lands (T1922). Run from kit/ in a hosted job: kit/trial-t1922/job.sh [ROUND...]
set -uo pipefail
here=$PWD/trial-t1922; T=$(git rev-parse --show-toplevel)
"$here/setup.sh" || { echo "BROKEN: the packages"; exit 9; }
export TRIAL_ROOT=$T/build/t1922/root TRIAL_WORK=/tmp/t1922 TRIAL_FILES=${KIT_JOB_FILES:-$T/build/t1922/files}
mkdir -p "$TRIAL_WORK" "$TRIAL_FILES"
for p in "$TRIAL_ROOT"/usr/lib64/fcitx5/lib{kimpanel,hangul,pinyin,chewing,classicui}.so "$TRIAL_ROOT"/usr/bin/fcitx5; do
  LD_LIBRARY_PATH=$TRIAL_ROOT/usr/lib64 ldd "$p" | grep "not found" && { echo "BROKEN: $p misses a library"; exit 9; }
done
python3 -B "$here/trial.py" "$@"
