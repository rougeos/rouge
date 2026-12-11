#!/usr/bin/env bash
# Recreates the build/test environment for the kit spike inside a Fedora 44 (arm64 or x86_64) machine.
# Usage (from the host): orb create -a arm64 fedora:44 rouge-de-kit && orb -m rouge-de-kit bash desktop/kit-spike/dev/setup.sh
set -euxo pipefail

sudo dnf install -y \
  gcc gcc-c++ make pkgconf-pkg-config git clang \
  wayland-devel libxkbcommon-devel fontconfig-devel freetype-devel \
  dbus-devel \
  sway grim wtype jq python3 time procps-ng \
  google-noto-sans-fonts google-noto-sans-arabic-fonts google-noto-sans-cjk-fonts google-noto-naskh-arabic-fonts \
  google-noto-color-emoji-fonts dejavu-sans-fonts \
  fcitx5 fcitx5-chinese-addons fcitx5-configtool fcitx5-gtk dbus-daemon dbus-x11 \
  perf \
  mesa-vulkan-drivers vulkan-tools mesa-dri-drivers mesa-libEGL mesa-libGL \
  wlrctl ImageMagick \
  at-spi2-core python3-pyatspi python3-gobject orca \
  mold lld openssl-devel perl-FindBin perl-IPC-Cmd

# Rust toolchain manager (the toolchain version itself is pinned by rust-toolchain.toml).
if ! command -v rustup >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal
fi

# Hot-patching experiment (Dioxus's subsecond, used outside Dioxus): the dx CLI drives it.
if [ ! -x "$HOME/.cargo/bin/dx" ]; then
  "$HOME/.cargo/bin/rustup" toolchain install 1.100.1 --profile minimal
  "$HOME/.cargo/bin/cargo" +1.100.1 install dioxus-cli --version 0.7.12 --locked -j 3
fi
