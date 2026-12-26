# A trial of T1578, not for landing: types, the part, and each fault put back.
set -o pipefail
npx tsc --noEmit -p tsconfig.json > /tmp/tsc.log 2>&1 || { head -20 /tmp/tsc.log; exit 1; }
echo "TSC clean"
build() { crates/node-host/build-addon.sh > /tmp/addon.log 2>&1 || { grep -E '^error' -A12 /tmp/addon.log | head -40; return 1; }; }
[ "${KIT_BUILT:-}" = yes ] || build || exit 1
run() {
  code=0; timeout 900 packages/components/test/behaviour.sh --only launcher-pools > /tmp/run.log 2>&1 || code=$?
  grep -E '^(PASS|FAIL|UNJUDGED)|Traceback|Error' /tmp/run.log | cut -c1-"$1"
  echo "exit $code, PASS lines: $(grep -c '^PASS' /tmp/run.log), FAIL lines: $(grep -c '^FAIL' /tmp/run.log)"
}
for i in 1 2 3; do
  echo "=== CLEAN $i"
  run 700
  if [ "$code" != 0 ] || [ "$(grep -c '^PASS' /tmp/run.log)" -lt 12 ]; then echo "THE CLEAN RUN IS NOT GREEN: no fault is run"; tail -30 /tmp/run.log | cut -c1-600; exit 1; fi
done
fault() { # name, old, new
  echo "=== FAULT $1"
  python3 -I -c 'import sys; p, o, n = sys.argv[1:]; s = open(p).read(); assert o in s, o; open(p, "w").write(s.replace(o, n, 1))' crates/core/src/turns.rs "$2" "$3" || { echo "fault not put in"; return 1; }
  if build; then run 900; fi
  git checkout -q -- crates/core/src/turns.rs
}
call='unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) };'
fault says-so "$call" 'if unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) } != 0 { eprintln!("kit: short turns refused"); }'
fault panics "$call" 'assert_eq!(unsafe { libc::syscall(libc::SYS_sched_setattr, 0, &attr, 0) }, 0, "short turns refused");'
echo "job done"
