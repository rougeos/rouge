#!/usr/bin/env bash
# Machine setup for the React-on-Rust spike.
# Target: a Fedora 44 machine (tested on an OrbStack arm64 machine; x86_64 checksums included).
# Installs distro packages, a pinned Rust toolchain (via rust-toolchain.toml), and pinned
# Node.js, Bun, Deno and LLRT binaries under /opt. Re-running is safe.
set -euo pipefail

NODE_VERSION=26.15.0
BUN_VERSION=1.4.5
RUSTUP_TOOLCHAIN_FILE="$(cd "$(dirname "$0")/.." && pwd)/rust-toolchain.toml"

case "$(uname -m)" in
  aarch64)
    NODE_ARCH=arm64; NODE_SHA=9e5b85bcf94d014fa1790a3215f9d72974ad5832fa9f9b9459fa01d415fd30af
    BUN_ARCH=aarch64; BUN_SHA=18656a3bf0ea5641f5796ae4213b75255579a70a0fded2f337933785568cdf84
    DENO_ARCH=aarch64; DENO_SHA=038787cef2029b4c8260abfea17bbfd7b7af2d62e023d4d629d0006848c36df1
    LLRT_ARCH=arm64; LLRT_SHA=c510e2366168288df1a9c91d44d50742228b905c4f98589082d96ce2913c83a7 ;;
  x86_64)
    NODE_ARCH=x64; NODE_SHA=8cca2e7a67e8e7d21ba7929638b18c5ad1c77a3229c1105b687dd1522b7c3fc6
    BUN_ARCH=x64; BUN_SHA=94559b3b528995a49452f9f2404cec74f2efd7d06e0a000a8cd214b02c3666eb
    DENO_ARCH=x86_64; DENO_SHA=96d071a7efe3104f3aab665ea4cfd7be8268a9b0e1ecdb4648b0108da91dd909
    LLRT_ARCH=x64; LLRT_SHA=0b4d15c05e43073b5884c3486705caa22a69276c09fb34e8475110dd8ee0c7d6 ;;
  *) echo "unsupported arch" >&2; exit 1 ;;
esac

# 1. Distro packages: compilers, Wayland/xkb/fontconfig headers, a headless compositor
#    (sway), a screenshot tool (grim), Mesa software drivers, fonts covering Latin,
#    Arabic, Hebrew and CJK, and AT-SPI for accessibility checks.
sudo dnf install -y --setopt=install_weak_deps=False \
  gcc gcc-c++ clang make pkgconf-pkg-config git curl unzip xz jq which time procps-ng \
  wayland-devel libxkbcommon-devel fontconfig-devel freetype-devel openssl-devel \
  sway grim wl-clipboard wtype mesa-dri-drivers mesa-vulkan-drivers vulkan-loader \
  dbus-daemon at-spi2-core \
  google-noto-sans-fonts google-noto-sans-arabic-fonts google-noto-sans-hebrew-fonts \
  google-noto-sans-cjk-fonts dejavu-sans-fonts

# 2. Rust, through rustup; the exact toolchain is pinned in rust-toolchain.toml.
if ! command -v rustup >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal
fi
# shellcheck disable=SC1091
source "$HOME/.cargo/env"
(cd "$(dirname "$RUSTUP_TOOLCHAIN_FILE")" && rustup show active-toolchain || rustup toolchain install)

# 3. Node.js, pinned and checksum-verified.
if [ ! -x "/opt/node-v${NODE_VERSION}/bin/node" ]; then
  tmp=$(mktemp -d)
  curl -sSfL -o "$tmp/node.tar.xz" "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-${NODE_ARCH}.tar.xz"
  echo "${NODE_SHA}  $tmp/node.tar.xz" | sha256sum -c -
  sudo mkdir -p "/opt/node-v${NODE_VERSION}"
  sudo tar -xJf "$tmp/node.tar.xz" -C "/opt/node-v${NODE_VERSION}" --strip-components=1
  rm -rf "$tmp"
fi

# 4. Bun, pinned and checksum-verified.
if [ ! -x "/opt/bun-v${BUN_VERSION}/bun" ]; then
  tmp=$(mktemp -d)
  curl -sSfL -o "$tmp/bun.zip" "https://github.com/oven-sh/bun/releases/download/bun-v${BUN_VERSION}/bun-linux-${BUN_ARCH}.zip"
  echo "${BUN_SHA}  $tmp/bun.zip" | sha256sum -c -
  unzip -q "$tmp/bun.zip" -d "$tmp"
  sudo mkdir -p "/opt/bun-v${BUN_VERSION}"
  sudo cp "$tmp/bun-linux-${BUN_ARCH}/bun" "/opt/bun-v${BUN_VERSION}/bun"
  rm -rf "$tmp"
fi

# 5. Deno and LLRT, only for the runtime comparison (not needed to build or run the spike).
DENO_VERSION=2.9.9
LLRT_VERSION=0.10.0-beta
if [ ! -x "/opt/deno-v${DENO_VERSION}/deno" ]; then
  tmp=$(mktemp -d)
  curl -sSfL -o "$tmp/deno.zip" "https://github.com/denoland/deno/releases/download/v${DENO_VERSION}/deno-${DENO_ARCH}-unknown-linux-gnu.zip"
  echo "${DENO_SHA}  $tmp/deno.zip" | sha256sum -c -
  sudo mkdir -p "/opt/deno-v${DENO_VERSION}" && sudo unzip -qo "$tmp/deno.zip" -d "/opt/deno-v${DENO_VERSION}"
  rm -rf "$tmp"
fi
if [ ! -x "/opt/llrt-v${LLRT_VERSION}/llrt" ]; then
  tmp=$(mktemp -d)
  curl -sSfL -o "$tmp/llrt.zip" "https://github.com/awslabs/llrt/releases/download/v${LLRT_VERSION}/llrt-linux-${LLRT_ARCH}.zip"
  echo "${LLRT_SHA}  $tmp/llrt.zip" | sha256sum -c -
  sudo mkdir -p "/opt/llrt-v${LLRT_VERSION}" && sudo unzip -qo "$tmp/llrt.zip" -d "/opt/llrt-v${LLRT_VERSION}"
  rm -rf "$tmp"
fi

cat <<EOF

Setup done. Add to your shell:
  export PATH=/opt/node-v${NODE_VERSION}/bin:/opt/bun-v${BUN_VERSION}:\$HOME/.cargo/bin:\$PATH
EOF
