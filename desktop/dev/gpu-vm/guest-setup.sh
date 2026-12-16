#!/usr/bin/env bash
# Runs inside the guest as root (piped in by ./provision). Idempotent.
set -euxo pipefail
: "${GUEST_USER:?}" "${GUEST_REPO:?}"

# Packages: GPU userspace and test tools, stand-in compositors and clients,
# and a Rust toolchain's build dependencies. No desktop environment.
dnf -y install --skip-unavailable --setopt=install_weak_deps=False \
  qemu-guest-agent spice-vdagent \
  mesa-dri-drivers mesa-vulkan-drivers mesa-libEGL mesa-libgbm vulkan-loader vulkan-tools \
  mesa-demos egl-utils glmark2 vkmark kmscube drm-utils pciutils which \
  sway labwc weston foot grim wlr-randr seatd xorg-x11-server-Xwayland \
  vulkan-validation-layers \
  gcc gcc-c++ clang make cmake pkgconf-pkg-config git rsync \
  wayland-devel libxkbcommon-devel mesa-libgbm-devel libdrm-devel libinput-devel \
  systemd-devel libseat-devel fontconfig-devel freetype-devel \
  dejavu-sans-fonts google-noto-sans-fonts

# The app framework (kit/) and its canvas (kit/apps/canvas/dev/open): Node 26, the native
# module's build dependencies, and the test tools for checks inside the guest.
dnf -y install --skip-unavailable --setopt=install_weak_deps=False \
  nodejs26 nodejs26-npm dbus-devel at-spi2-core wtype python3 inotify-tools

systemctl enable --now qemu-guest-agent

# seatd lets the SSH user drive the DRM/KMS display and input without a
# logind seat session.
groupadd -f seat
usermod -aG seat,video,render,input "$GUEST_USER"
systemctl enable --now seatd || true

# Login shells (./ssh, ./run) find a running compositor automatically.
cat > /etc/profile.d/gpu-vm.sh <<'EOF'
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
if [ -z "${WAYLAND_DISPLAY:-}" ]; then
  for s in "$XDG_RUNTIME_DIR"/wayland-?; do
    [ -S "$s" ] && export WAYLAND_DISPLAY=${s##*/} && break
  done
fi
for s in "$XDG_RUNTIME_DIR"/sway-ipc.*.sock; do
  [ -S "$s" ] && export SWAYSOCK=$s && break
done
EOF

# A minimal sway configuration for the stand-in compositor.
mkdir -p /etc/gpu-vm
cat > /etc/gpu-vm/sway.config <<'EOF'
output * bg #3a2e5f solid_color
default_border pixel 2
bindsym Mod4+Return exec foot
bindsym Mod4+Shift+q kill
exec foot
EOF

# The host's repository, shared by UTM over VirtFS (9p) with the tag "share".
mkdir -p "$GUEST_REPO"
if ! grep -q "^share " /etc/fstab; then
  echo "share $GUEST_REPO 9p trans=virtio,version=9p2000.L,msize=524288,cache=loose,nofail,x-systemd.automount 0 0" >> /etc/fstab
  systemctl daemon-reload
fi
mount "$GUEST_REPO" 2>/dev/null || true

# Rust, for the project's own experiments (per user, under the guest's home).
if [[ ! -x /home/$GUEST_USER/.cargo/bin/cargo ]]; then
  sudo -u "$GUEST_USER" bash -c 'curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal'
fi
