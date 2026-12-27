#!/usr/bin/env bash
# Trial (T1796), from kit/: the key for shortcuts' file, helper, portal and compositor, then each
# with a fault of its own.
set -uo pipefail
section() { echo; echo "######## $*"; }
root=$(cd .. && pwd); mkdir -p "$root/build"
section "packages"
"$root/os/tools/ci-apt-update" > "$root/build/apt.log" 2>&1
"$root/os/tools/ci-apt-install" --no-install-recommends pkg-config libseat-dev libinput-dev libudev-dev libdrm-dev libgbm-dev \
  libxkbcommon-dev libpixman-1-dev libwayland-dev libegl1 libgles2 libegl-mesa0 libgl1-mesa-dri seatd \
  dbus-daemon python3-gi gir1.2-glib-2.0 fuse3 bubblewrap xdg-desktop-portal >> "$root/build/apt.log" 2>&1 || { tail -30 "$root/build/apt.log"; exit 1; }
dpkg-query -W xdg-desktop-portal

helper() {
  (cd system && cargo build --release --locked -q 2>&1 | tail -20 && python3 tests/appearance.py target/release) > "$root/build/helper.log" 2>&1
  echo "exit $? PASS $(grep -c '^PASS' "$root/build/helper.log") FAIL $(grep -c '^FAIL' "$root/build/helper.log")"
  grep -E '^FAIL|keyboard|error|Traceback' "$root/build/helper.log" | head -20
}
portal_check() {
  (cd "$root/desktop/portal" && cargo build --locked --profile checked -q 2>&1 | grep -E "^error" -A 10; python3 -I test/check.py --program target/checked/rouge-portal) > "$root/build/portal.log" 2>&1
  echo "exit $? PASS $(grep -c '^PASS' "$root/build/portal.log") FAIL $(grep -c '^FAIL' "$root/build/portal.log")"
  grep -E '^FAIL|keys|control|command|all passed|failed$|error|Traceback' "$root/build/portal.log" | head -20
}
compositor() { (cd "$root/desktop/compositor" && cargo build --release -q 2>&1 | grep -E "^(error|warning)" -A 10 | head -40); }
binary() { (cd "$root/desktop/compositor" && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])'); }

section "helper"; helper
section "helper: clippy"; (cd system && cargo clippy --release --locked -q --all-targets -- -D warnings 2>&1 | head -30; echo "clippy exit ${PIPESTATUS[0]}")
section "portal: unit tests and clippy"
(cd "$root/desktop/portal" && cargo test --locked --release -q 2>&1 | grep -E "^test result|FAILED|panicked|^error" ; cargo clippy --locked --release -q --all-targets -- -D warnings 2>&1 | head -30; echo "clippy exit ${PIPESTATUS[0]}")
section "portal: the check"; portal_check
section "portal: what one question costs"; python3 -I trial-t1796/cost.py "$root/desktop/portal/target/checked/rouge-portal" 2>&1 | grep -E "COST|Error|Traceback"
section "sources in JavaScript"; node --test packages/system/test/appearance.test.mjs 2>&1 | grep -E "^ℹ (tests|pass|fail)|✖|Error"
section "compositor: unit test"
(cd "$root/desktop/compositor" && cargo test --release -q shortcut_key 2>&1 | grep -E "^test result: .* [1-9][0-9]* passed|FAILED|panicked|^error" -A 3 | head -20)
section "compositor: reading"; compositor; bash trial-t1796/keys.sh "$(binary)/release/rouge-compositor"

section "fault 1: the portal does not watch keyboard.json"
sed -i 's/names: \[FILE.into(), KEYS.into(), name.as_bytes().into()\]/names: [FILE.into(), FILE.into(), name.as_bytes().into()]/' "$root/desktop/portal/src/store.rs"; git -C "$root" diff --stat; portal_check; git -C "$root" checkout -q HEAD -- desktop/portal
section "fault 2: the helper's keyboard family takes the appearance's keys"
sed -i 's/file: "keyboard.json", takes: keyboard };/file: "keyboard.json", takes: appearance };/' system/helper/src/settings_file.rs; git -C "$root" diff --stat; helper; git -C "$root" checkout -q HEAD -- kit/system
section "fault 3: the compositor does not read again at a change"
sed -i '0,/            look(state, &file);/s//            let _ = \&file;/' "$root/desktop/compositor/src/shortcut_key.rs"; git -C "$root" diff --stat; compositor; bash trial-t1796/keys.sh "$(binary)/release/rouge-compositor"; git -C "$root" checkout -q HEAD -- desktop/compositor
