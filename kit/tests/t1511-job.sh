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
grep -E 'test result|only_our_own|panicked|FAILED' "$out/test.log" | tee -a "$out/verdict.txt"
rustup component add clippy >/dev/null 2>&1
cargo clippy --locked --release --all-targets -- -D warnings >"$out/clippy.log" 2>&1; say "clippy, exit $?"
python3 -I test/headless-check.py --renderer pixman --only run,session_ready --target target/checked >"$out/headless.log" 2>&1; say "headless steps run,session_ready, exit $?"
tail -1 "$out/headless.log" | tee -a "$out/verdict.txt"

# The fault put into what decides: any card's removal is ours.
sed -i 's/matches!(event, UdevEvent::Removed { device_id } if \*device_id == card)/let _ = card; matches!(event, UdevEvent::Removed { .. })/' "$udev"
git diff --quiet "$udev" && say "THE FAULT DID NOT GO IN"
cargo test -q --locked --profile checked --bins only_our_own >"$out/test-fault.log" 2>&1; say "unit test with the fault (any removal is ours), exit $? (must not be 0)"
grep -E 'test result|panicked at|assertion failed' "$out/test-fault.log" | tee -a "$out/verdict.txt"

cp "$out/../udev.rs.new" "$udev"
git fetch -q --depth 1 origin "$(git -C "$top" ls-remote origin | awk -v b=$BASE 'index($1,b)==1{print $1; exit}')" 2>/dev/null \
  || git fetch -q --depth 20 origin kit/t1511-card-gone
git -C "$top" show "$BASE:desktop/compositor/src/udev.rs" >"$udev" || say "NO OLD udev.rs"
build old
# For the look made once the watch is there: a wait before the watch, with and without the look.
cp "$out/../udev.rs.new" "$udev"
sed -i 's/^\( *\)let cards = UdevBackend::new(/\1std::thread::sleep(Duration::from_secs(4));\n&/' "$udev"
git diff --quiet "$udev" && say "THE WAIT DID NOT GO IN"
build early
sed -i 's|if !Path::new(&format!("/sys/dev/char/{}:{}", libc::major(card), libc::minor(card))).exists() {|if false {|' "$udev"
grep -q 'if false {' "$udev" || say "THE LOOK WAS NOT TAKEN OUT"
build nolook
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

# The card taken away between its opening and the watch (the binaries that wait 4 s there).
cat >"$out/../early.py" <<'PY'
import importlib.util, os, shutil, sys, threading, time
spec = importlib.util.spec_from_file_location("trial", sys.argv[1]); t = importlib.util.module_from_spec(spec); spec.loader.exec_module(t)
binary, d, card = sys.argv[2:5]
shutil.rmtree(t.RUN, ignore_errors=True); os.makedirs(f"{t.RUN}/bin", mode=0o700); t.put(t.REPORT, "")
os.symlink(binary, f"{t.RUN}/bin/trial-first")
t.put(f"{t.RUN}/bin/systemctl", "#!/bin/sh\nexit 0\n"); os.chmod(f"{t.RUN}/bin/systemctl", 0o700)
back = t.active_vt()
c = t.Compositor("trial-first", t.FIRST, t.free_vt()); t.order_vt(c.vt); time.sleep(1)
def take():
    t.until(lambda: "the screen" in t.text(c.log) and "panel" in t.text(c.log), 15); time.sleep(1.5)
    t.put(f"{d}/enabled", "0"); print("the card taken away while it waits", flush=True)
th = threading.Thread(target=take); th.start(); said = c.start(card, "gradient"); th.join(); time.sleep(4)
print(f"start: {said}; then {c.show('ActiveState')}, {c.show('Result')}, {c.show('ExecMainStatus')}; says why: {'is gone: ending' in t.text(c.log)}")
for line in c.lines()[-6:]:
    print("   " + line)
t.out("systemctl", "stop", c.unit); t.order_vt(back); t.put(f"{d}/enabled", "1"); t.out("udevadm", "settle"); time.sleep(1)
PY
for bin in early nolook; do
  say "the card gone before the watch: $bin"
  sudo install -Dm755 "$out/../bin-$bin" /usr/libexec/rouge-compositor
  sudo timeout 120 python3 -I "$out/../early.py" "$t" /usr/libexec/rouge-compositor "$d" "$(card)" 2>&1 | tee -a "$out/verdict.txt"
done
sudo dmesg | grep -iE 'vkms|drm|BUG|WARNING|Oops' | tail -20 >"$out/dmesg.txt"
say "kernel complaints: $(grep -cE 'BUG:|WARNING:|Oops' "$out/dmesg.txt")"
sudo chown -R "$(id -u)" "$out"
say "end of the script"
