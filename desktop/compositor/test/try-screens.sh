#!/usr/bin/env bash
# A trial, not for landing (T985): the screens' check on the runner itself, clean and with each
# fault put back. From the repository's root.
set -euo pipefail
"$GITHUB_WORKSPACE/os/tools/ci-apt-install" --no-install-recommends \
  pkg-config libseat-dev libinput-dev libudev-dev libdrm-dev libgbm-dev \
  libxkbcommon-dev libpixman-1-dev libwayland-dev libegl1 libgles2 libegl-mesa0 libgl1-mesa-dri seatd >/dev/null
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
  export PATH="$HOME/.cargo/bin:$PATH"
fi
cd desktop/compositor
rustup show active-toolchain || rustup toolchain install
sudo modprobe vkms enable_overlay=1 enable_cursor=1
mountpoint -q /sys/kernel/config || sudo mount -t configfs none /sys/kernel/config
sleep 1; sudo chmod a+rw /dev/dri/card*
sudo systemctl stop seatd.service 2>/dev/null || true
sudo rm -f /run/seatd.sock
sudo sh -c "SEATD_VTBOUND=0 nohup seatd -u '$USER' > /tmp/seatd.log 2>&1 &"
sudo mkdir -p /run/systemd/sessions
printf 'ACTIVE=1\nSTATE=active\n' | sudo tee /run/systemd/sessions/1 >/dev/null
for _ in $(seq 50); do [ -S /run/seatd.sock ] && break; sleep 0.1; done

cargo build --locked --profile checked --features scanout-check --bins --examples >/tmp/build.log 2>&1 || { grep -A8 '^error' /tmp/build.log | head -40; exit 1; }
status=0
echo "=== screens"
python3 -I test/screens-check.py --target target/checked >/tmp/screens.log 2>&1 || status=1
grep -E '^(FAIL|UNJUDGED|PASS screens)' /tmp/screens.log | head -30 || true
echo "=== scanout"
python3 -I test/scanout-check.py --target target/checked >/tmp/scanout.log 2>&1 || status=1
grep -E '^(FAIL|UNJUDGED|PASS scanout)' /tmp/scanout.log | head -30 || true
echo "=== headless: the edge and the lock"
python3 -I test/headless-check.py --renderer all --only typed_log,edge,edge_ends,lock_table,lock_input,lock_cover,lock_starts,lock_password,lock_check --target target/checked >/tmp/headless.log 2>&1 || status=1
grep -E '^(FAIL|UNJUDGED)' /tmp/headless.log | head -30 || true
echo "PASS lines $(grep -c '^PASS' /tmp/headless.log), FAIL lines $(grep -c '^FAIL' /tmp/headless.log), UNJUDGED $(grep -c '^UNJUDGED' /tmp/headless.log)"
tail -3 /tmp/headless.log
echo "=== clippy and the unit tests"
cargo clippy --locked --release --all-targets --features scanout-check -- -D warnings >/tmp/clippy.log 2>&1 || { status=1; grep -A8 '^error' /tmp/clippy.log | head -30 || true; }
cargo test --locked --profile checked --features scanout-check --bins >/tmp/test.log 2>&1 || status=1
grep -E 'test result|panicked|^error' /tmp/test.log | head -8 || true
grep -q '^PASS screens' /tmp/screens.log && grep -q '^PASS scanout' /tmp/scanout.log && grep -q '^PASS' /tmp/headless.log || status=1
echo "=== end, status $status"
exit $status
