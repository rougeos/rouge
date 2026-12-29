#!/bin/bash
# Lab helper: a root shell over SSH on our TEST/dev image running on the lab
# machine.
#
# Since the dev image (task T216, os/docs/dev-image.md) the machine takes the
# lab's public key from a file on its ESP at every start, and keeps its SSH
# host key in the machine area, so nothing is typed after a restart:
#
#   lab/ssh.sh [CMD...]      ssh root@$(cat build/lab/host) [CMD...]
#   lab/ssh.sh install-key   once per disk: adds the lab's public key to the
#                            ESP (loader/credentials/rouge.dev.authorized_keys.cred),
#                            from where every later start takes it; keys
#                            already there are kept (lab/update.sh does this
#                            before every restart)
#   lab/ssh.sh forget        forgets the machine's host key (after a new disk,
#                            a cleared TPM, or the first start of a dev image)
#   lab/ssh.sh fingerprint   the recorded host key's fingerprint
#   lab/ssh.sh probe         one connection, and what it found (below)
#   lab/ssh.sh bootstrap     the fallback, for an image without the dev door or
#                            a disk without the key: types, on the machine's
#                            console, the commands that install the lab's
#                            public key, start sshd and show the wired address;
#                            then read the address from a screenshot and write
#                            it to build/lab/host
#
# The host key is checked: the first connection records it in
# build/lab/known_hosts (accept-new) and a later change is refused.
# LAB_SSH_HOSTKEY=off turns the check off (an image before the dev door,
# whose host key changes at every start).
#
# `probe` tells apart what a failed connection was, on one line and in its
# exit status (task T235: a changed host key was once taken for a dead
# machine and its power cut):
#
#   ok                0  a root shell answered
#   host-key-changed  3  an SSH server answered with another host key than
#                        the one on record; nothing was sent to it
#   key-refused       4  an SSH server answered, with the recorded host key
#                        (or a first one), and refused the lab key
#   no-ssh            5  no SSH server answered (no route, connection
#                        refused, timed out, closed before the key exchange)
#
# It reads ssh's own exit status (255: a failure of ssh itself, not of the
# command) and ssh's own message lines, each matched as a whole line:
# "Host key verification failed." and "...: Permission denied (...)." Any
# other command that fails with status 255 is followed by a probe and a line
# that says which it was.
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
known_name() { if [ "$port" = 22 ]; then host; else echo "[$(host)]:$port"; fi; }
hostkey_opts() {
  if [ "${LAB_SSH_HOSTKEY:-on}" = off ]; then
    echo "-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null"
  else
    mkdir -p "$(dirname "$known")"
    echo "-o StrictHostKeyChecking=accept-new -o UserKnownHostsFile=$known"
  fi
}
ssh_cmd() {
  # shellcheck disable=SC2046
  ssh -p "$port" -i "$key" -o IdentitiesOnly=yes -o BatchMode=yes $(hostkey_opts) \
    -o LogLevel=ERROR -o ConnectTimeout=10 -o ServerAliveInterval=15 "root@$(host)" "$@"
}
probe() {  # prints one word; returns 0, 3, 4 or 5 (see above)
  local err rc
  err=$(ssh_cmd true 2>&1 >/dev/null </dev/null) && { echo ok; return 0; } || rc=$?
  # ssh ends its own messages with CR LF.
  err=${err//$'\r'/}
  if [ "$rc" = 255 ]; then
    if printf '%s\n' "$err" | grep -qx 'Host key verification failed\.'; then echo host-key-changed; return 3; fi
    if printf '%s\n' "$err" | grep -Eqx '([^ ]+: )?Permission denied \(.*\)\.'; then echo key-refused; return 4; fi
  fi
  echo no-ssh; return 5
}
explain() {  # what a probe's word means, on stderr
  case "$1" in
    host-key-changed)
      echo "lab/ssh.sh: THE MACHINE'S SSH HOST KEY CHANGED: an SSH server answered at $(known_name) with another" >&2
      echo "  host key than the one recorded in $known; nothing was sent to it. Expected only after a new" >&2
      echo "  disk, a cleared TPM, an image whose host key changes at every start, or the first start of a dev" >&2
      echo "  image before lab/ssh.sh install-key (lab/update.sh handles the restarts it makes itself)." >&2
      echo "  Compare with the console ('rouge-dev: SSH host key ...'; lab/kvm.sh shot), then lab/ssh.sh forget." >&2 ;;
    key-refused) echo "lab/ssh.sh: the SSH server at $(known_name) answers but refuses the lab key (lab/ssh.sh bootstrap)" >&2 ;;
    no-ssh) echo "lab/ssh.sh: no SSH server answers at $(known_name)" >&2 ;;
  esac
}
run_ssh() {
  local rc v
  ssh_cmd "$@" && return 0 || rc=$?
  if [ "$rc" = 255 ]; then
    v=$(probe) || explain "$v"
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
    # The public key only (type and key, no comment); plain text on the ESP
    # is what the dev image reads under this one name
    # (os/docs/dev-image.md). Keys already in the file (dev-seal.yml's
    # LAB_SSH_AUTHORIZED_KEYS) are kept.
    pub=$(cut -d' ' -f1,2 "$key.pub")
    run_ssh "set -e; esp=\$(bootctl --print-esp-path); d=\$esp/loader/credentials; f=\$d/rouge.dev.authorized_keys.cred
      mkdir -p \"\$d\"
      if [ -f \"\$f\" ] && cut -d' ' -f1,2 \"\$f\" | grep -qxF '$pub'; then echo \"the lab key is already in \$f\"; exit 0; fi
      { if [ -f \"\$f\" ]; then cat \"\$f\"; fi; printf '%s\n' '$pub'; } > \"\$f.new\"; mv \"\$f.new\" \"\$f\"
      sync -f \"\$d\"; echo \"the lab key added to \$f: every later start of this disk takes it\"" ;;
  forget)
    ssh-keygen -R "$(known_name)" -f "$known" ;;
  fingerprint)
    ssh-keygen -l -F "$(known_name)" -f "$known" | grep -v '^#' ;;
  probe)
    rc=0; v=$(probe) || rc=$?
    echo "$v"; [ "$rc" = 0 ] || explain "$v"
    exit "$rc" ;;
  *)
    run_ssh "$@" ;;
esac
