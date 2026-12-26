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

build() { cargo build --locked --profile checked --features scanout-check --bins --examples >/tmp/build.log 2>&1 || { grep -A8 '^error' /tmp/build.log | head -40; return 1; }; }
echo "=== clean"
build
python3 -I test/screens-check.py --target target/checked 2>&1 | tee /tmp/clean.log || true
python3 -I test/scanout-check.py --target target/checked 2>&1 | tail -4 || true

echo "=== clippy and the unit tests"
cargo clippy --locked --release --all-targets --features scanout-check -- -D warnings 2>&1 | grep -E "^(error|warning)" -A8 | head -40 || true
cargo test --locked --profile checked --features scanout-check --bins 2>&1 | grep -E "test result|panicked|^error" | head -8 || true
fault() { # name, file, text, replacement
  echo "=== fault: $1"
  python3 -I - "$2" "$3" "$4" <<'PY'
import sys
path, old, new = sys.argv[1:]
text = open(path).read()
assert text.count(old) == 1, (old, text.count(old))
open(path, "w").write(text.replace(old, new))
PY
  build
  timeout 600 python3 -I test/screens-check.py --target target/checked 2>&1 | grep -E '^(FAIL|UNJUDGED|PASS screens)' | head -30 || true
  git checkout -q -- "$2"
}
fault "the cover is left off a new screen's first frame" src/udev.rs '        let input = scene_input!(self, screen, pointer);
        crate::cost::step(input.cost, "scene input", t);' '        let mut input = scene_input!(self, screen, pointer);
        if is_first { input.cover = None; }
        crate::cost::step(input.cost, "scene input", t);'
fault "no cover on a screen but the first" src/udev.rs '        let input = scene_input!(self, screen, pointer);
        crate::cost::step(input.cost, "scene input", t);' '        let mut input = scene_input!(self, screen, pointer);
        if screen != ScreenId::FIRST { input.cover = None; }
        crate::cost::step(input.cost, "scene input", t);'
fault "locked is said before a new screen is covered" src/lock.rs '        self.there |= screen.bit();
' ''
echo "=== end"
