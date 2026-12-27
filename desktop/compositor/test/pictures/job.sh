# The pack of README.md, made by a hosted job (public) and tried there. Run from kit/. The runner has
# no card, so its figures of the copy say nothing; what is seen is that it works.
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
C=$T/desktop/compositor; W=$T/build/picture-cost; mkdir -p "$W"; cd "$C"
cargo build --release ${LOCKED---locked} --example picture-cost >"$W/build.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -60; exit 1; }
grep -E '^warning|^ *-->' "$W/build.log" || true
cp Cargo.lock "$KIT_JOB_FILES/"
S=$W/pack/pictures; rm -rf "${W:?}/pack"; mkdir -p "$S"
cp target/release/examples/picture-cost "$S/"; strip "$S/picture-cost"
cp test/pictures/{README.md,run.sh} "$S/"; git -C "$T" rev-parse HEAD >"$S/commit"
name=pictures-$(uname -m).tar.gz
tar -czf "$KIT_JOB_FILES/$name" -C "$W/pack" pictures; ls -l "$KIT_JOB_FILES"
echo "newest C library asked for: $(objdump -T "$S/picture-cost" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"
objdump -p "$S/picture-cost" | grep NEEDED
echo "== the pack tried here, away from the checkout"
rm -rf /var/tmp/try && mkdir -p /var/tmp/try/cache && tar -xzf "$KIT_JOB_FILES/$name" -C /var/tmp/try
unset LD_LIBRARY_PATH
free -m | head -2
time XDG_CACHE_HOME=/var/tmp/try/cache timeout 1500 /var/tmp/try/pictures/run.sh ${TRY-}
[ -z "$(ls -A /var/tmp/try/cache)" ] && echo "nothing is left in the folder" || { ls -R /var/tmp/try/cache | head; exit 1; }
