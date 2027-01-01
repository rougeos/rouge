#!/usr/bin/env bash
# Inside the CI container, as root (kit/tests/ci/box.sh runs it): the packages, Node and, with
# --rust, the Rust toolchain of the build machine the suites pass on. Fedora 44, as there.
#   setup-fedora.sh [--rust]            everything: --install, then --user (no prepared image;
#                                       the remote build machine, kit/docs/remote.md)
#   setup-fedora.sh --install [--rust]  what goes in the prepared image (box.sh image): packages,
#                                       Node, Rust; nothing that depends on the runner
#   setup-fedora.sh --user              what each job does in a prepared image: the user `ci`
#                                       with the runner's uid (HOST_UID, HOST_GID), its profile
# This file is an input of the prepared image's tag (box.sh tag): a change here makes a new image.
set -euo pipefail
install=1 user=1 rust=
for a in "$@"; do
  case "$a" in
  --install) user= ;;
  --user) install= ;;
  --rust) rust=1 ;;
  *) echo "usage: $0 [--install|--user] [--rust]" >&2; exit 2 ;;
  esac
done
node_version=26.15.0
# SHA-256 of the official tarballs, from https://nodejs.org/dist/v26.15.0/SHASUMS256.txt.
declare -A node_sha=(
  [arm64]=9e5b85bcf94d014fa1790a3215f9d72974ad5832fa9f9b9459fa01d415fd30af
  [x64]=8cca2e7a67e8e7d21ba7929638b18c5ad1c77a3229c1105b687dd1522b7c3fc6
)
# The session (tests/lib/session.sh), its input tools and screenshots, the software GL and
# Vulkan stack, AT-SPI, the fonts the build machine has, Python with Pillow.
# GStreamer, for the video player's check (crates/video): the plugins of the formats that play, of
# those it refuses, and gst-launch-1.0, which makes its clips. PulseAudio with pactl, for the check of a
# video in a window (packages/components/test/video.py): the sound server that it plays into.
# `file` is what xdg-open asks for a file's kind; without it, it ends with status 3.
# python3-gobject-base is GLib for Python, for the desktop's file dialogs' check (part portal-dialogs).
# gobject-introspection has the DBus typelib that libatspi's needs, for a screen reader's own library
# (part row-order).
# xdg-desktop-portal is the portal's front end, for the folder dialog's check (part folder-choice-portal),
# which starts it by its path: its services' files are taken out below, so that no other check's bus
# starts it by itself.
pkgs=(sway wtype grim at-spi2-core dbus-daemon xdg-dbus-proxy glib2 xdg-utils file mesa-dri-drivers mesa-vulkan-drivers vulkan-loader
  python3 python3-pillow python3-gobject-base gobject-introspection xdg-desktop-portal fontconfig dejavu-sans-fonts google-noto-sans-fonts google-noto-color-emoji-fonts
  google-noto-sans-cjk-fonts google-noto-sans-arabic-fonts google-noto-sans-hebrew-fonts
  git jq procps-ng util-linux-core findutils coreutils gawk sed diffutils xz tar gzip zstd which time
  rsync curl ca-certificates shadow-utils libatomic libstdc++ openssl
  gstreamer1 gstreamer1-plugins-base gstreamer1-plugins-good gstreamer1-plugins-bad-free gstreamer1-plugin-libav pulseaudio pulseaudio-utils)
# What the renderer's build needs (the same -devel packages as the build machine).
[ -n "$rust" ] && pkgs+=(gcc gcc-c++ clang make perl rustup fontconfig-devel freetype-devel
  libxkbcommon-devel wayland-devel openssl-devel)

