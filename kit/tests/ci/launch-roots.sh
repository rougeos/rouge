#!/usr/bin/env bash
# The launch checks that need a caller with a root of its own, or an app in a user namespace of its
# own (T2800), in a box of their own on the runner: launches.private-tmp.real and
# launches.serving.chroot, .chroot-sandbox, .own-namespace. The behaviour shard's box refuses a
# process both, so they were unjudged in every run. Run after the shard, in the job of the shard
# that holds the part `launches`, whose test app and packages it uses; elsewhere it does nothing.
#
#   kit/tests/ci/launch-roots.sh behaviour-N
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
shard=$(sed -nE 's/^part launches ([0-9]+)$/\1/p' "$here/../../packages/components/test/parts/"*.sh)
[ -n "$shard" ] || { echo "::error::no part file declares launches"; exit 1; }
[ "${1:?behaviour-N}" = "behaviour-$shard" ] || exit 0
logs=${KIT_CI_LOGS:?}
log=$logs/launch-roots.log
t=$(date +%s); code=0
{
  timeout 600 "$here/box.sh" start --roots
  KIT_BOX_NAME=kit-box-roots timeout 180 "$here/box.sh" run \
    'eval "$(tests/lib/session.sh start 1)"; trap "tests/lib/session.sh stop" EXIT; KIT_LAUNCH_ROOTS=1 timeout 120 python3 packages/components/test/launches.py'
} 2>&1 | tee "$log" || code=$?
KIT_BOX_NAME=kit-box-roots "$here/box.sh" stop
# Each of the four is decided here, whatever the script's status says.
for name in private-tmp.real serving.chroot serving.chroot-sandbox serving.own-namespace; do
  grep -qE "^(PASS|FAIL) launches\.$name[.:]" "$log" || { echo "FAIL launches.$name: not decided in the box of its own" | tee -a "$log"; code=1; }
done
printf 'launch-roots\t%s\t%s\n' "$code" "$(( $(date +%s) - t ))" >>"$logs/stages.tsv"
exit "$code"
