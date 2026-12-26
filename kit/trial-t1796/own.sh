#!/usr/bin/env bash
# T1796, from kit/: today's module first (the red case), then the module with the two proposed
# patches and the branch's sources. Run on this branch, whose sources a kit run has built.
set -uo pipefail
section() { echo; echo "######## $*"; }
apps_before() { echo "== apps, before this branch"; npm test -w @rouge-kit/apps > ../build/unit-apps-before.log 2>&1; echo "exit $?"; grep -E "^ℹ (tests|pass|fail)" ../build/unit-apps-before.log; }
own() { git fetch -q --depth 1 origin kit/t1796-own-apps && git checkout -q FETCH_HEAD -- . ':!trial-t1796' && git log -1 --format='sources: %h %s' FETCH_HEAD; }
export KIT_COMPOSITOR=$PWD/target/compositor/rouge-compositor
chmod +x "$KIT_COMPOSITOR"

section "today: a field, and undo after the loss"
(cd packages/components/test/app && node ../../../cli/node/cli.mjs build --entry fieldCaret.tsx --css app.css --out dist/fieldCaret.mjs) | tail -1
(eval "$(tests/lib/session.sh start 1)"; timeout 200 python3 trial-t1796/ours.py)

apps_before

own
section "F1: today's module, the branch's check and TypeScript"
timeout 600 bash packages/components/test/behaviour.sh --only command-key 2>&1 | grep -E "FAIL|PASS|UNJUDGED|Traceback|Error" | head -60

section "building with the patches"
R=$PWD/../build/rune-proposed
git clone -q --depth 1 --branch pin-2026-12-26t https://github.com/rougeos/rune "$R"
git -C "$R" apply "$PWD/patches/rune/proposed/logo-never-types.patch" "$PWD/patches/rune/proposed/command-is-logo.patch" || exit 1
{ echo '[patch."https://github.com/rougeos/rune"]'
  for c in rune rune-core rune-dbus rune-edit rune-gpu rune-image rune-kit-core rune-media-av rune-media-surface \
           rune-present rune-render-core rune-render-fx rune-text rune-transfer rune-window; do
    echo "$c = { path = \"$R/crates/$c\" }"; done; } > ../build/rune-proposed.toml
mkdir -p .cargo && cat ../build/rune-proposed.toml >> .cargo/config.toml
CARGO_BUILD_JOBS=4 crates/node-host/build-addon.sh > ../build/rune-proposed.log 2>&1 || { grep -E "^(error|warning: unused)" -A 14 ../build/rune-proposed.log | head -120; exit 1; }
grep -cE "^warning" ../build/rune-proposed.log
grep -B2 -A8 -E "^warning" ../build/rune-proposed.log | head -30

section "clean: the new check"
timeout 600 bash packages/components/test/behaviour.sh --only command-key 2>&1 | grep -E "FAIL|PASS|UNJUDGED|Traceback|Error" | head -60
section "F2: the patched module, the desktop's run told it is elsewhere"
COMMAND_KEY_OURS=sway timeout 600 bash packages/components/test/behaviour.sh --only command-key 2>&1 | grep -E "FAIL|PASS|UNJUDGED|Traceback|Error" | head -60
section "neighbors under sway, with the patched module"
timeout 900 bash packages/components/test/behaviour.sh --only edit-menu,field-caret,lists > ../build/neighbors.log 2>&1; echo "exit $?"
echo "PASS lines: $(grep -cE '^ *PASS' ../build/neighbors.log)  FAIL lines: $(grep -cE '^ *FAIL' ../build/neighbors.log)  UNJUDGED lines: $(grep -cE 'UNJUDGED' ../build/neighbors.log)"
grep -E "FAIL|UNJUDGED|Traceback|passed|failed" ../build/neighbors.log | grep -vE "^ *PASS " | tail -30; tail -8 ../build/neighbors.log
section "unit tests"
for w in commands components react canvas apps; do echo "== $w"; npm test -w "@rouge-kit/$w" > ../build/unit-$w.log 2>&1; echo "exit $?"; grep -E "^ℹ (tests|pass|fail)|✖" ../build/unit-$w.log | head -20; done
echo "== apps, first failure"; grep -m1 -A25 "^✖" ../build/unit-apps.log | head -40; grep -A18 "failing tests:" ../build/unit-apps.log | head -30
section "types"
npx tsc --noEmit -p tsconfig.json 2>&1 | head -20; echo "tsc exit ${PIPESTATUS[0]}"
section "core"
rustfmt --edition 2024 --check crates/core/src/backend.rs crates/node-host/src/lib.rs crates/backend-rune/src/lib.rs crates/backend-rune/src/view.rs crates/backend-rune/src/popups.rs | head -30; echo "rustfmt exit ${PIPESTATUS[0]}"
CARGO_BUILD_JOBS=4 cargo test --release -q -p kit-core --lib the_logo_key 2>&1 | grep -E "test result|error|panicked" | head
section "Files (apps, T1802)"
node --test ../apps/files/test/filesTable.test.mjs 2>&1 | grep -E "^ℹ (tests|pass|fail)|✖|Error" | head -20
