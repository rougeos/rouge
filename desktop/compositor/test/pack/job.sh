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
# The stamped build (T1803): Smithay as cargo fetches it, copied and made to count its calls
# (test/stamps). The patch changes where one dependency comes from, so this build is not --locked.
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
name=row-stamps-$(uname -m).tar.gz
tar -czf "$KIT_JOB_FILES/$name" -C "$P" speed; ls -l "$KIT_JOB_FILES"
echo "newest C library asked for: $(objdump -T "$S/compositor/target/rouge-compositor" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"
echo "== the pack tried here, away from the checkout"
rm -rf /var/tmp/try && mkdir -p /var/tmp/try && tar -xzf "$KIT_JOB_FILES/$name" -C /var/tmp/try
# (At 5K a runner may draw too few pictures: that says so.)
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/speed/run.sh --windows shm --seconds 5) >"$W/row.log" 2>&1 || true
cut -c1-200 "$W/row.log"
grep -q '^THE END' "$W/row.log" && ! grep -q '^== row-.*-2560: NOT MEASURED' "$W/row.log" &&
  ! grep '^== .*NOT MEASURED' "$W/row.log" | grep -qvE 'only [0-9]+ (passes|movements)' &&
  [ "$(grep -cE '^  (by part|shadows made)' "$W/row.log")" -ge 4 ] || bad=1
cp /var/tmp/try/speed/out/row.txt "$KIT_JOB_FILES/" || bad=1
echo "JOB: bad=$bad"
exit $bad
