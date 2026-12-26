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
cargo clippy --locked --release --all-targets --features scanout-check -- -D warnings 2>&1 | grep -E "^(error|warning)" -A8 | head -30 || true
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
echo "=== fault: the thread's work is done on our own loop"
python3 -I - <<'PY'
path = "src/udev.rs"
text = open(path).read()
for old, new in (('std::thread::Builder::new().name("screens".into()).spawn(move || {', 'Ok::<(), std::io::Error>((move || {'),
                 ('            let _ = done.send(work(card));\n        });', '            let _ = done.send(work(card));\n        })());')):
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)
open(path, "w").write(text)
PY
build
timeout 600 python3 -I test/screens-check.py --target target/checked 2>&1 | grep -E '^(FAIL|UNJUDGED|PASS screens)' | head -20 || true
git checkout -q -- src/udev.rs
fault "a refusal while a screen is lit is a failure" src/udev.rs 'Err(e) if lighting.is_some() => {' 'Err(e) if false => {'
fault "a notice while the thread works is dropped" src/udev.rs 'if work.is_old {' 'if work.is_old && false {'
echo "=== fault: a screen lit behind another session is taken up (the unit test)"
sed -i 's/        _ if is_over => Lit::Drop,/        _ if is_over \&\& false => Lit::Drop,/' src/udev.rs
cargo test --locked --profile checked --features scanout-check --bins neither_taken_up 2>&1 | grep -E 'test result|panicked' | head -6 || true
git checkout -q -- src/udev.rs
echo "=== fault: screens are followed before the first frame (the unit test)"
sed -i 's/    own \&\& active \&\& !is_waiting/    own \&\& active \&\& (!is_waiting || own)/' src/udev.rs
cargo test --locked --profile checked --features scanout-check --bins main_ones_first_frame 2>&1 | grep -E 'test result|panicked' | head -6 || true
git checkout -q -- src/udev.rs
echo "=== end"
