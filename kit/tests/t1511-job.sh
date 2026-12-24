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
git fetch -q --depth 20 origin kit/t1511-card-gone
git -C "$top" show "$BASE:desktop/compositor/src/udev.rs" >"$udev" || say "NO OLD udev.rs"
build old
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
t=$top/desktop/compositor/test/handover/handover-trial.py
for bin in old new; do
  say "the trial with the $bin compositor"
  sudo install -Dm755 "$out/../bin-$bin" /usr/libexec/rouge-compositor
  sudo timeout 280 python3 -I "$t" --gone "$d" --card "$(card)" >"$out/trial-$bin.txt" 2>&1; say "exit $?"
  cat "$out/trial-$bin.txt"
  grep -E '^The card goes|it ended|IT DID NOT END|started again|PAUSED|is paused|FAILED|rounds failed' "$out/trial-$bin.txt" >>"$out/verdict.txt"
done

sudo dmesg | grep -iE 'vkms|drm|BUG|WARNING|Oops' | tail -20 >"$out/dmesg.txt"
say "kernel complaints: $(grep -cE 'BUG:|WARNING:|Oops' "$out/dmesg.txt")"
sudo chown -R "$(id -u)" "$out"
say "end of the script"