if [ -n "$install" ]; then
  echo "::group::dnf install"
  t=$(date +%s)
  # Bounded: a mirror slower than 256 KB/s for 20 s is dropped for the next one (a slow mirror
  # once held a job for 10 minutes), and a whole attempt is stopped after 5 minutes and made
  # once more: at most about 10 minutes, where a normal install takes under a minute. No docs.
  dnf_opts=(-y -q --setopt=install_weak_deps=False --setopt=tsflags=nodocs --setopt=minrate=262144
    --setopt=timeout=20 --setopt=retries=5 --setopt=max_parallel_downloads=10)
  timeout 300 dnf "${dnf_opts[@]}" install "${pkgs[@]}" \
    || { echo "dnf: attempt 1 failed or ran past 5 minutes; once more"; timeout 300 dnf "${dnf_opts[@]}" --refresh install "${pkgs[@]}"; }
  echo "dnf: $(( $(date +%s) - t )) s"
  echo "::endgroup::"
  rm -f /usr/share/dbus-1/services/org.freedesktop.portal.Desktop.service \
    /usr/share/dbus-1/services/org.freedesktop.portal.Documents.service \
    /usr/share/dbus-1/services/org.freedesktop.impl.portal.PermissionStore.service

  case "$(uname -m)" in aarch64) arch=arm64 ;; x86_64) arch=x64 ;; *) echo "unknown machine $(uname -m)" >&2; exit 1 ;; esac
  if [ "$(/opt/node/bin/node --version 2>/dev/null)" != "v$node_version" ]; then
    tarball=node-v$node_version-linux-$arch.tar.xz
    # Bounded: 20 s to connect, 2 minutes an attempt, an attempt slower than 100 KB/s for 30 s is
    # stopped, two more attempts: at most about 7 minutes; normally a few seconds.
    curl -sSLf --connect-timeout 20 --max-time 120 --speed-limit 102400 --speed-time 30 \
      --retry 2 --retry-delay 5 --retry-all-errors -o "/tmp/$tarball" "https://nodejs.org/dist/v$node_version/$tarball"
    echo "${node_sha[$arch]}  /tmp/$tarball" | sha256sum -c --quiet -
    mkdir -p /opt/node && tar -xJf "/tmp/$tarball" -C /opt/node --strip-components=1 && rm "/tmp/$tarball"
  fi

  if [ -n "$rust" ]; then
    # rustup from Fedora; the toolchain itself from kit/rust-toolchain.toml (mounted at /src),
    # under /opt so that it is in the image whatever the job's user; writable by every user, as
    # rustup may write its settings. Cargo's own home stays /cargo (the job's, carried between
    # runs with the renderer).
    t=$(date +%s)
    export RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo
    rustup-init -y -q --profile minimal --default-toolchain none --no-modify-path >/dev/null
    (cd /src/kit && /opt/cargo/bin/rustup toolchain install && /opt/cargo/bin/rustc --version)
    chmod -R a+rwX /opt/rustup
    echo "rust: $(( $(date +%s) - t )) s"
  fi

  cat >/etc/profile.d/kit-ci.sh <<'EOF'
export PATH=/opt/node/bin:/opt/cargo/bin:/cargo/bin:$PATH
export CARGO_HOME=/cargo RUSTUP_HOME=/opt/rustup
export CARGO_TERM_COLOR=never DO_NOT_TRACK=1 YARN_GLOBAL_FOLDER=/home/ci/.yarn-global
EOF
  # What the image need not carry.
  dnf clean all -q; rm -rf /var/cache/dnf /var/cache/libdnf5 /var/log/dnf* /tmp/* /usr/share/man/*
fi

if [ -n "$user" ]; then
  getent group "$HOST_GID" >/dev/null || groupadd -g "$HOST_GID" ci
  useradd -m -u "$HOST_UID" -g "$HOST_GID" ci
  cat /etc/fedora-release; sway --version; /opt/node/bin/node --version
  if [ -x /opt/cargo/bin/rustup ] && [ -f /src/kit/rust-toolchain.toml ]; then
    su - ci -c 'cd /src/kit && cargo --version && rustc --version'
  fi
fi
