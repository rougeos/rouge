# zstd beside PNG on a hosted runner's processor. Run from kit/.
sed '/^cargo build/,$d' ../desktop/compositor/test/pictures/job.sh > /tmp/libs.sh && . /tmp/libs.sh
cargo build --release --locked --example picture-cost >"$W/build.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -60; exit 1; }
grep -m1 "model name" /proc/cpuinfo || true
target/release/examples/picture-cost --packers
