#!/bin/bash
# Lab helper: a root shell over SSH on our TEST image running on the lab
# machine. The test image logs root in on the screen (tty1) but has no SSH
# key and keeps /etc and /root in memory, so after every boot the key is put
# in again by typing through the KVM:
#
#   lab/ssh.sh bootstrap     types, on the machine's console, the commands that
#                            install the lab's public key, start sshd and show
#                            the wired address; then read the address from a
#                            screenshot and write it to build/lab/host
#   lab/ssh.sh [CMD...]      ssh root@$(cat build/lab/host) [CMD...]
#
# LAB_HOST and LAB_SSH_PORT override the host and port, and LAB_TYPE names a
# command that types a line on the machine's console in place of the KVM
# (used to rehearse the lab scripts against the same image in QEMU, with a
# forwarded port and its serial console).
#
# The lab key pair lives under the gitignored build/lab/ssh/ (made with
# ssh-keygen if missing). Host keys change at every boot (/etc is
# transient), so they are not checked; this is a lab on a private network.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
key="$root/build/lab/ssh/id_ed25519"
[ -f "$key" ] || { mkdir -p "$(dirname "$key")"; ssh-keygen -q -t ed25519 -N '' -C rouge-lab -f "$key"; }
case "${1:-}" in
  bootstrap)
    pub=$(cat "$key.pub")
    line="mkdir -p -m 700 /root/.ssh && echo '$pub' > /root/.ssh/authorized_keys && systemctl start sshd && clear && ip -4 -br addr && systemctl is-active sshd"
    if [ -n "${LAB_TYPE:-}" ]; then "$LAB_TYPE" "$line"; sleep 3; exit 0; fi
    # Release modifiers first: after the KVM's USB gadget is re-created a
    # Shift can stay held on the machine's side and garble the typing.
    for m in ShiftLeft ShiftRight ControlLeft AltLeft; do "$root/lab/kvm.sh" up "$m" >/dev/null; done
    "$root/lab/kvm.sh" type "$line"
    "$root/lab/kvm.sh" key Enter
    sleep 3
    "$root/lab/kvm.sh" shot ssh-bootstrap ;;
  *)
    host="${LAB_HOST:-$(cat "$root/build/lab/host")}"
    exec ssh -p "${LAB_SSH_PORT:-22}" -i "$key" -o IdentitiesOnly=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null \
      -o LogLevel=ERROR -o ConnectTimeout=10 -o ServerAliveInterval=15 "root@$host" "$@" ;;
esac
