# Builds what orca-walk.py needs, fetches Orca into a folder of its own (nothing is installed) and walks
# the places given, each in a process of its own (T2602). For a hosted job, from kit/:
#   kit/tests/tools/remote start --hosted --rust BRANCH -- 'bash tests/tools/orca-walk.sh all'
K=$(pwd); T=$(git rev-parse --show-toplevel); CLI=$K/packages/cli/node/cli.mjs
places=${*:-all}
[ "$places" = all ] && places="bluetooth bar column wifi launcher switcher notices question disk memory signin lock admin installer"
( set -e
  [ "${KIT_BUILT:-}" = yes ] || KIT_ADDON_FEATURES="test-hooks" crates/node-host/build-addon.sh
  mkdir -p target/addon
  [ -x target/release/vinput ] || cargo build --release -p vinput
  if [ ! -x target/addon/kit-system-fake-power ] || [ ! -x target/addon/kit-system-fake-units ]; then
    (cd system && cargo build --release --locked && install -m 755 target/release/kit-system target/release/kit-system-fake-{helper,units,power,player} ../target/addon/)
  fi ) > /tmp/addon.log 2>&1 || { grep -E "^error" -A8 /tmp/addon.log | head -40; tail -5 /tmp/addon.log; echo "FAIL build of kit"; exit 1; }
# The compositor's development libraries, unpacked in the job's folder (docs/remote.md).
D=$T/build/compositor-libs; mkdir -p "$D/rpms" "$D/root"
( set -e
  dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
  cd "$D/root"; for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  for l in usr/lib64/*.so*; do if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi; done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
) > /tmp/libs.log 2>&1 || { tail -5 /tmp/libs.log; echo "FAIL the compositor's libraries"; exit 1; }
export LD_LIBRARY_PATH=$D/root/usr/lib64
if [ ! -x target/compositor/rouge-compositor ] || [ ! -x target/compositor/probe-client ]; then
  ( set -e
    export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig LIBRARY_PATH=$D/root/usr/lib64
    cd "$T/desktop/compositor"; cargo build --locked --profile checked --features test-hooks --bin rouge-compositor --example probe-client
    mkdir -p "$K/target/compositor"; cp target/checked/rouge-compositor target/checked/examples/probe-client "$K/target/compositor/"
  ) > /tmp/comp.log 2>&1 || { grep -E "^error" -A8 /tmp/comp.log | head -40; tail -5 /tmp/comp.log; echo "FAIL build of the compositor"; exit 1; }
fi
( set -e
  for a in shell lock installer; do (cd apps/$a && node "$CLI" build --entry src/main.tsx --css src/app.css --out dist/app.mjs); done
  (cd apps/shell && node "$CLI" build --entry test/app/wifiQuestionStays.tsx --css src/app.css --out dist/wifiQuestionStays.mjs)
  (cd apps/shell-controls/test/app && node "$CLI" build --entry bluetoothTile.tsx --css ../../../shell/src/app.css --out dist/bluetoothTile.mjs)
  (cd packages/components/test/app && node "$CLI" build --entry shell.tsx --css app.css --out dist/shell.mjs)
) > /tmp/apps.log 2>&1 || { tail -20 /tmp/apps.log; echo "FAIL build of the apps"; exit 1; }
# Orca from Fedora's own packages.
O=$T/build/orca; mkdir -p "$O/rpms" "$O/root" "$O/home"; P=$(python3 -c 'import sys; print("python%d.%d" % sys.version_info[:2])')
get() { rm -f "$O"/rpms/*; dnf -q -y --setopt=install_weak_deps=False --setopt=cachedir="$O/cache" download --resolve --destdir="$O/rpms" "$@" > /tmp/get.log 2>&1 || { echo "dnf: $*: $(tail -2 /tmp/get.log | tr '\n' ' ')"; return 1; }
  for r in "$O"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf - -C "$O/root" || return 1; done; }
get orca python3-gobject gtk3 gobject-introspection || { echo "BROKEN: no Orca"; exit 1; }
R=$O/root/usr; export ORCA=$R/bin/orca ORCA_HOME=$O/home
export PYTHONPATH=$R/lib/$P/site-packages:$R/lib64/$P/site-packages GI_TYPELIB_PATH=$R/lib64/girepository-1.0:/usr/lib64/girepository-1.0
export LD_LIBRARY_PATH=$R/lib64:$LD_LIBRARY_PATH XDG_DATA_DIRS=$R/share:/usr/share GSETTINGS_SCHEMA_DIR=$R/share/glib-2.0/schemas GDK_BACKEND=wayland PYTHONUNBUFFERED=1
G=$R/share/glib-2.0/schemas; mkdir -p "$G"; cp -n /usr/share/glib-2.0/schemas/*.xml "$G/" 2>/dev/null; glib-compile-schemas "$G" 2>/dev/null
for i in $(seq 14); do
  out=$(timeout 30 python3 "$ORCA" --version 2>&1)
  lib=$(grep -oE "Typelib file for namespace '[A-Za-z0-9]+'" <<< "$out" | tail -1 | cut -d"'" -f2); mod=$(grep -oE "No module named '[A-Za-z0-9_]+" <<< "$out" | tail -1 | cut -d"'" -f2)
  ns=$(grep -oE "Namespace [A-Za-z0-9]+ not available" <<< "$out" | tail -1 | cut -d' ' -f2); so=$(grep -oE "lib[A-Za-z0-9_.+-]+\.so[.0-9]*: cannot open" <<< "$out" | tail -1 | cut -d: -f1)
  if [ -n "$lib$ns" ]; then get "typelib(${lib:-$ns})" || break; elif [ -n "$mod" ]; then get "python3dist($mod)" || break; elif [ -n "$so" ]; then get "$so()(64bit)" || break; else break; fi
done
echo "Orca: $(tail -1 <<< "$out" | cut -c1-200)"
eval "$(tests/lib/session.sh start 1 pixman assistive)"
rc=0; n=0
for place in $places; do
  timeout 420 python3 tests/tools/orca-walk.py "$place" 2>/tmp/walk.err | cut -c1-900 | tee /tmp/walk.out
  grep -q "^WALKED: 1 of 1" /tmp/walk.out && n=$((n + 1)) || { rc=1; echo "BROKEN $place"; tail -8 /tmp/walk.err | cut -c1-300; }
done
tests/lib/session.sh stop
echo "COUNT: $n places walked of $(echo $places | wc -w)"
[ $n -gt 0 ] || rc=1
exit $rc
