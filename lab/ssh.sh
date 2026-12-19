#!/bin/bash
# Lab helper: a root shell over SSH on our TEST/dev image running on the lab
# machine.
#
# Since the dev image (task T216, os/docs/dev-image.md) the machine takes the
# lab's public key from a file on its ESP at every start, and keeps its SSH
# host key in the machine area, so nothing is typed after a restart:
#
#   lab/ssh.sh [CMD...]      ssh root@$(cat build/lab/host) [CMD...]
#   lab/ssh.sh install-key   once per disk: writes the lab's public key to the
#                            ESP (loader/credentials/rouge.dev.authorized_keys.cred),
#                            from where every later start takes it
#   lab/ssh.sh forget        forgets the machine's host key (after a new disk,
#                            a cleared TPM, or the first start of a dev image)
#   lab/ssh.sh bootstrap     the fallback, for an image without the dev door or
#                            a disk without the key: types, on the machine's
#                            console, the commands that install the lab's
#                            public key, start sshd and show the wired address;
#                            then read the address from a screenshot and write
#                            it to build/lab/host
#
# The host key is checked: the first connection records it in
# build/lab/known_hosts (accept-new) and a later change is refused, with the
# message below. LAB_SSH_HOSTKEY=off turns the check off (an image before the
# dev door, whose host key changes at every start).
#
# LAB_HOST and LAB_SSH_PORT override the host and port, LAB_SSH_KEY the key
# and LAB_KNOWN_HOSTS the host-key file, and LAB_TYPE names a command that
# types a line on the machine's console in place of the KVM (used to
# rehearse the lab scripts against the same image in QEMU, with a forwarded
# port and its serial console).
#
# The lab key pair lives under the gitignored build/lab/ssh/ (made with
# ssh-keygen if missing).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
key="${LAB_SSH_KEY:-$root/build/lab/ssh/id_ed25519}"
known="${LAB_KNOWN_HOSTS:-$root/build/lab/known_hosts}"
[ -f "$key" ] || { mkdir -p "$(dirname "$key")"; ssh-keygen -q -t ed25519 -N '' -C rouge-lab -f "$key"; }
host() { echo "${LAB_HOST:-$(cat "$root/build/lab/host")}"; }
port="${LAB_SSH_PORT:-22}"
hostkey_opts() {
  if [ "${LAB_SSH_HOSTKEY:-on}" = off ]; then
    echo "-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null"
  else
    mkdir -p "$(dirname "$known")"
    echo "-o StrictHostKeyChecking=accept-new -o UserKnownHostsFile=$known"
  fi
}
run_ssh() {
  # shellcheck disable=SC2046
  ssh -p "$port" -i "$key" -o IdentitiesOnly=yes $(hostkey_opts) \
    -o LogLevel=ERROR -o ConnectTimeout=10 -o ServerAliveInterval=15 "root@$(host)" "$@" && return 0
  rc=$?
  if [ "$rc" = 255 ] && [ "${LAB_SSH_HOSTKEY:-on}" != off ] && \
     ssh-keygen -F "$( [ "$port" = 22 ] && host || echo "[$(host)]:$port")" -f "$known" >/dev/null 2>&1; then
    echo "lab/ssh.sh: if the host key changed above, the disk was replaced, the TPM cleared or this is the" >&2
    echo "  first start of a dev image: check on the console (it prints 'rouge-dev: SSH host key ...')," >&2
    echo "  then run lab/ssh.sh forget" >&2
  fi
  return "$rc"
}
case "${1:-}" in
  bootstrap)
    pub=$(cat "$key.pub")
    line="mkdir -p -m 700 /root/.ssh && echo '$pub' >> /root/.ssh/authorized_keys && systemctl start sshd && clear && ip -4 -br addr && systemctl is-active sshd"
    if [ -n "${LAB_TYPE:-}" ]; then "$LAB_TYPE" "$line"; sleep 3; exit 0; fi
    # Release modifiers first: after the KVM's USB gadget is re-created a
    # Shift can stay held on the machine's side and garble the typing.
    for m in ShiftLeft ShiftRight ControlLeft AltLeft; do "$root/lab/kvm.sh" up "$m" >/dev/null; done
    "$root/lab/kvm.sh" type "$line"
    "$root/lab/kvm.sh" key Enter
    sleep 3
    "$root/lab/kvm.sh" shot ssh-bootstrap ;;
  install-key)
    # The public key only; plain text on the ESP is what the dev image reads
    # under this one name (os/docs/dev-image.md).
    pub=$(cat "$key.pub")
    run_ssh "set -e; esp=\$(bootctl --print-esp-path); d=\$esp/loader/credentials; mkdir -p \"\$d\";
      printf '%s\n' '$pub' > \"\$d/rouge.dev.authorized_keys.cred.new\"; mv \"\$d/rouge.dev.authorized_keys.cred.new\" \"\$d/rouge.dev.authorized_keys.cred\";
      sync -f \"\$d\"; ls -l \"\$d\"; echo 'installed: every start of this disk now takes the lab key'" ;;
  forget)
    h=$(host); [ "$port" = 22 ] || h="[$h]:$port"
    ssh-keygen -R "$h" -f "$known" ;;
  *)
    run_ssh "$@" ;;
esac
