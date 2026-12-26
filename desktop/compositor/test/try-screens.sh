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
  timeout 600 python3 -I test/screens-check.py --target target/checked 2>&1 | grep -E '^(FAIL|UNJUDGED|PASS screens)' | head -14 || true
  git checkout -q -- "$2"
}
fault "the others are never set up" src/udev.rs '            self.light_waiting();' ''
fault "every event is the main screen's" src/udev.rs 'heads => heads.iter().find(|h| h.found.crtc == crtc).map(|h| h.id),' 'heads => Some(heads[0].id),'
fault "the switch is not read" src/udev.rs 'let own = std::env::var(SCREENS).is_ok_and(|v| v == "all");' 'let own = false;'
fault "the switch is always on" src/udev.rs 'let own = std::env::var(SCREENS).is_ok_and(|v| v == "all");' 'let own = true;'
fault "each screen at the same place" src/backend.rs '.map(|r| r.loc.x + r.size.w).max().unwrap_or(0);
        output.change_current_state' '.map(|r| r.loc.x).max().unwrap_or(0);
        output.change_current_state'
echo "=== fault: apps are told no maker (the unit test)"
sed -i 's/make: said(&screen.maker),/make: said(""),/' src/backend.rs
cargo test --locked --profile checked --features scanout-check --bins monitors_maker 2>&1 | grep -E 'test result|panicked|left|right' | head -8 || true
git checkout -q -- src/backend.rs
echo "=== end"
