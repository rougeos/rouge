#!/usr/bin/env bash
# One CI job's work, as stages (tests/ci/stage.sh), in the container that tests/ci/box.sh started.
# Every stage runs even when an earlier one failed, except where a later one cannot (no
# packages installed, nothing built); the exit status is non-zero when any stage failed.
#   kit/tests/ci/suite.sh build|unit|behaviour|behaviour-SHARD|pictures|conformance|unit-pictures
# unit-pictures is unit then pictures in one job (the workflow's; T152), with one setup.
# behaviour runs every behaviour suite; behaviour-SHARD only the parts that tests/ci/behaviour-shards
# gives that shard, in one session for the components' parts.
# The commands are the ones the full check runs on the build machine (kit/docs/ci.md).
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
stage() { "$here/stage.sh" "$@"; }
failed=0
set_up=
setup() {
  [ -n "$set_up" ] && return 0
  stage setup "npm ci --no-audit --no-fund" || exit 1
  set_up=1
}
suite() {
case "$1" in
build)
  # The native module (as build-addon.sh builds it locally), the virtual pointer the session
  # needs, and the headless scrolling tool of the conformance suite. /usr/bin/time reports the
  # largest single process's memory (the renderer's main crate).
  # scroll_trace is built in the module's own cargo call (T418): built in a call of its own, the
  # renderer's backend was compiled a second time (cargo resolves another set of the shared
  # crates' features for it), 1m18s of this job. In one call it is compiled once. The module is
  # then built from the same code with the same features: the call names the backend, so its
  # `default` feature is on too, which is only `hunspell`, already on, and which no code reads.
  # Its file differs from a module built alone by its symbols' hashes only (compared on the
  # remote build machine, cargo -v: the backend's arguments differ by that one cfg).
  stage build "/usr/bin/time -v -o /src/build/ci-logs/build-time.txt crates/node-host/build-addon.sh -- -p kit-backend-rune --lib --example scroll_trace \
    && cargo build --release -p vinput \
    && ls -la target/addon/kit_node_host.node target/release/vinput target/release/examples/scroll_trace" || failed=1
  # What the unit job's cargo needs, so that it runs offline (tests/ci/cargo-offline.sh).
  stage cargo-offline "bash tests/ci/cargo-offline.sh pack target/cargo-offline.tar.zst" || failed=1
  ;;
unit)
  setup
  stage typecheck "npm run typecheck" || failed=1
  # Offline with what the build job handed over (tests/ci/cargo-offline.sh); without it (a run
  # whose build job made none), cargo fetches what it needs, as before.
  offline=
  if [ -f "$here/../../target/cargo-offline.tar.zst" ]; then
    stage cargo-sources "bash tests/ci/cargo-offline.sh unpack target/cargo-offline.tar.zst" && offline="CARGO_NET_OFFLINE=true "
  fi
  stage cargo-test "${offline}cargo test -p kit-core -p kit-style-resolve -p kit-macros" || failed=1
  stage npm-test "npm test" || failed=1
  # The two style resolvers agree (a class list and components); the task tool the Tasks app runs.
  stage style-conformance "${offline}bash tests/style-conformance/run.sh" || failed=1
  stage task-tool "python3 tests/ci/unittest-lines.py tools.task ../tools/task_test.py" || failed=1
  stage cargo-lock "git diff --exit-code -- Cargo.lock && echo PASS Cargo.lock unchanged || { echo 'FAIL Cargo.lock changed'; exit 1; }" || failed=1
  ;;
behaviour)
  setup
  stage components "bash packages/components/test/behaviour.sh" || failed=1
  stage tasks "bash apps/tasks/test/behaviour.sh" || failed=1
  stage worker "bash apps/canvas/test/worker.sh" || failed=1
  ;;
behaviour-*)
  shard=${1#behaviour-}
  parts=$(python3 "$here/shards.py" parts "$shard") || exit 2
  setup
  comp=; tasks=; worker=
  for p in $parts; do
    case $p in tasks) tasks=1 ;; worker) worker=1 ;; *) comp+=${comp:+,}$p ;; esac
  done
  # What this shard ran, for the guard job (tests/ci/shards.py check).
  echo "$shard $parts" >"$KIT_CI_LOGS/shard.txt"
  [ -z "$comp" ] || stage components "bash packages/components/test/behaviour.sh --only $comp" || failed=1
  [ -z "$tasks" ] || stage tasks "bash apps/tasks/test/behaviour.sh" || failed=1
  [ -z "$worker" ] || stage worker "bash apps/canvas/test/worker.sh" || failed=1
  ;;
pictures)
  setup
  stage snapshots 'eval "$(tests/lib/session.sh start 2)"; trap "tests/lib/session.sh stop" EXIT
    bash packages/components/test/snapshots.sh /src/build/ci-pictures' || failed=1
  stage restart "bash apps/canvas/test/restart.sh" || failed=1
  stage switches "bash apps/canvas/test/switches.sh" || failed=1
  # Labels centered by their cap height (a headless canvas of its own); checks.mjs leaves that to it.
  stage cap-centring "node packages/components/test/cap-centring.mjs" || failed=1
  ;;
conformance)
  setup
  stage conformance "KIT_SCROLL_TRACE=/src/kit/target/release/examples/scroll_trace bash tests/conformance/run.sh" || failed=1
  ;;
*) echo "usage: $0 build|unit|behaviour|behaviour-SHARD|pictures|conformance|unit-pictures" >&2; exit 2 ;;
esac
}
case "${1:-}" in
unit-pictures) suite unit; suite pictures ;;
*) suite "${1:-}" ;;
esac
exit "$failed"
