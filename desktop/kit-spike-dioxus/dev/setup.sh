#!/usr/bin/env bash
# Machine setup for the Dioxus Native spike: a Fedora 44 machine (tested on aarch64,
# an OrbStack machine with no GPU). Run once as a user with sudo.
set -euo pipefail

sudo dnf install -y \
  `# toolchain and native build deps` \
  gcc clang pkgconf-pkg-config fontconfig-devel freetype-devel libxkbcommon-devel \
  wayland-devel dbus-devel \
  `# headless compositor, screenshots, synthetic input for testing` \
  sway grim wtype wlrctl wlr-randr foot wayland-utils \
  `# software GPU: Mesa lavapipe (Vulkan) and llvmpipe (GL)` \
  mesa-vulkan-drivers mesa-dri-drivers vulkan-tools mesa-demos \
  `# input method` \
  fcitx5 fcitx5-chinese-addons fcitx5-configtool fcitx5-gtk \
  `# accessibility: AT-SPI bus, Python bindings for inspection, screen reader` \
  at-spi2-core at-spi2-atk python3-pyatspi python3-gobject orca dbus-daemon \
  `# fonts for the text tests` \
  google-noto-sans-fonts google-noto-sans-arabic-fonts google-noto-sans-hebrew-fonts \
  google-noto-sans-devanagari-fonts google-noto-sans-thai-fonts google-noto-sans-cjk-fonts \
  google-noto-color-emoji-fonts \
  `# data, container test, measurement, image checks` \
  sqlite podman jq sysstat procps-ng python3-pillow ImageMagick time

# Rootless podman (step 9) needs subordinate ids for the user.
if ! grep -q "^$USER:" /etc/subuid; then
  sudo usermod --add-subuids 200000-265535 --add-subgids 200000-265535 "$USER"
  podman system migrate
fi
# The step 9 runtime image (no GPU userspace in it).
podman build -t dx-spike-runtime "$(dirname "$0")/container"

# The Dioxus CLI (hot reload), prebuilt, matching the dioxus version in Cargo.lock.
# aarch64 only here; for x86_64 take the x86_64 asset of the same tag and pin its sum.
DX_TAG=v0.8.0-alpha.4
DX_SHA256=f471ae1f16f73e4c9cf54063b50b1ced65f9a424dd1bb36436ab6a46cf1cb1a2
mkdir -p "$HOME/.local/dx"
if [ ! -x "$HOME/.local/dx/dx" ]; then
  curl -sSLf -o "$HOME/.local/dx/dx.tar.gz" \
    "https://github.com/DioxusLabs/dioxus/releases/download/$DX_TAG/dx-$(uname -m)-unknown-linux-gnu.tar.gz"
  echo "$DX_SHA256  $HOME/.local/dx/dx.tar.gz" | sha256sum -c -
  tar -xzf "$HOME/.local/dx/dx.tar.gz" -C "$HOME/.local/dx"
fi

# Rust: rustup reads ../rust-toolchain.toml and installs the pinned toolchain.
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none
fi
