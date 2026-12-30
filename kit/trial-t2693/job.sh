#!/usr/bin/env bash
# A trial, never lands (T2693). Run from kit/ in a hosted job: kit/trial-t2693/job.sh APP [trial.py's options]
set -uo pipefail
here=$PWD/trial-t2693; T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
app=$1; shift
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
cd "$T/desktop/compositor" || exit 9
PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig \
  LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64 cargo build --locked --release --features test-hooks --bin rouge-compositor || exit 9
export LD_LIBRARY_PATH=$D/root/usr/lib64
cd "$T" || exit 9
case $app in
  xfce4-terminal) more=xfce4-terminal ;; konsole) more="konsole" ;; kgx) more=gnome-console ;; foot|alacritty|kitty) more=$app ;;
  sdl) more=sdl2-compat ;; office) more="libreoffice-writer libreoffice-gtk3 libreoffice-pyuno" ;; *) more= ;;
esac
TOOLKITS_EXTRA="$more" sh desktop/compositor/test/toolkits/fetch.sh build/toolkits >/dev/null || exit 9
E=build/toolkits/electron; extra=()
if [ "$app" = electron ]; then
  mkdir -p "$E"; Z=electron-v45.8.2-linux-arm64.zip; U=https://github.com/electron/electron/releases/download/v45.8.2
  curl -sSfL -o "$E/$Z" "$U/$Z" && curl -sSfL -o "$E/sums" "$U/SHASUMS256.txt" && (cd "$E" && grep " \*$Z\$" sums | sha256sum -c - &&
    python3 -I -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall("app")' "$Z" && chmod +x app/electron app/chrome_crashpad_handler) || exit 9
  extra=(--electron "$E/app/electron")
fi
if [ "$app" = ours ]; then
  cp "$here/trial.tsx" kit/apps/template/src/trial.tsx
  (cd kit/apps/template && node ../../packages/cli/node/cli.mjs build --entry src/trial.tsx --out dist/trial.mjs --css src/app.css) || exit 9
fi
timeout 2100 python3 -B "$here/trial.py" --app "$app" --root build/toolkits/root --compositor desktop/compositor/target/release/rouge-compositor "${extra[@]}" "$@"
echo "== exit $?"
