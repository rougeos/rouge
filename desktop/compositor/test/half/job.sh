# Trial, not to land (T1803): a hosted job (public) that runs the blur steps with what is behind at
# half size, then with planted faults that must be caught. Run from kit/.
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
dnf install -y -q mesa-dri-drivers mesa-libEGL mesa-libGLES >/dev/null 2>&1 || echo "mesa not installed by dnf here"
C=$T/desktop/compositor; W=$T/build/half; mkdir -p "$W"; cd "$C"
out=${CARGO_TARGET_DIR:-target}/checked
bad=0
build() { cargo build --locked --profile checked --bins --examples >"$W/build.log" 2>&1 || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -40; exit 1; }; }
# check NAME STEPS: the steps named, on OpenGL ES; its counts told, and its failures.
check() {
  local rc=0
  timeout 900 python3 -I test/headless-check.py --renderer gles --only "$2" --target "$out" --pictures "$KIT_JOB_FILES/$1" >"$W/$1.log" 2>&1 || rc=$?
  echo "-- $1 ($2): exit $rc, $(grep -c '^PASS' "$W/$1.log" || true) passed, $(grep -c '^FAIL' "$W/$1.log" || true) failed, $(grep -c '^UNJUDGED' "$W/$1.log" || true) unjudged"
  grep -E '^(FAIL|UNJUDGED)' "$W/$1.log" | head -20 | cut -c1-260 || true
  return $rc
}
build
echo "== unit tests and clippy"
cargo test --locked --profile checked --bins >"$W/test.log" 2>&1 || { tail -30 "$W/test.log"; bad=1; }
grep -E '^test result' "$W/test.log" || bad=1
cargo clippy --locked --release --all-targets -- -D warnings >"$W/clippy.log" 2>&1 || { grep -vE '^ *(Compiling|Checking|Downloaded)' "$W/clippy.log" | tail -30; bad=1; }
echo "clippy: $(tail -1 "$W/clippy.log")"
mkdir -p "$KIT_JOB_FILES"/{off,on,f1,f2,f3,f4,f5}
echo "== as it would land, off by default"
check off half_behind,materials,blur_look,material_shared,card_times || { tail -15 "$W/off.log"; bad=1; }
grep -cE '^PASS' "$W/off.log" | grep -qv '^0$' || bad=1
grep -E '^PASS.*(half|moving a pixel|odd side)' "$W/off.log" | cut -c1-240 | head -60
cp src/blur.rs "$W/blur.rs.kept"; cp test/headless-check.py "$W/check.kept"
back() { cp "$W/blur.rs.kept" src/blur.rs; cp "$W/check.kept" test/headless-check.py; }
# plant FILE OLD NEW: one place, which must be there once.
plant() { python3 -I -c 'import sys; p, o, n = sys.argv[1:]; s = open(p).read(); assert s.count(o) == 1, (o, s.count(o)); open(p, "w").write(s.replace(o, n))' "$@"; }
echo "== every blur step with half size on from the start (nothing in them widened)"
plant src/blur.rs 'pub static HALF_BEHIND: AtomicBool = AtomicBool::new(false);' 'pub static HALF_BEHIND: AtomicBool = AtomicBool::new(true);'
# (material_shared turns it off again after each of its two half-size parts.)
python3 -I -c 'import sys; p = sys.argv[1]; s = open(p).read(); o = "told(\"set_material\", on=True, half=False)"; assert s.count(o) == 2, s.count(o); open(p, "w").write(s.replace(o, o.replace("False", "True")))' test/headless-check.py
build
check on materials,blur_look,material_shared,card_times || { tail -15 "$W/on.log"; bad=1; }
back
# A fault that must be caught: the step must fail, with a FAIL line that says what was meant.
# caught NAME STEP PATTERN
caught() {
  build
  check "$1" "$2" && { echo "NOT CAUGHT: $1"; bad=1; }
  grep -qE "^FAIL.*$3" "$W/$1.log" || { echo "NOT CAUGHT as meant: $1 (no FAIL with: $3)"; tail -15 "$W/$1.log"; bad=1; }
  cp "$W/$1.log" "$KIT_JOB_FILES/"
  back
}
echo "== fault 1: the viewport is not halved"
plant src/blur.rs 'gl.Viewport(0, 0, size.w, size.h);' ''
caught f1 half_behind 'the same to sight'
echo "== fault 2: not halved again after the renderer is used within a blurred window behind"
plant src/blur.rs '            keep_half(frame);
        }
        let saturating' '        }
        let saturating'
caught f2 half_behind 'the same to sight'
echo "== fault 3: an odd side is drawn at half size too"
plant src/blur.rs ' && region.w % 2 == 0 && region.h % 2 == 0' ''
caught f3 half_behind 'an odd side'
echo "== fault 4: the shared steps halve over the parts drawn at half size"
plant src/blur.rs 'for k in usize::from(is_half)..n {' 'for k in 0..n {'
caught f4 material_shared 'drawn at half size'
echo "== fault 5: the half size skips pixels instead of averaging them"
plant src/blur.rs '    let halving = is_half.then(|| Halving::new(size));
    let drawn = r.bind(&mut levels[usize::from(is_half)])' '    let halving = is_half.then(|| Halving::new(size));
    let _ = r.downscale_filter(if is_half { TextureFilter::Nearest } else { TextureFilter::Linear });
    let drawn = r.bind(&mut levels[usize::from(is_half)])'
caught f5 half_behind 'moving a pixel a frame: the picture changes by [0-9]+ of 255 at most, [1-9]'
build
cp "$W/off.log" "$W/on.log" "$KIT_JOB_FILES/"
echo "JOB: bad=$bad"
exit $bad
