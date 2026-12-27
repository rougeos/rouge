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
echo "== the cut's turns: the switch is seen to switch"
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/speed/run.sh --cut --windows shm --seconds 3) >"$W/cut.log" 2>&1 || true
grep -E '^== |^  run |NOT AS MEANT|NOT MEASURED|^THE END|to the card|the pass, the' "$W/cut.log" | cut -c1-200
grep -q '^THE END' "$W/cut.log" && ! grep -qE 'NOT AS MEANT' "$W/cut.log" &&
  ! grep 'NOT MEASURED' "$W/cut.log" | grep -qvE 'only [0-9]+ passes: not measured' &&
  grep -q 'cut 1 on' "$W/cut.log" || { tail -30 "$W/cut.log"; bad=1; }
echo "== and seen to be missed: a switch that is not taken is said"
sed -i 's/half=half)$/half=False)/' /var/tmp/try/speed/compositor/test/pack/run.py
(unset XDG_RUNTIME_DIR; timeout 600 /var/tmp/try/speed/run.sh --cut --windows shm --seconds 3 --only cut-3w-2560) >"$W/unswitched.log" 2>&1 || true
grep "THE SWITCH IS NOT AS MEANT" "$W/unswitched.log" | head -2 || { echo "it did not say so"; tail -20 "$W/unswitched.log"; bad=1; }
echo "== the two ways, recorded on the software painter"
python3 -I test/half/record.py target/release "$KIT_JOB_FILES" || bad=1
echo "JOB: bad=$bad"
exit $bad
