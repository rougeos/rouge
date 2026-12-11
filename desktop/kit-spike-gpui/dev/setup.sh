#!/usr/bin/env bash
# Machine setup for the GPUI kit spike, on a Fedora 44 (aarch64 or x86_64) machine
# with no GPU. Run as a normal user with sudo. Idempotent.
set -euo pipefail

sudo dnf install -y --setopt=install_weak_deps=False \
  gcc gcc-c++ clang lld cmake make pkgconf-pkg-config git perl python3 \
  wayland-devel libxkbcommon-devel libxkbcommon-x11-devel \
  libxcb-devel libX11-devel \
  fontconfig-devel freetype-devel openssl-devel alsa-lib-devel \
  vulkan-loader vulkan-loader-devel vulkan-tools mesa-vulkan-drivers mesa-dri-drivers \
  mesa-libEGL mesa-libGL mesa-libgbm \
  sway grim wlr-randr wtype wlrctl jq sqlite ImageMagick libxkbcommon-utils \
  dbus-daemon dbus-tools at-spi2-core python3-pyatspi python3-gobject gobject-introspection \
  fcitx5 fcitx5-configtool fcitx5-chinese-addons fcitx5-gtk \
  google-noto-sans-fonts google-noto-sans-arabic-fonts google-noto-sans-hebrew-fonts \
  google-noto-sans-cjk-fonts google-noto-sans-devanagari-fonts google-noto-sans-thai-fonts \
  google-noto-sans-mono-fonts \
  time procps-ng podman

# GPUI draws colour glyphs through swash, which reads COLRv0 and CBDT but not COLRv1, and
# Fedora 44 ships Noto Color Emoji only as COLRv1, so emoji come out blank. Add the CBDT
# build of the same font (SIL OFL 1.1), pinned by tag and checksum, for the current user,
# and keep the COLRv1 package off: with both installed, GPUI's fallback picks COLRv1.
sudo dnf remove -y google-noto-color-emoji-fonts >/dev/null 2>&1 || true
EMOJI="$HOME/.local/share/fonts/NotoColorEmoji-CBDT.ttf"
if [ ! -f "$EMOJI" ]; then
  mkdir -p "$(dirname "$EMOJI")"
  curl -sSLf -o "$EMOJI" https://github.com/googlefonts/noto-emoji/raw/v2.051/fonts/NotoColorEmoji.ttf
  echo "72a635cb3d2f3524c51620cdde406b217204e8a6a06c6a096ff8ed4b5fd6e27b  $EMOJI" | sha256sum -c -
  fc-cache -f >/dev/null
fi

# Rust toolchain manager; the toolchain itself is pinned by rust-toolchain.toml.
if ! command -v rustup >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal
fi
export PATH="$HOME/.cargo/bin:$PATH"
rustup toolchain install 1.100.0 --profile minimal

# Optional, for hot-patching (gpui's `hot-reload` feature talks to `dx serve --hot-patch`).
# The version must match the subsecond version gpui 0.3.0 depends on (0.7.10). The release
# binary is used, pinned by checksum; building it with `cargo install` takes an hour or more.
if [ "${WITH_DX:-1}" = 1 ] && [ ! -x "$HOME/.local/dx/dx" ]; then
  arch="$(uname -m)"
  sums="aarch64:8f1a17d3218700ffbe15e6540d936a178b2556fc801121a31082e3ba4ab9ef55"
  mkdir -p "$HOME/.local/dx" && cd "$HOME/.local/dx"
  curl -sSLf -O "https://github.com/DioxusLabs/dioxus/releases/download/v0.7.10/dx-$arch-unknown-linux-gnu.tar.gz"
  if [ "$arch" = aarch64 ]; then echo "${sums#aarch64:}  dx-$arch-unknown-linux-gnu.tar.gz" | sha256sum -c -; fi
  tar xzf "dx-$arch-unknown-linux-gnu.tar.gz"
  cd - >/dev/null
fi
