# Trial (T103): Preview's types and suite on this processor, on this branch's Kit. From kit/.
exec 2>&1
set -euo pipefail
uname -m
cd ..
node node_modules/typescript/bin/tsc -p apps/preview && echo "types: ok"
cd kit
[[ -s target/addon/kit_node_host.node ]] || KIT_ADDON_FEATURES=test-hooks crates/node-host/build-addon.sh >/dev/null
export KIT_ADDON="$PWD/target/addon/kit_node_host.node"
cd ../apps/preview
node --test --test-reporter=tap test/*.test.mjs > /tmp/preview.tap 2>&1 || { grep -A14 '^not ok' /tmp/preview.tap; tail -20 /tmp/preview.tap; exit 1; }
grep -E 'SKIP' /tmp/preview.tap || true
tail -9 /tmp/preview.tap
