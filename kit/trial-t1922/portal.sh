#!/usr/bin/env bash
# A trial, never lands (T1922). Run from kit/ in a hosted job: the portal's own checks, with the change to them.
set -uo pipefail
T=$(git rev-parse --show-toplevel); cd "$T" || exit 9
failed=0
says() { local what=$1; shift; "$@"; local s=$?; echo "== $what: exit $s"; [ $s = 0 ] || failed=1; }
says "the states of an end" python3 -I kit/trial-t1922/states.py
cd desktop/portal && cargo build --locked --profile checked || { echo "BROKEN: the build"; exit 9; }
P=target/checked/rouge-portal
stalls() { python3 -I test/dialogs.py --program $P --no-front-end --only stalls 2>&1 | tee "$T/build/stalls.log" | grep -E "^(PASS|FAIL)|steps"; return "${PIPESTATUS[0]}"; }
mkdir -p "$T/build"
for n in 1 2 3 4 5; do says "stalls, time $n" stalls; done
# The bus is not stopped: the program has no reason to end, and the line is to say so.
python3 - <<'PY'
p = "test/dialogs.py"; s = open(p).read(); a = "    os.kill(daemon, signal.SIGSTOP)\n    os.kill(pid, signal.SIGCONT)\n"
assert s.count(a) == 1; open(p, "w").write(s.replace(a, "    os.kill(pid, signal.SIGCONT)\n"))
PY
stalls; s=$?
grep -q "^FAIL  the bus stands still with a request open: the program ends" "$T/build/stalls.log" && [ $s != 0 ] && echo "== a program that does not end: SEEN" || { echo "== a program that does not end: NOT SEEN"; failed=1; }
git checkout -q test/dialogs.py
says "the check on a private bus" python3 -I test/check.py --program $P --no-front-end
echo "== all: $failed failed"; exit $failed
