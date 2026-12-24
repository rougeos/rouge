#!/bin/bash
# T1511, a trial on this branch only: run on the hosted runner itself (terminals and a login
# service). Builds the compositor as it was and as it is, and takes a virtual card away under each.
set -u
out=$PWD/build/job-files; mkdir -p "$out"
say() { echo "== $*" | tee -a "$out/verdict.txt"; }
top=$PWD; comp=$top/desktop/compositor; udev=$comp/src/udev.rs
BASE=a059092e4

os/tools/ci-apt-install --no-install-recommends pkg-config libseat-dev libinput-dev libudev-dev libdrm-dev libgbm-dev \
  libxkbcommon-dev libpixman-1-dev libwayland-dev libegl1 libgles2 libegl-mesa0 libgl1-mesa-dri kbd >"$out/apt.log" 2>&1 || say "APT FAILED"
export PATH=$HOME/.cargo/bin:$PATH
cd "$comp"
rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install >/dev/null 2>&1

build() { # build NAME: the compositor from the sources as they are now
  if cargo build -q --locked --profile checked --bin rouge-compositor >"$out/build-$1.log" 2>&1; then
    cp target/checked/rouge-compositor "$out/../bin-$1"
  else say "BUILD $1 FAILED"; tail -30 "$out/build-$1.log"; fi
}
cp "$udev" "$out/../udev.rs.new"
build new
cargo build -q --locked --profile checked --bins --examples >"$out/examples.log" 2>&1 || say "EXAMPLES FAILED"
cargo test -q --locked --profile checked --bins >"$out/test.log" 2>&1; say "unit tests, exit $?"
grep -E 'test result|panicked|FAILED' "$out/test.log" | tee -a "$out/verdict.txt"
rustup component add clippy >/dev/null 2>&1
cargo clippy --locked --release --all-targets -- -D warnings >"$out/clippy.log" 2>&1; say "clippy, exit $?"
python3 -I test/headless-check.py --renderer pixman --only run,session_ready --target target/checked >"$out/headless.log" 2>&1; say "headless steps run,session_ready, exit $?"
tail -1 "$out/headless.log" | tee -a "$out/verdict.txt"
# The faults: no wait; a wait that does not hear the order to end.
sed -i 's/const CARD_COMES: Duration = Duration::from_secs(10);/const CARD_COMES: Duration = Duration::ZERO;/' "$udev"
git diff --quiet "$udev" && say "THE FAULT nowait DID NOT GO IN"
build nowait
cp "$out/../udev.rs.new" "$udev"
sed -i '/crate::session::on_signals(&wait.handle()/d' "$udev"
git diff --quiet "$udev" && say "THE FAULT deaf DID NOT GO IN"
build deaf
cp "$out/../udev.rs.new" "$udev"
cd "$top"

sudo modprobe vkms create_default_dev=0 || sudo modprobe vkms || say "NO VKMS"
mountpoint -q /sys/kernel/config || sudo mount -t configfs none /sys/kernel/config
before=$(ls /dev/dri/card* 2>/dev/null || true)
d=/sys/kernel/config/vkms/trial; sudo mkdir "$d"
sudo mkdir "$d/crtcs/c" "$d/planes/p" "$d/encoders/e" "$d/connectors/n"
echo 1 | sudo tee "$d/planes/p/type" >/dev/null
sudo ln -s "$d/crtcs/c" "$d/planes/p/possible_crtcs"; sudo ln -s "$d/crtcs/c" "$d/encoders/e/possible_crtcs"
sudo ln -s "$d/encoders/e" "$d/connectors/n/possible_encoders"
echo 1 | sudo tee "$d/enabled" >/dev/null; sleep 2
card() { comm -13 <(echo "$before" | sort) <(ls /dev/dri/card* | sort) | head -1; }
say "kernel $(uname -r), virtual card $(card)"
# The runner's own card goes, so that the rounds with no card have none.
for c in /sys/class/drm/card[0-9]; do
  [ "/dev/dri/${c##*/}" = "$(card)" ] && continue
  dev=$(readlink -f "$c/device"); driver=$(readlink -f "$dev/driver")
  say "unbinding the runner's ${c##*/}, driver ${driver##*/}"
  echo "${dev##*/}" | sudo tee "$driver/unbind" >/dev/null || say "NOT UNBOUND"
done
sudo udevadm settle; say "cards now: $(echo /dev/dri/card*)"
t=$top/desktop/compositor/test/handover/handover-trial.py
for bin in new nowait deaf; do
  say "the trial with the $bin compositor"
  sudo install -Dm755 "$out/../bin-$bin" /usr/libexec/rouge-compositor
  sudo timeout 280 python3 -I "$t" --gone "$d" --card "$(card)" >"$out/trial-$bin.txt" 2>&1; say "exit $?"
  cat "$out/trial-$bin.txt"
  grep -E '^The card goes|^A start|it ended|IT DID NOT|started again|PAUSED|is paused|FAILED|rounds failed|NOT TRIED|NOT READY|READY [0-9]|order to end' "$out/trial-$bin.txt" >>"$out/verdict.txt"
done

sudo dmesg | grep -iE 'vkms|drm|BUG|WARNING|Oops' | tail -20 >"$out/dmesg.txt"
say "kernel complaints: $(grep -cE 'BUG:|WARNING:|Oops' "$out/dmesg.txt")"
sudo chown -R "$(id -u)" "$out"
say "end of the script"
