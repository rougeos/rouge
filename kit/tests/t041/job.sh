# T041, a trial: the rule's tests, the rule against the model over the whole set, then the patched module and the fixture's pictures.
set -u
bad=0; F=$KIT_JOB_FILES; mkdir -p "$F"
step() { echo "== $1"; shift; local s=$SECONDS; "$@"; local r=$?; echo "exit $r, $((SECONDS - s)) s"; [ $r = 0 ] || bad=1; return $r; }
step "the rule's tests" cargo test -q -p kit-core --test icon_fit || cargo check -q -p kit-core > /dev/null 2>&1 || exit 1
node --experimental-strip-types tests/t041/model.mjs cases > /tmp/cases.tsv 2>/dev/null
cargo build -q --release -p kit-core --example icon_fit_dump && D=target/release/examples/icon_fit_dump
$D < /tmp/cases.tsv > /tmp/core.txt; step "the rule against the mended model" env MODEL=./icon-fit-mended.ts node --experimental-strip-types --no-warnings tests/t041/model.mjs compare /tmp/core.txt
step "the rule's time" sh -c "$D time < /tmp/cases.tsv"
step "types" node ../node_modules/typescript/bin/tsc -p .
step "the patched module" bash tests/t041/patched.sh /tmp/after.node || exit 1
snap() { KIT_ADDON=/tmp/after.node timeout --kill-after=10 300 node packages/canvas/node/cli.mjs snapshot packages/components --only "$ONLY" --scale $1 --out $2 > $2.log 2>&1 || { echo "snapshot $2: exit $?"; tail -5 $2.log; bad=1; }; }
ONLY="Icons at whole pixels"
for s in 1 1.25 1.5 2; do t=$SECONDS; snap $s /tmp/fit-$s; KIT_ICON_FIT=0 snap $s /tmp/plain-$s; echo "two pictures at $s: $((SECONDS - t)) s"; step "the check at $s" node packages/components/test/icon-fit.mjs /tmp/fit-$s /tmp/plain-$s $s; cp -r /tmp/fit-$s /tmp/plain-$s "$F/"; done
exit $bad
