#!/usr/bin/env bash
# Trial only (T1074).
cd "$(dirname "$0")/../.."
cargo build --release --locked -q || exit 1
song() { python3 tests/trial/song.py "$@" 2>&1; }
case "$1" in
  old)
    song target/release old 4 0 beta-asks-first; song target/release old 4 0 delta-asks-first
    song target/release old 25 0; song target/release old 90 8 ;;
  forced)
    for o in beta-asks-first delta-asks-first; do song target/release old 5 0 $o; done ;;
  new)
    song target/release new 25 0; song target/release new 90 8
    # Without what it checks: the helper waits for the app as long as the bus takes.
    cp -r . /tmp/m1 && cd /tmp/m1
    python3 - <<'PY'
p='helper/src/player.rs'; s=open(p).read()
a='tokio::time::timeout(CALL_LIMIT, Process::behind(conn, owner)).await.ok()?.ok()?'; assert s.count(a)==1
open(p,'w').write(s.replace(a,'Process::behind(conn, owner).await.ok()?'))
PY
    cargo build --release --locked -q 2>&1 | grep -E "^error" ; echo "-- a helper that waits for the app:"; song target/release new 3 0
    python3 - <<'PY'
p='helper/src/player.rs'; s=open(p).read()
a='    process.app(outside.group_of, &outside.units)\n'; assert s.count(a)==1
open(p,'w').write(s.replace('Process::behind(conn, owner).await.ok()?','tokio::time::timeout(CALL_LIMIT, Process::behind(conn, owner)).await.ok()?.ok()?').replace(a,'    let _ = process.app(outside.group_of, &outside.units);\n    None\n'))
PY
    cargo build --release --locked -q 2>&1 | grep -E "^error" ; echo "-- a helper that never says the app:"; song target/release new 3 0
    cd - >/dev/null
    echo "-- the whole file:"; for i in 1 2 3; do t=$(date +%s); taskset -c 0,1 python3 tests/player.py target/release >/tmp/p.log 2>&1; echo "exit $?, $(( $(date +%s) - t )) s, $(grep -c ^PASS /tmp/p.log) PASS"; grep -E "^FAIL|a-song-does" /tmp/p.log | cut -c1-300; done ;;
esac
