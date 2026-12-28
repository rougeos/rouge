#!/usr/bin/env bash
# A trial, never lands (T1922). Run from kit/ in a hosted job:
#   kit/trial-t1922/compositor.sh all STEP[,STEP]     unit tests, clippy, plain-check, the step on both renderers
#   kit/trial-t1922/compositor.sh apps [A,B]          real apps with text put into them (apps.py)
#   kit/trial-t1922/compositor.sh faults STEP NAME... the step green, then red with each fault (faults.py)
set -uo pipefail
here=$PWD/trial-t1922; T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput \
  mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null || { echo "BROKEN: the packages"; exit 9; }
cd "$D/root" || exit 9
for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
for l in usr/lib64/*.so*; do
  if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
done
sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
  usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
cd "$T/desktop/compositor" || exit 9
mode=$1 step=${2:-}; shift; shift || true
build() { cargo build --locked --profile checked --features test-hooks --bins --examples; }
if [ "$mode" = faults ]; then
  build || exit 9
  python3 -I "$here/faults.py" "$step" "$@"; exit
fi
if [ "$mode" = apps ]; then
  # With this word: everybody is offered it, whether a method was added or not.
  if [ "${1:-}" = offered-to-all ]; then
    python3 -c 'p = "src/globals.rs"; s = open(p).read(); o = "is_some_and(|c| c.takes_text)"; assert s.count(o) == 1; open(p, "w").write(s.replace(o, "is_some()"))' || exit 9
  fi
  if [ "${1:-}" = measure ]; then
    # Its marks of who connects, in the log, whatever is made of them.
    python3 - <<'PY' || exit 9
p = "src/toolkit.rs"; s = open(p).read()
for a, b in (("#[derive(Default)]\nstruct Marks {", "#[derive(Debug, Default)]\nstruct Marks {"),
             ("                    let (takes_text, leaves_accents) = (marks.takes_text(), marks.leaves_accents());\n", "                    let (takes_text, leaves_accents) = (marks.takes_text(), marks.leaves_accents());\n                    tracing::info!(\"CONNECTS {marks:?} in {took:?}\");\n")):
    assert s.count(a) == 1, a
    s = s.replace(a, b)
open(p, "w").write(s)
PY
  fi
  cargo build --locked --release --features test-hooks --bin rouge-compositor || exit 9
  cd "$T" || exit 9
  TOOLKITS_EXTRA=sdl2-compat sh desktop/compositor/test/toolkits/fetch.sh build/toolkits || exit 9
  ls build/toolkits/root/usr/lib64 | grep -i sdl
  E=build/toolkits/electron; mkdir -p "$E"; Z=electron-v45.8.2-linux-arm64.zip; U=https://github.com/electron/electron/releases/download/v45.8.2
  curl -sSfL -o "$E/$Z" "$U/$Z" && curl -sSfL -o "$E/sums" "$U/SHASUMS256.txt" && (cd "$E" && grep " \*$Z\$" sums | sha256sum -c - &&
    python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall("app")' "$Z" && chmod +x app/electron app/chrome_crashpad_handler) || exit 9
  if [ "${1:-}" = measure ]; then
    V=v46.0.0-beta.8; Z=electron-$V-linux-arm64.zip; U=https://github.com/electron/electron/releases/download/$V; N=build/toolkits/electron-newer; mkdir -p "$N"
    curl -sSfL -o "$N/$Z" "$U/$Z" && curl -sSfL -o "$N/sums" "$U/SHASUMS256.txt" && (cd "$N" && grep " \*$Z\$" sums | sha256sum -c - &&
      python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall("app")' "$Z" && chmod +x app/electron app/chrome_crashpad_handler) || exit 9
  fi
  cp "$here/trial.tsx" kit/apps/template/src/trial.tsx
  (cd kit/apps/template && node ../../packages/cli/node/cli.mjs build --entry src/trial.tsx --out dist/trial.mjs --css src/app.css) || exit 9
  if [ "${1:-}" = measure ]; then
    python3 -B "$here/apps.py" --root build/toolkits/root --compositor desktop/compositor/target/release/rouge-compositor --electron "$E/app/electron" --newer "$N/app/electron" --only "$step" --sequences ${2:+--$2}; exit
  fi
  if [ "${1:-}" = korean ] || [ "${1:-}" = after ]; then
    "$here/setup.sh" > build/t1922-setup.log 2>&1 || { tail -20 build/t1922-setup.log; exit 9; }
    set -- "--korean" build/t1922/root $([ "$1" = after ] && echo --after)
  else set -- ${1:+--none-only}; fi
  python3 -B "$here/apps.py" --root build/toolkits/root --compositor desktop/compositor/target/release/rouge-compositor --electron "$E/app/electron" ${step:+--only "$step"} "$@"; exit
fi
failed=0
says() { local what=$1; shift; "$@"; local s=$?; echo "== $what: exit $s"; [ $s = 0 ] || failed=1; }
says "unit tests" cargo test --locked --profile checked --features test-hooks --bins
says "clippy, with the checks' hooks" cargo clippy --locked --release --all-targets --features test-hooks -- -D warnings
says "clippy, for people" cargo clippy --locked --release --all-targets -- -D warnings
says "the build" build
for s in ${step//,/ }; do says "the step $s" python3 -I test/headless-check.py --renderer all --only "$s" --target target/checked; done
says "the build for people" cargo build --locked --profile checked --bin rouge-compositor --target-dir target/plain
says "plain-check" python3 -I test/plain-check.py --target target/plain/checked
echo "== all: $failed failed"; exit $failed
