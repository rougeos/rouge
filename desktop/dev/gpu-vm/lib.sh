# Shared settings for the GPU VM scripts. Sourced, not run.
# Every path is computed from the repository; nothing here is machine specific.

set -euo pipefail

GPU_VM_SCRIPTS=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

# The main checkout, also when the scripts run from a git worktree, so every
# worktree shares one VM and the VM files land in the main checkout's build/.
REPO_ROOT=$(cd "$(dirname "$(git -C "$GPU_VM_SCRIPTS" rev-parse --path-format=absolute --git-common-dir)")" && pwd)

VM_DIR=${ROUGE_VM_DIR:-$REPO_ROOT/build/vm}
VM_NAME=${ROUGE_VM_NAME:-rouge-gpu}
VM_BUNDLE=$VM_DIR/$VM_NAME.utm
VM_CPUS=${ROUGE_VM_CPUS:-6}
VM_MEMORY_MIB=${ROUGE_VM_MEMORY_MIB:-12288}
VM_DISK_GIB=${ROUGE_VM_DISK_GIB:-60}
SSH_PORT=${ROUGE_VM_SSH_PORT:-52222}
GUEST_USER=dev
# Where the shared repository appears inside the guest.
GUEST_REPO=/rouge

FEDORA_RELEASE=45
FEDORA_COMPOSE=1.4
FEDORA_IMAGE=Fedora-Cloud-Base-Generic-$FEDORA_RELEASE-$FEDORA_COMPOSE.aarch64.qcow2
FEDORA_CHECKSUM=Fedora-Cloud-$FEDORA_RELEASE-$FEDORA_COMPOSE-aarch64-CHECKSUM
FEDORA_URL=https://dl.fedoraproject.org/pub/fedora/linux/releases/$FEDORA_RELEASE/Cloud/aarch64/images

SSH_DIR=$VM_DIR/ssh
SSH_KEY=$SSH_DIR/id_ed25519

UTM_APP=/Applications/UTM.app
UTMCTL=$UTM_APP/Contents/MacOS/utmctl

log() { printf '[gpu-vm] %s\n' "$*" >&2; }
die() { printf '[gpu-vm] error: %s\n' "$*" >&2; exit 1; }

ssh_opts() {
  printf '%s\n' -F /dev/null -i "$SSH_KEY" -p "$SSH_PORT" \
    -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new \
    -o "UserKnownHostsFile=$SSH_DIR/known_hosts" -o LogLevel=ERROR \
    -o ConnectTimeout=5 -o ServerAliveInterval=15
}

guest_ssh() {
  local opts=()
  while IFS= read -r o; do opts+=("$o"); done < <(ssh_opts)
  ssh "${opts[@]}" "$GUEST_USER@127.0.0.1" "$@"
}

vm_status() {
  "$UTMCTL" status "$VM_NAME" 2>/dev/null || echo missing
}

# Whether UTM shows the VM's display in Retina mode ("native resolution": one guest pixel per
# Mac pixel): true or false.
vm_native_resolution() {
  /usr/libexec/PlistBuddy -c 'Print :Display:0:NativeResolution' "$VM_BUNDLE/config.plist" 2>/dev/null || echo false
}

# While the Mac's display is asleep, UTM's GL display path blocks QEMU
# ("spice: no gl-draw-done within one second" in the debug log) and the guest
# stops making progress. Declare user activity, which turns the display on
# for the normal display-sleep delay. Changes no setting.
wake_display() {
  caffeinate -u -t 1 >/dev/null 2>&1 || true
}

wait_for_ssh() {
  local timeout=${1:-300} start
  start=$(date +%s)
  until guest_ssh true 2>/dev/null; do
    wake_display
    if (( $(date +%s) - start > timeout )); then
      die "SSH did not come up within ${timeout}s"
    fi
    sleep 3
  done
}
