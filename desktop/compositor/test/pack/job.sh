# T1729, the hosted job (public): the checks of the cut, the two builds, the pack made and tried.
# Run from kit/. CHECKS=all: also clippy, the unit tests, the faults and the count.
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
C=$T/desktop/compositor; W=$T/build/t1729; mkdir -p "$W"; cd "$C"
bad=0
if [ "${CHECKS:-}" = all ]; then
  echo "== clippy"
  rustup component add clippy 2>&1 | tail -1
  cargo clippy --locked --release --all-targets -- -D warnings 2>&1 | grep -E '^(warning|error)|^ *-->|Finished' || bad=1
  echo "== unit tests"
  cargo test --profile checked --locked --bins >"$W/unit.log" 2>&1 || bad=1
  grep -E 'test result|no_fences|panicked|FAILED|^error' "$W/unit.log" | head -20
  fault() { # fault NAME WANTED-LINE: the test must fail, with that line
    if cargo test --profile checked --locked --bins no_fences >"$W/fault.log" 2>&1; then echo "FAULT $1 NOT SEEN"; bad=1
    elif grep -q "$2" "$W/fault.log"; then echo "fault $1 seen: $(grep -m1 "$2" "$W/fault.log" | cut -c1-120)"
    else echo "FAULT $1: red for another reason"; tail -20 "$W/fault.log"; bad=1; fi
    git checkout -q src
  }
  sed -i 's/filter(|c| !matches!(c, Capability::Fencing))/filter(|_| true)/' src/backend.rs; git diff --quiet src && { echo "fault 1 not put"; exit 1; }
  fault fences-back 'the renderer makes fences'
  sed -i 's/crate::backend::gles_renderer(context)/unsafe { GlesRenderer::new(context) }/' src/udev.rs; git diff --quiet src && { echo "fault 2 not put"; exit 1; }
  fault own-renderer 'a renderer made with every capability'
fi
echo "== the two builds"
P=$W/pack; S=$P/fences; rm -rf "${P:?}"; mkdir -p "$S/compositor/test/pack"
for b in old new; do
  if [ "$b" = old ]; then sed -i 's/filter(|c| !matches!(c, Capability::Fencing))/filter(|_| true)/' src/backend.rs; git diff --quiet src && { echo "old not put"; exit 1; }; fi
  CARGO_TARGET_DIR=$W/$b cargo build --release --locked --bins --examples >"$W/$b.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/$b.log" | tail -40; exit 1; }
  git checkout -q src
  mkdir -p "$S/compositor/target/$b/examples"
  cp "$W/$b/release/rouge-compositor" "$S/compositor/target/$b/"
  cp "$W/$b/release/examples/probe-client" "$S/compositor/target/$b/examples/"
  strip "$S/compositor/target/$b/rouge-compositor" "$S/compositor/target/$b/examples/probe-client"
done
cmp -s "$S/compositor/target/old/rouge-compositor" "$S/compositor/target/new/rouge-compositor" && { echo "the two builds are one"; exit 1; }
cp test/headless-check.py "$S/compositor/test/"; cp test/pack/run.py "$S/compositor/test/pack/"; cp test/pack/{README.md,run.sh} "$S/"; chmod +x "$S/run.sh"
git -C "$T" rev-parse HEAD >"$S/commit"
tar -czf "$KIT_JOB_FILES/fences-$(uname -m).tar.gz" -C "$P" fences; ls -l "$KIT_JOB_FILES"
for f in "$S"/compositor/target/*/rouge-compositor; do echo "newest C library asked for: $(objdump -T "$f" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)"; done
echo "== the pack tried here, away from the checkout"
rm -rf /var/tmp/try && mkdir -p /var/tmp/try && tar -xzf "$KIT_JOB_FILES/fences-$(uname -m).tar.gz" -C /var/tmp/try
(unset XDG_RUNTIME_DIR; timeout 900 /var/tmp/try/fences/run.sh --seconds 4) 2>&1 | cut -c1-220 || bad=1
cp -r /var/tmp/try/fences/out "$KIT_JOB_FILES/out" || bad=1
if [ "${CHECKS:-}" = all ]; then
  echo "== the count tool"
  bash test/calls/job.sh 2>&1 | grep -E 'COUNTED|NOT COUNTED|^error|probe:|^planted|^shm-w3-b1-all|^shm-w3-b3-all|^shm-w6-b3-all' || bad=1
  git -C "$T" status --short -- desktop
fi
echo "JOB: bad=$bad"
exit $bad
