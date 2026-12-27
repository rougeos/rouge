# T2131, a trial: buffers made on a card are tried (the kernel's vgem, which this branch's kit-job.yml puts in the
# container), then the pack for a real machine (README.md) is made and tried. A hosted job, public. Run from kit/.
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
C=$T/desktop/compositor; W=$T/build/shown-trial; mkdir -p "$W"; cd "$C"
bad=0
cargo build --release --locked --features test-hooks --bins --examples >"$W/build.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -40; exit 1; }
grep -E '^warning|^ *-->' "$W/build.log" || true
B=$W/bin; mkdir -p "$B"
for p in picture read; do
  gcc -Wall -Wextra -Wno-unused-parameter -Wno-missing-field-initializers -O1 -g -o "$B/$p" "test/shown/$p.c" $(PKG_CONFIG_PATH= pkg-config --cflags --libs libpipewire-0.3)
done
ls -l /dev/kit-card; pipewire --version | sed -n 2,3p
echo "== a fence says when the card was done"
ROUGE_SHOWN_CARD=/dev/kit-card cargo test --release --locked --features test-hooks --bin rouge-compositor -- --ignored shown:: >"$W/fence.log" 2>&1 || bad=1
grep -E "^test |test result|panicked|ms from the end|^error" "$W/fence.log" || { tail -20 "$W/fence.log"; bad=1; }
echo "== the card's buffers, read by another program"
ROUGE_SHOWN_CARD=/dev/kit-card timeout 300 python3 -I test/shown/card-check.py target/release "$B" 2>&1 | cut -c1-260 || bad=1
echo "== the card is there and makes none"
ROUGE_SHOWN_CARD=/dev/kit-card timeout 300 python3 -I test/shown/card-check.py target/release "$B" --none-made 2>&1 | cut -c1-260 || bad=1
echo "== the same in plain memory"
timeout 300 python3 -I test/shown/card-check.py target/release "$B" --memory here 2>&1 | cut -c1-260 || bad=1
P=$W/pack; S=$P/shown; rm -rf "${P:?}"; mkdir -p "$S/compositor/test/pack" "$S/compositor/test/shown/pack" "$S/compositor/target/examples"
cp target/release/rouge-compositor "$S/compositor/target/"
cp target/release/examples/probe-client "$S/compositor/target/examples/"
strip "$S/compositor/target/rouge-compositor" "$S/compositor/target/examples/probe-client"
cp test/headless-check.py "$S/compositor/test/"; cp test/pack/run.py "$S/compositor/test/pack/"; cp test/shown/pack/run.py "$S/compositor/test/shown/pack/"
cp test/shown/pack/{README.md,run.sh} "$S/"; chmod +x "$S/run.sh"
git -C "$T" rev-parse HEAD >"$S/commit"
name=shown-$(uname -m).tar.gz
tar -czf "$KIT_JOB_FILES/$name" -C "$P" shown; ls -l "$KIT_JOB_FILES"
echo "newest C library asked for: $(objdump -T "$S/compositor/target/rouge-compositor" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"
echo "== the pack tried here, away from the checkout: small, and for a moment"
rm -rf /var/tmp/try && mkdir -p /var/tmp/try && tar -xzf "$KIT_JOB_FILES/$name" -C /var/tmp/try
for card in "" /dev/kit-card; do
  echo "-- the pictures' buffers: ${card:-plain memory}"
  (unset XDG_RUNTIME_DIR LD_LIBRARY_PATH; [ -z "$card" ] || export ROUGE_SHOWN_CARD=$card
   timeout 600 /var/tmp/try/shown/run.sh --windows shm --seconds 1 --size 1280x800) 2>&1 | cut -c1-420 || bad=1
  cp -r /var/tmp/try/shown/out "$KIT_JOB_FILES/out${card:+-card}"
done
echo "== the card's way with no card: it must say so and fail"
if (unset XDG_RUNTIME_DIR LD_LIBRARY_PATH; timeout 300 /var/tmp/try/shown/run.sh --seconds 1 --size 1280x800) >"$W/nocard.log" 2>&1; then echo "it did not fail"; bad=1; fi
grep -m1 "COULD NOT BE HAD" "$W/nocard.log" | cut -c1-220 || { tail -20 "$W/nocard.log"; bad=1; }
echo "== ended from outside: nothing of it stays"
(unset XDG_RUNTIME_DIR LD_LIBRARY_PATH; exec python3 -I /var/tmp/try/shown/compositor/test/shown/pack/run.py --windows shm --size 1280x800) >"$W/ended.log" 2>&1 & p=$!
sleep 8; pgrep -c rouge-composit || true; kill -TERM $p; wait $p || true; tail -1 "$W/ended.log"; sleep 1
if pgrep rouge-composit; then echo "a compositor stayed"; bad=1; fi
left=$(find /tmp /var/tmp -maxdepth 1 \( -name 'rouge-pack-*' -o -name 'pack.*' \) | wc -l); echo "left behind outside the pack: $left"; [ "$left" = 0 ] || bad=1
echo "JOB: bad=$bad"
exit $bad
