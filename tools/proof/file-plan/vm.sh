#!/usr/bin/env bash
# Host-side driver for the file-plan proof VM (spec 04 section 14).
# Runs on an Apple Silicon Mac with Homebrew's qemu and swtpm. Everything it
# creates goes under build/proof-file-plan/ in the repository.
#
#   vm.sh prepare   make the disk, cloud-init seed, ssh key and UEFI vars
#   vm.sh start     start swtpm and QEMU (4 CPUs, 4 GB, hvf), in the background
#   vm.sh ssh ...   run a command in the guest as the admin user
#   vm.sh push F..  copy files into the guest's /opt/proof/
#   vm.sh stop      power the guest off and stop swtpm
#
# The base image is a stock Fedora Cloud aarch64 qcow2; pass its path in
# BASE_IMAGE when preparing (default: build/proof-file-plan/base.qcow2).
set -euo pipefail

REPO="$(cd "$(dirname "$0")/../../.." && pwd)"
W="$REPO/build/proof-file-plan"
SSH_PORT="${SSH_PORT:-2297}"
QEMU_SHARE="$(dirname "$(command -v qemu-system-aarch64)")/../share/qemu"
SSH_OPTS=(-i "$W/ssh/id_ed25519" -o UserKnownHostsFile="$W/ssh/known_hosts"
          -o StrictHostKeyChecking=accept-new -o ConnectTimeout=5 -p "$SSH_PORT")

cmd="${1:-}"; shift || true
case "$cmd" in
prepare)
  mkdir -p "$W"/{ssh,seed,tpm,logs,results}
  base="${BASE_IMAGE:-$W/base.qcow2}"
  [ -f "$W/ssh/id_ed25519" ] || ssh-keygen -q -t ed25519 -N "" -C proof -f "$W/ssh/id_ed25519"
  qemu-img create -f qcow2 -F qcow2 -b "$base" "$W/disk.qcow2" 60G
  cp "$QEMU_SHARE/edk2-arm-vars.fd" "$W/efivars.fd"
  cat > "$W/seed/meta-data" <<EOF
instance-id: proof-file-plan
local-hostname: proofvm
EOF
  cat > "$W/seed/user-data" <<EOF
#cloud-config
users:
  - name: admin
    uid: "900"
    groups: [wheel]
    sudo: "ALL=(ALL) NOPASSWD:ALL"
    shell: /bin/bash
    lock_passwd: true
    ssh_authorized_keys:
      - $(cat "$W/ssh/id_ed25519.pub")
ssh_pwauth: false
disable_root: true
EOF
  rm -f "$W/seed.iso"
  hdiutil makehybrid -quiet -iso -joliet -default-volume-name cidata -o "$W/seed.iso" "$W/seed"
  ;;
start)
  mkdir -p "$W/tpm/state"
  swtpm socket --tpm2 --tpmstate dir="$W/tpm/state" \
    --ctrl type=unixio,path="$W/tpm/swtpm-sock" \
    --log file="$W/logs/swtpm.log",level=1 --daemon --pid file="$W/tpm/swtpm.pid"
  sleep 1
  nohup qemu-system-aarch64 \
    -machine virt,accel=hvf,gic-version=3 -cpu host -smp 4 -m 4096 \
    -drive if=pflash,format=raw,readonly=on,file="$QEMU_SHARE/edk2-aarch64-code.fd" \
    -drive if=pflash,format=raw,file="$W/efivars.fd" \
    -drive if=virtio,format=qcow2,file="$W/disk.qcow2",cache=writeback,discard=unmap \
    -drive if=virtio,format=raw,readonly=on,file="$W/seed.iso" \
    -netdev user,id=n0,hostfwd=tcp:127.0.0.1:${SSH_PORT}-:22 -device virtio-net-pci,netdev=n0 \
    -chardev socket,id=chrtpm,path="$W/tpm/swtpm-sock" \
    -tpmdev emulator,id=tpm0,chardev=chrtpm -device tpm-tis-device,tpmdev=tpm0,ppi=off \
    -device virtio-rng-pci \
    -display none -serial file:"$W/logs/serial.log" -monitor unix:"$W/qemu-monitor.sock",server,nowait \
    -pidfile "$W/qemu.pid" > "$W/logs/qemu.log" 2>&1 &
  echo "started; ssh port $SSH_PORT"
  ;;
ssh)
  exec ssh "${SSH_OPTS[@]}" admin@127.0.0.1 "$@"
  ;;
push)
  ssh "${SSH_OPTS[@]}" admin@127.0.0.1 "sudo mkdir -p /opt/proof"
  for f in "$@"; do
    scp -q -i "$W/ssh/id_ed25519" -o UserKnownHostsFile="$W/ssh/known_hosts" -P "$SSH_PORT" "$f" admin@127.0.0.1:/tmp/
    ssh "${SSH_OPTS[@]}" admin@127.0.0.1 "sudo mv /tmp/$(basename "$f") /opt/proof/ && sudo chmod +x /opt/proof/$(basename "$f")"
  done
  ;;
stop)
  ssh "${SSH_OPTS[@]}" admin@127.0.0.1 "sudo systemctl poweroff" || true
  for i in $(seq 60); do [ -f "$W/qemu.pid" ] && kill -0 "$(cat "$W/qemu.pid")" 2>/dev/null || break; sleep 1; done
  [ -f "$W/tpm/swtpm.pid" ] && kill "$(cat "$W/tpm/swtpm.pid")" 2>/dev/null || true
  ;;
*) echo "usage: $0 prepare|start|ssh|push|stop" >&2; exit 2 ;;
esac
