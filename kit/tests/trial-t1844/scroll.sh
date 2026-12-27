#!/bin/bash
# T1881, never to land: the checks without the change and with it, then real wxWidgets windows scrolled slowly.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); O=/src/build/t1844; mkdir -p "$O" "$KIT_JOB_FILES"
export XDG_RUNTIME_DIR=/run/user/$(id -u) XDG_CURRENT_DESKTOP=Rouge
if [ "${1:-}" != in ]; then
  (bash "$here/prep.sh" >"$O/prep.log" 2>&1 || true; . /src/build/t378/env.sh || exit 1; export RUSTFLAGS="-L $R/usr/lib64"; echo "$R/usr/lib64" >"$O/lib"
   cd /src/desktop/compositor || exit 1
   cargo fmt --check >"$O/fmt.log" 2>&1; echo "fmt: exit $?"; head -40 "$O/fmt.log"
   mkdir -p "$O/new" "$O/before"; git -C /src fetch -q --depth 1 origin kit/t2091-gimp
   for f in toolkit scroll glide app_scale; do cp src/$f.rs "$O/new/"; git -C /src show FETCH_HEAD:desktop/compositor/src/$f.rs >src/$f.rs; echo "$f.rs: $(diff "$O/new/$f.rs" src/$f.rs | grep -c '^<') lines of the change taken out"; done
   cargo build --locked --release --features test-hooks --bins --examples 2>&1 | tail -1; cp target/release/rouge-compositor "$O/before/"
   echo "=== without the change: it must fail"
   timeout 600 python3 -I test/headless-check.py --renderer pixman --only toolkits,app_scaled --target target/release >"$O/red.log" 2>&1; echo "exit $?, $(grep -c ^PASS "$O/red.log") pass"; grep -E "^FAIL|Traceback|Error" "$O/red.log" | cut -c1-600
   for f in toolkit scroll glide app_scale; do cp "$O/new/$f.rs" src/; touch src/$f.rs; done
   echo "=== with it"
   cargo build --locked --release --features test-hooks --bins --examples 2>&1 | tail -3
   timeout 1500 python3 -I test/headless-check.py --renderer all --only toolkits,app_scaled,glides,scrolling --target target/release >"$O/green.log" 2>&1; echo "exit $?, $(grep -c ^PASS "$O/green.log") pass"; grep -E "^FAIL|Traceback|Error|wx" "$O/green.log" | cut -c1-600
   cargo test --locked --release --bins -- toolkit scroll app_scale glide 2>&1 | grep -E "^test result|FAILED|panicked|error|wxwidgets" | head -20) || exit 1
  (cd /src/desktop/portal && cargo build --locked --profile checked 2>&1 | tail -1)
  dbus-run-session -- bash "$here/scroll.sh" in; exit
fi
timeout 1500 python3 -u -B "$here/scroll.py" 2>&1 | grep -avE "^dbus-daemon|WARNING \*\*|^$|SpiRegistry"
