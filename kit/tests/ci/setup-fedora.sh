#!/usr/bin/env bash
# Inside the CI container, as root (kit/tests/ci/box.sh start runs it): the packages, Node and,
# with --rust, the Rust toolchain of the build machine the suites pass on. Fedora 44, as there.
#   setup-fedora.sh [--rust]
set -euo pipefail
rust=; [ "${1:-}" = --rust ] && rust=1
node_version=26.15.0
# SHA-256 of the official tarballs, from https://nodejs.org/dist/v26.15.0/SHASUMS256.txt.
declare -A node_sha=(
  [arm64]=9e5b85bcf94d014fa1790a3215f9d72974ad5832fa9f9b9459fa01d415fd30af
  [x64]=8cca2e7a67e8e7d21ba7929638b18c5ad1c77a3229c1105b687dd1522b7c3fc6
)
# The session (tests/lib/session.sh), its input tools and screenshots, the software GL and
# Vulkan stack, AT-SPI, the fonts the build machine has, Python with Pillow.
pkgs=(sway wtype grim at-spi2-core dbus-daemon glib2 mesa-dri-drivers mesa-vulkan-drivers vulkan-loader
  python3 python3-pillow fontconfig dejavu-sans-fonts google-noto-sans-fonts google-noto-color-emoji-fonts
  google-noto-sans-cjk-fonts google-noto-sans-arabic-fonts google-noto-sans-hebrew-fonts
  git jq procps-ng util-linux-core findutils coreutils gawk sed diffutils xz tar gzip zstd which time
  rsync curl ca-certificates sudo shadow-utils libatomic libstdc++)
# What the renderer's build needs (the same -devel packages as the build machine).
[ -n "$rust" ] && pkgs+=(gcc gcc-c++ clang make perl rustup fontconfig-devel freetype-devel
  libxkbcommon-devel wayland-devel openssl-devel)
echo "::group::dnf install"
t=$(date +%s)
dnf -y -q --setopt=install_weak_deps=False install "${pkgs[@]}"
echo "dnf: $(( $(date +%s) - t )) s"
echo "::endgroup::"
cat /etc/fedora-release; sway --version

case "$(uname -m)" in aarch64) arch=arm64 ;; x86_64) arch=x64 ;; *) echo "unknown machine $(uname -m)" >&2; exit 1 ;; esac
tarball=node-v$node_version-linux-$arch.tar.xz
curl -sSLf --retry 3 -o "/tmp/$tarball" "https://nodejs.org/dist/v$node_version/$tarball"
echo "${node_sha[$arch]}  /tmp/$tarball" | sha256sum -c --quiet -
mkdir -p /opt/node && tar -xJf "/tmp/$tarball" -C /opt/node --strip-components=1 && rm "/tmp/$tarball"

getent group "$HOST_GID" >/dev/null || groupadd -g "$HOST_GID" ci
useradd -m -u "$HOST_UID" -g "$HOST_GID" ci
echo 'ci ALL=(ALL) NOPASSWD: ALL' >/etc/sudoers.d/ci
cat >/etc/profile.d/kit-ci.sh <<'EOF'
export PATH=/opt/node/bin:/cargo/bin:$PATH
export CARGO_HOME=/cargo RUSTUP_HOME=/home/ci/.rustup
export CARGO_TERM_COLOR=never DO_NOT_TRACK=1 npm_config_cache=/home/ci/.npm
EOF
node --version 2>/dev/null || /opt/node/bin/node --version

if [ -n "$rust" ]; then
  # rustup from Fedora; the toolchain itself from kit/rust-toolchain.toml.
  t=$(date +%s)
  su - ci -c 'set -e; rustup-init -y -q --profile minimal --default-toolchain none --no-modify-path >/dev/null
    cd /src/kit && rustup toolchain install && cargo --version && rustc --version'
  echo "rust: $(( $(date +%s) - t )) s"
fi
