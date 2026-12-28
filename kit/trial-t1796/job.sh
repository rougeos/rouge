# T1796 trial 5c (never lands): run from kit/ in a hosted job. ONLY, LAYOUT from the command.
set -uo pipefail
(
T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
cd "$D/root"
for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
for l in usr/lib64/*.so*; do
  if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
done
sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
)
# T2376: such a layout alone, as it was, where TRIAL_ALONE is set.
python3 - <<'PY' || exit 9
p = "../desktop/compositor/src/layout.rs"
s = open(p).read()
a = "fn has_latin_letters(keymap: &xkb::Keymap) -> bool {\n"
assert s.count(a) == 1
open(p, "w").write(s.replace(a, a + "    if std::env::var_os(\"TRIAL_ALONE\").is_some() {\n        return true;\n    }\n"))
PY
T=$(git rev-parse --show-toplevel); CL=$T/build/compositor-libs/root/usr
cd "$T/desktop/compositor" || exit 2
PKG_CONFIG_PATH=$CL/lib64/pkgconfig:$CL/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig LIBRARY_PATH=$CL/lib64 LD_LIBRARY_PATH=$CL/lib64 cargo build --locked -q --profile checked --features test-hooks --bins --examples || exit 2
cd "$T" || exit 2
TOOLKITS_EXTRA="kate konsole konsole-part xfce4-terminal foot xwayland-satellite xorg-x11-server-Xwayland xkbcomp" sh desktop/compositor/test/toolkits/fetch.sh build/toolkits || exit 2
R=build/toolkits/root
[ -d $R/usr/share/glib-2.0/schemas ] && glib-compile-schemas $R/usr/share/glib-2.0/schemas >/dev/null 2>&1
E=build/toolkits/electron; mkdir -p "$E"; Z=electron-v45.8.2-linux-arm64.zip; U=https://github.com/electron/electron/releases/download/v45.8.2
curl -sSfL -o "$E/$Z" "$U/$Z" && curl -sSfL -o "$E/sums" "$U/SHASUMS256.txt" && (cd "$E" && grep " \*$Z\$" sums | sha256sum -c - &&
  python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall("app")' "$Z" && chmod +x app/electron app/chrome_crashpad_handler) || exit 2
export LD_LIBRARY_PATH=$CL/lib64
# (The X server calls /usr/bin/xkbcomp; where the machine has none, the unpacked copy looks in a folder of the same length.)
[ -x /usr/bin/xkbcomp ] || { mkdir -p /tmp/xkb && ln -sf "$T/$R/usr/bin/xkbcomp" /tmp/xkb/xkbcomp && LC_ALL=C sed -i 's#/usr/bin#/tmp/xkb#g' $R/usr/bin/Xwayland; }
mkdir -p -m 1777 /tmp/.X11-unix
ls -l $R/usr/bin/Xwayland $R/usr/bin/xwayland-satellite | cut -c1-120
keys() { timeout 1500 python3 -u kit/trial-t1796/keys.py --root $R --compositor desktop/compositor/target/checked/rouge-compositor --probe desktop/compositor/target/checked/examples/probe-client --electron $E/app/electron "$@"; }
