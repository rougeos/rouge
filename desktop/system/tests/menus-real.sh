#!/usr/bin/env bash
# The menus of an app of ours in a real Flatpak sandbox, behind its real bus filter, once, by hand (T2981):
# not a stage of a workflow. On one of GitHub's Ubuntu runners, which is thrown away after: it installs
# Flatpak (1.16 or later, which gives a sandbox its own Wayland socket) with its platform, builds what the
# desktop needs from this checkout, and runs menus-real.py. Takes some 25 minutes.
#
#   os/tools/hosted run --rust runner --task T2981 BRANCH -- 'bash desktop/system/tests/menus-real.sh'
#
# `FAULT=no-right` leaves out the right that a package asks for, and `FAULT=shut-gate` shuts the compositor's
# offer to apps in a sandbox: each is to be seen red.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$repo"
[ -n "${CI:-}" ] || { echo "menus-real: on a runner that is thrown away only: it installs packages" >&2; exit 2; }

os/tools/ci-apt-install --no-install-recommends flatpak xdg-dbus-proxy dbus-daemon python3-gi gir1.2-glib-2.0 \
  pkg-config build-essential clang perl libseat-dev libinput-dev libudev-dev libdrm-dev libgbm-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libpixman-1-dev libwayland-dev libegl1 libgles2 libegl-mesa0 libgl1-mesa-dri mesa-vulkan-drivers \
  libvulkan1 libfontconfig-dev libfreetype-dev libssl-dev git meson ninja-build libexpat1-dev
# Ubuntu's own Flatpak gives a sandbox the compositor's socket as it is. (ci-apt-install sets aside every
# source that is not Ubuntu's, so the newer one comes after it.)
sudo add-apt-repository -y ppa:flatpak/stable >/dev/null
sudo apt-get update -q >/dev/null
sudo timeout 300 apt-get install -y -q --no-install-recommends flatpak >/dev/null
sudo sysctl -q -w kernel.apparmor_restrict_unprivileged_userns=0
flatpak --version

version=$(cat .node-version)
case "$(uname -m)" in x86_64) arch=x64 ;; *) arch=arm64 ;; esac
mkdir -p build/node
curl -sSfL -o "build/node-v$version-linux-$arch.tar.xz" "https://nodejs.org/dist/v$version/node-v$version-linux-$arch.tar.xz"
curl -sSfL "https://nodejs.org/dist/v$version/SHASUMS256.txt" | grep " node-v$version-linux-$arch.tar.xz\$" | (cd build && sha256sum -c -)
tar -xJf "build/node-v$version-linux-$arch.tar.xz" -C build/node --strip-components=1
export PATH=$repo/build/node/bin:$PATH
tools/yarn install --immutable

if [ "${FAULT:-}" = shut-gate ]; then
  sed -i 's/("org_kde_kwin_appmenu_manager", All)/("org_kde_kwin_appmenu_manager", NotApps)/' desktop/compositor/src/globals.rs
  echo "menus-real: FAULT the gate shut"
fi
(cd desktop/compositor && cargo build --locked --profile checked -q --features test-hooks --bins --examples)
(cd desktop/system && cargo build --release --locked -q -p kit-system -p rouge-menus)
KIT_ADDON_FEATURES=test-hooks kit/crates/node-host/build-addon.sh
mkdir -p kit/target/compositor
cp desktop/compositor/target/checked/rouge-compositor kit/target/compositor/
cli=$repo/kit/packages/cli/node/cli.mjs
(cd desktop/apps/shell && node "$cli" build --entry src/main.tsx --css src/app.css --out dist/app.mjs)
(cd kit/packages/components/test/app && node "$cli" build --entry exportedMenus.tsx --css app.css --out dist/exportedMenus.mjs)

flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user --noninteractive flathub org.freedesktop.Platform//25.08 >/dev/null
# The reader knows a process behind a connection by the descriptor that the bus gives (dbus 1.15 and later),
# which Ubuntu 24.04's bus does not: the checks' buses are a newer one, built from its release's tag.
git clone -q --depth 1 --branch dbus-1.16.2 https://gitlab.freedesktop.org/dbus/dbus.git build/menus-real/dbus
meson setup --default-library=static -Dsystemd=disabled -Dmodular_tests=disabled -Ddoxygen_docs=disabled -Dxml_docs=disabled \
  --prefix="$repo/build/menus-real/bus" build/menus-real/dbus/_build build/menus-real/dbus >/dev/null
meson install -C build/menus-real/dbus/_build >/dev/null
export PATH=$repo/build/menus-real/bus/bin:$PATH
dbus-daemon --version

# The probe client, the other app's window, links the seat's and the input's libraries, which the platform has not
# on every processor.
mkdir -p build/menus-real/lib
for lib in libseat.so.1 libinput.so.10 libmtdev.so.1 libevdev.so.2 libwacom.so.9 libgudev-1.0.so.0; do
  [ ! -e "/usr/lib/$(uname -m)-linux-gnu/$lib" ] || cp -L "/usr/lib/$(uname -m)-linux-gnu/$lib" build/menus-real/lib/
done

# Two apps of the check's own, with the rights of one of ours: a window, the graphics card and, for the app
# whose menus are read, what its package asks for of the bus (kit/packages/cli/node/package.mjs).
right=$'\n[Session Bus Policy]\ncom.rougeos.Menus=see\n'
[ "${FAULT:-}" != no-right ] || { right=; echo "menus-real: FAULT the package asks for no right"; }
for app in org.example.Writer org.example.Intruder; do
  dir=$repo/build/menus-real/$app
  rm -rf "$dir"
  mkdir -p "$dir/files" "$dir/export"
  printf '[Application]\nname=%s\nruntime=org.freedesktop.Platform/%s/25.08\nsdk=org.freedesktop.Platform/%s/25.08\ncommand=true\n\n[Context]\nsockets=wayland;\ndevices=dri;\n%s' \
    "$app" "$(uname -m)" "$(uname -m)" "$right" > "$dir/metadata"
  flatpak build-export "$repo/build/menus-real/repo" "$dir" master >/dev/null
done
flatpak remote-add --user --if-not-exists --no-gpg-verify menus-real "$repo/build/menus-real/repo"
flatpak install --user --noninteractive menus-real org.example.Writer org.example.Intruder >/dev/null

MENUS_REPO=$repo python3 -I desktop/system/tests/menus-real.py
