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
  timeout 600 python3 -I test/screens-check.py --target target/checked 2>&1 | grep -E '^(FAIL|UNJUDGED|PASS screens)' | head -30 || true
  git checkout -q -- "$2"
}
fault "no notice is read" src/udev.rs '                    state.sync_screens(true);' ''
fault "a screen that goes keeps its head" src/backend.rs 'Backend::Udev(_) => self.let_go_head(screen, false),' 'Backend::Udev(_) => {}'
fault "the last screen is not let go" src/backend.rs '        self.let_go_head(screen, true);
' ''
fault "a monitor that comes to none is not lit" src/udev.rs '                if let Err(e) = self.relight(d, self.scale(d), mode) {
                    tracing::warn!("{e}");
                }' '                let _ = d;'
fault "with one screen left every event is its own" src/udev.rs 'true => u.heads.iter().find(|h| h.found.crtc == crtc && h.screen.is_set_up()).map(|h| h.id),' 'true => match u.heads.as_slice() { [one] => Some(one.id), many => many.iter().find(|h| h.found.crtc == crtc).map(|h| h.id) },'
fault "the control socket removes a card screen" src/control.rs 'crate::backend::Backend::Headless(_) => state.remove_screen(screen),' 'crate::backend::Backend::Headless(_) | crate::backend::Backend::Udev(_) => state.remove_screen(screen),'
echo "=== end"
