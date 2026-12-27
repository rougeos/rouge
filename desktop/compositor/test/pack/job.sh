# The speed trial's fourth pack (README.md), made by a hosted job (public) and tried there: built where
# the C library is old enough for the machines it goes to. Run from kit/.
# The job has no card: what is tried there is the shared-memory way, and that the card's way says
# it cannot be had.
set -eo pipefail
T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
[ -n "$(ls "$D/rpms")" ] || dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
  libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm \
  libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
if [ ! -e "$D/root/done" ]; then
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  # A library link the packages leave dangling points at the copy in the image.
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
    usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
  touch done; cd "$T"
fi
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
export RUNE_CPU_FIRST=off
C=$T/desktop/compositor; W=$T/build/speed-trial; mkdir -p "$W"; cd "$C"
bad=0
# Smithay as cargo fetches it, copied and made to count its calls (test/stamps). The patch
# changes where one dependency comes from, so this build is not --locked; the others stay as the
# lock file has them.
cargo fetch --locked >"$W/fetch.log" 2>&1 || { tail -20 "$W/fetch.log"; exit 1; }
src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/git/checkouts/smithay-*/ffdc374)
python3 -I test/stamps/patch.py "$src" "$T"
cargo build --release --features stamps --bins --examples >"$W/build.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -40; exit 1; }
grep -E '^warning|^ *-->' "$W/build.log" || true
grep -E 'probe: [0-9]+ functions' "$W/build.log" || { echo "nothing was wrapped"; exit 1; }
P=$W/pack; S=$P/speed; rm -rf "${P:?}"; mkdir -p "$S/compositor/test/pack" "$S/compositor/target/examples"
cp target/release/rouge-compositor "$S/compositor/target/"
cp target/release/examples/probe-client "$S/compositor/target/examples/"
strip "$S/compositor/target/rouge-compositor" "$S/compositor/target/examples/probe-client"
cp test/headless-check.py "$S/compositor/test/"; cp test/pack/run.py "$S/compositor/test/pack/"; cp test/pack/{README.md,run.sh} "$S/"; chmod +x "$S/run.sh"
git -C "$T" rev-parse HEAD >"$S/commit"
name=speed-$(uname -m).tar.gz
tar -czf "$KIT_JOB_FILES/$name" -C "$P" speed; ls -l "$KIT_JOB_FILES"
echo "newest C library asked for: $(objdump -T "$S/compositor/target/rouge-compositor" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"
echo "== the pack tried here, away from the checkout"
rm -rf /var/tmp/try && mkdir -p /var/tmp/try && tar -xzf "$KIT_JOB_FILES/$name" -C /var/tmp/try
(unset XDG_RUNTIME_DIR; timeout 1500 /var/tmp/try/speed/run.sh --windows shm --fourth --seconds 6) >"$W/fourth.log" 2>&1 || true
grep -vE '^ {6}' "$W/fourth.log" | cut -c1-240
grep -A8 'the mean of a pass' "$W/fourth.log" | head -30 | cut -c1-240
grep -q '^THE END' "$W/fourth.log" && ! grep -q 'NOT AS MEANT' "$W/fourth.log" &&
  ! grep 'NOT MEASURED' "$W/fourth.log" | grep -qvE 'only [0-9]+ passes: not measured' &&
  grep -q 'long passes' "$W/fourth.log" && grep -q 'a pass with what came before it' "$W/fourth.log" || { tail -30 "$W/fourth.log"; bad=1; }
echo "== the fixed work's turns"
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/speed/run.sh --cores --windows shm --seconds 6) >"$W/cores.log" 2>&1 || true
grep -E '^== |THE WHOLE SPEED|by kind|^      (short|long)|long passes|stamps (on|off)|NOT|^THE END|the pass, the' "$W/cores.log" | cut -c1-230
grep -q '^THE END' "$W/cores.log" && ! grep -q 'NOT AS MEANT' "$W/cores.log" &&
  ! grep 'NOT MEASURED' "$W/cores.log" | grep -qvE 'only [0-9]+ passes: not measured' &&
  head -30 "$W/cores.log" | grep -q '^THE WHOLE SPEED' && grep -q 'by kind' "$W/cores.log" || { tail -30 "$W/cores.log"; bad=1; }
echo "== the fixed work, seen to be what is timed: four times as much of it, about four times as long"
spins() { grep -E '^      short' "$1" | head -1 | sed -E 's/^[^:]*: *[0-9]+; ([0-9.]+) .*/\1/'; }
one=(--cores --windows shm --seconds 2 --only every-6w-2560)
(unset XDG_RUNTIME_DIR; timeout 600 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/once.log" 2>&1 || true
(unset XDG_RUNTIME_DIR; export ROUGE_SPIN_TIMES=4; timeout 600 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/fourfold.log" 2>&1 || true
echo "arithmetic in a short pass, us: $(spins "$W/once.log") as meant, $(spins "$W/fourfold.log") with four times the work"
python3 -I -c 'import sys; a, b = map(float, sys.argv[1:]); sys.exit(not (a > 1 and 3 < b / a < 5))' "$(spins "$W/once.log")" "$(spins "$W/fourfold.log")" ||
  { tail -20 "$W/once.log" "$W/fourfold.log"; bad=1; }
echo "== the counts, seen to count: one flush planted in every pass"
one=(--fourth --windows shm --seconds 4 --only none-1w-5120)
flushes() { grep -oE 'a pass with what came before it: render passes [0-9.]+, flushes [0-9.]+' "$1" | head -1 | grep -oE '[0-9.]+$'; }
(unset XDG_RUNTIME_DIR; timeout 300 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/plain.log" 2>&1 || true
(unset XDG_RUNTIME_DIR; export ROUGE_STAMPS_PLANT=1; timeout 300 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/plant.log" 2>&1 || true
echo "flushes a pass: $(flushes "$W/plain.log") plain, $(flushes "$W/plant.log") planted"
python3 -I -c 'import sys; a, b = map(float, sys.argv[1:]); sys.exit(not 0.9 < b - a < 1.1)' "$(flushes "$W/plain.log")" "$(flushes "$W/plant.log")" ||
  { tail -20 "$W/plain.log" "$W/plant.log"; bad=1; }
echo "== the stamps, seen to be missed when they are off"
sed -i 's/env\["ROUGE_STAMPS"\] = "1"/pass/' /var/tmp/try/speed/compositor/test/pack/run.py
(unset XDG_RUNTIME_DIR; timeout 300 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/off.log" 2>&1 || true
grep "STAMPS ARE NOT AS MEANT" "$W/off.log" || { echo "it did not say so"; tail -20 "$W/off.log"; bad=1; }
echo "JOB: bad=$bad"
exit $bad
