# A trial of T1573, not for landing: build, clippy, the step, and each fault put back.
cd desktop/compositor
build() { cargo build --locked --profile checked --bins --examples > /tmp/build.log 2>&1 || { grep -E '^error' -A12 /tmp/build.log | head -80; return 1; }; }
run() { timeout 600 python3 -I test/headless-check.py --renderer all --only "$1" --target target/checked > /tmp/run.log 2>&1; echo "exit $?"; }
build || exit 1
cargo clippy --locked --release --all-targets -- -D warnings > /tmp/clippy.log 2>&1 && echo "CLIPPY clean" || grep -E '^(error|warning)' -A12 /tmp/clippy.log | head -60
echo "=== CLEAN"
run held_pictures
grep -E '^(PASS|FAIL|UNJUDGED)|Traceback|^    |Error' /tmp/run.log | head -90
echo "job done"
