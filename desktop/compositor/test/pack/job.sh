# The speed trial's pack (README.md), made by a hosted job (public) and tried there: built where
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
cargo build --release --locked --bins --examples >"$W/build.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -40; exit 1; }
grep -E '^warning|^ *-->' "$W/build.log" || true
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
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/speed/run.sh --windows shm --seconds 3) 2>&1 | cut -c1-220 || bad=1
echo "== the sharing's turns: the switch is seen to switch"
# A runner cannot draw eight blurs at 5K often enough to be measured: asked here are that the
# switch switches, that the smallest scene is measured, and that a scene with too few passes says so.
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/speed/run.sh --sharing --windows shm --seconds 2) >"$W/sharing.log" 2>&1 || true
grep -E '^== |blurs in shared steps|NOT AS MEANT|NOT MEASURED|^THE END' "$W/sharing.log" | cut -c1-200
grep -q '^THE END' "$W/sharing.log" && ! grep -qE 'NOT AS MEANT|sharing-1blur-2560: NOT MEASURED' "$W/sharing.log" &&
  ! grep 'NOT MEASURED' "$W/sharing.log" | grep -qvE 'only [0-9]+ passes: not measured' &&
  grep -q 'steps shared .*(blurs in shared steps: 3)' "$W/sharing.log" &&
  grep -q 'each on its own (blurs in shared steps: 0)' "$W/sharing.log" || { tail -30 "$W/sharing.log"; bad=1; }
echo "== windows as ours: what is covered is left out, and it is said when it is not"
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/speed/run.sh --ours --windows shm --seconds 2) >"$W/ours.log" 2>&1 || true
grep -E '^== |blurs in shared steps|left out as covered|NOT AS MEANT|NOT MEASURED|^THE END' "$W/ours.log" | cut -c1-200
grep -q '^THE END' "$W/ours.log" && ! grep -q 'NOT AS MEANT' "$W/ours.log" &&
  ! grep 'NOT MEASURED' "$W/ours.log" | grep -qvE 'only [0-9]+ passes: not measured' || { tail -30 "$W/ours.log"; bad=1; }
# One small scene, long enough for a runner to measure it: ours are mostly left out behind.
one=(--ours --windows shm --seconds 6 --only ours-3w-1blur-2560)
(unset XDG_RUNTIME_DIR; timeout 300 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/one.log" 2>&1 || true
grep -E 'left out as covered|NOT AS MEANT|NOT MEASURED' "$W/one.log" | cut -c1-200
[ "$(grep -c 'as ours: left out as covered' "$W/one.log")" = 2 ] && ! grep -qE 'NOT AS MEANT|NOT MEASURED' "$W/one.log" || { tail -30 "$W/one.log"; bad=1; }
# The same with nothing said to be opaque: it must say that the windows are not as meant.
sed -i '/what is opaque/d' /var/tmp/try/speed/compositor/test/pack/run.py
(unset XDG_RUNTIME_DIR; timeout 300 /var/tmp/try/speed/run.sh "${one[@]}") >"$W/open.log" 2>&1 || true
grep -E 'left out as covered|NOT AS MEANT' "$W/open.log" | cut -c1-200
grep -q 'NOT AS MEANT' "$W/open.log" || { echo "it did not say so"; tail -20 "$W/open.log"; bad=1; }
echo "== the third trial, whole: the switch is seen, and what a runner can measure is"
(unset XDG_RUNTIME_DIR; timeout 1500 /var/tmp/try/speed/run.sh --third --windows shm --seconds 10) >"$W/third.log" 2>&1 || true
grep -E '^== |^  run |our processor|one timer|LEFT OUT|NOT AS MEANT|NOT MEASURED|^THE END' "$W/third.log" | cut -c1-260
grep -q '^THE END' "$W/third.log" && ! grep -q 'NOT AS MEANT' "$W/third.log" &&
  ! grep 'NOT MEASURED' "$W/third.log" | grep -qvE 'only [0-9]+ passes: not measured' &&
  grep -q 'cut 1 on ' "$W/third.log" || { tail -30 "$W/third.log"; bad=1; }
echo "== cut 1 to look at"
cp test/pack/pictures.py /var/tmp/try/speed/compositor/test/pack/
(unset XDG_RUNTIME_DIR; cd /var/tmp/try/speed/compositor/test/pack && timeout 600 python3 pictures.py "$KIT_JOB_FILES") >"$W/pictures.log" 2>&1 || { tail -30 "$W/pictures.log"; bad=1; }
grep -E '^PICTURES' "$W/pictures.log" || bad=1
echo "== the card's way with no card: it must say so and fail"
if (unset XDG_RUNTIME_DIR; timeout 300 /var/tmp/try/speed/run.sh --seconds 3 --only 1w-0blur-2560) >"$W/nocard.log" 2>&1; then echo "it did not fail"; bad=1; fi
grep "COULD NOT BE HAD" "$W/nocard.log" | cut -c1-220 || { tail -20 "$W/nocard.log"; bad=1; }
echo "== a compositor that ends by itself (ended here, by us): the signal is named"
python3 -I - >"$W/ended.log" 2>&1 <<'END' || true
import importlib.util, os, signal
spec = importlib.util.spec_from_file_location("run", "/var/tmp/try/speed/compositor/test/pack/run.py")
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)
desktop = run.Desktop(run.SCENES[1], "shm")
os.kill(desktop.comp.pid, signal.SIGSEGV)
desktop.close()
print(run.Desktop.last_said[-1])
END
grep "ENDED BY ITSELF, with SIGSEGV; it had 3 windows" "$W/ended.log" || { tail -20 "$W/ended.log"; bad=1; }
echo "JOB: bad=$bad"
exit $bad
