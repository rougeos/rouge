#!/usr/bin/env bash
# Guest: install the test bed's packages and record versions.
# Run as root in the Fedora Cloud aarch64 guest.
set -euo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"

dnf -y -q install --skip-unavailable systemd-homed systemd-cryptsetup cryptsetup btrfs-progs tpm2-tools \
  flatpak podman bubblewrap NetworkManager NetworkManager-wifi wpa_supplicant bluez \
  fio time jq python3 strace kernel-modules-extra || true

systemctl enable --now systemd-homed.service

{
  echo "## versions ($(date -u +%FT%TZ))"
  grep PRETTY_NAME /etc/os-release
  echo "kernel: $(uname -r)"
  systemctl --version | head -1
  rpm -qf /usr/lib/systemd/systemd-homed; rpm -q cryptsetup btrfs-progs tpm2-tools flatpak podman bubblewrap crun \
    NetworkManager wpa_supplicant bluez fio
  flatpak --version
  podman --version
  bwrap --version
} | tee "$OUT/versions.txt"
