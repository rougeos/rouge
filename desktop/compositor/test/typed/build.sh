#!/usr/bin/env bash
# TRIAL ONLY (T1594). Builds the compositor and fetches the programs; then runs
# the python script named, with its arguments.
set -e
T=$(git rev-parse --show-toplevel); D=$T/build/compositor-libs
mkdir -p "$D/rpms" "$D/root"
[ -n "$(ls "$D/rpms")" ] || dnf download -q --setopt=cachedir="$D/cache" --destdir "$D/rpms" \
  libseat-devel libseat systemd-devel libinput-devel libinput mesa-libgbm-devel mesa-libgbm \
  libdrm-devel libevdev mtdev libwacom libgudev >/dev/null
if [ ! -e "$D/root/done" ]; then
  cd "$D/root"
  for r in "$D"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done
  for l in usr/lib64/*.so*; do
    if [ -L "$l" ] && [ ! -e "$l" ]; then t=$(readlink "$l"); [ -e "/usr/lib64/$t" ] && ln -sf "/usr/lib64/$t" "$l"; fi
  done
  sed -i "s|^prefix=/usr|prefix=$D/root/usr|; s|^libdir=/usr/lib64|libdir=$D/root/usr/lib64|; s|^includedir=/usr/include|includedir=$D/root/usr/include|" \
    usr/lib64/pkgconfig/*.pc usr/share/pkgconfig/*.pc 2>/dev/null || true
  touch done; cd "$T"
fi
(
  export PKG_CONFIG_PATH=$D/root/usr/lib64/pkgconfig:$D/root/usr/share/pkgconfig:/usr/lib64/pkgconfig:/usr/share/pkgconfig
  export LIBRARY_PATH=$D/root/usr/lib64 LD_LIBRARY_PATH=$D/root/usr/lib64
  cd "$T/desktop/compositor" && cargo build --release 2>&1 | grep -E "^(error|warning: unused)|^ *-->|Finished|could not" 
  test -x target/release/rouge-compositor
)
cd "$T"
export TOOLKITS_EXTRA="foot alacritty kitty konsole ptyxis xfce4-terminal SDL3 sdl2-compat vim-enhanced libreoffice-writer libreoffice-gtk3 dosbox-staging scummvm"
sh desktop/compositor/test/toolkits/fetch.sh build/toolkits
# Electron, the project's own release, and the framework's app with one field.
E=build/toolkits/electron; mkdir -p "$E"
if [ ! -x "$E/app/electron" ]; then
U=https://github.com/electron/electron/releases/download/v45.8.2
curl -sSfL -o "$E/electron-v45.8.2-linux-arm64.zip" "$U/electron-v45.8.2-linux-arm64.zip"
curl -sSfL -o "$E/sums" "$U/SHASUMS256.txt"
(cd "$E" && grep ' \*electron-v45.8.2-linux-arm64.zip$' sums | sha256sum -c - && python3 -c 'import zipfile;zipfile.ZipFile("electron-v45.8.2-linux-arm64.zip").extractall("app")' && chmod +x app/electron app/chrome_crashpad_handler)
fi
(cd kit/apps/template && node ../../packages/cli/node/cli.mjs build --entry src/typedTrial.tsx --out dist/typed.mjs --css src/app.css)
export LD_LIBRARY_PATH=$D/root/usr/lib64
script=$1; shift
python3 "desktop/compositor/test/typed/$script" --root build/toolkits/root --compositor desktop/compositor/target/release/rouge-compositor --electron "$E/app/electron" "$@"
