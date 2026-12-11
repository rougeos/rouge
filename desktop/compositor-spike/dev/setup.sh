#!/usr/bin/env bash
# Recreates the build-and-test environment for the compositor spike.
#
# Target: a Fedora 44 machine (arm64 or x86_64) with no display and no GPU,
# for example an OrbStack machine:  orb create -a arm64 fedora:44 rouge-de-comp
# Run inside the machine as a normal user with sudo:  bash dev/setup.sh
set -euo pipefail

sudo dnf install -y --setopt=install_weak_deps=False \
  gcc gcc-c++ clang make pkgconf-pkg-config git curl \
  wayland-devel wayland-protocols-devel libxkbcommon-devel \
  pixman-devel mesa-libEGL-devel mesa-libgbm-devel libdrm-devel \
  mesa-dri-drivers mesa-libEGL mesa-libGLES libglvnd-devel \
  libseat-devel libinput-devel systemd-devel \
  dbus-daemon dbus-tools \
  foot gnome-calculator gnome-text-editor gtk4 gtk4-devel podman \
  weston weston-demo wl-clipboard \
  python3 python3-pillow procps-ng sysstat strace perf \
  dejavu-sans-fonts dejavu-sans-mono-fonts adwaita-icon-theme \
  xkeyboard-config

# Rootless Podman (cloud check) needs subordinate UID/GID ranges for this user.
if ! grep -q "^$(id -un):" /etc/subuid 2>/dev/null; then
  sudo usermod --add-subuids 100000-165535 --add-subgids 100000-165535 "$(id -un)"
  podman system migrate || true
fi

# Rust: the toolchain version itself is pinned in rust-toolchain.toml;
# rustup installs it on the first cargo invocation in this directory.
if ! command -v rustup >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
fi
echo "Done. Run 'source ~/.cargo/env' then 'cargo build --release' in desktop/compositor-spike."
