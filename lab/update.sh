#!/bin/bash
# Lab helper: update the lab machine's installed system through bootc from
# the registry, instead of reinstalling it (spec 25). Run from the Mac while
# the machine runs our TEST image from its internal disk:
#
#   lab/update.sh [IMAGE]      default ghcr.io/rougeos/rouge-dev:latest
#   lab/update.sh --status     only report what runs now
#
# What it does:
#  1. Reports the running image (digest, composefs digest, boot entry) and
#     the signer of the running UKI and of systemd-boot, read on the machine
#     from the files' own signatures.
#  2. `rouge-update --to IMAGE` (the first time, from the installed image's own
#     reference) or `rouge-update` (afterwards); on an image older than that
#     command, `bootc switch IMAGE` or `bootc upgrade`: pulls, imports and stages
#     the image and writes its signed UKI. Its boot entry appears only when
#     the staged deployment is finalized, which step 3 triggers. Download size (bytes received on the wired link) and time
#     are recorded. If rouge-update fails, or stages nothing while the
#     machine does not already run the image named (an older version than
#     the one that runs, a version set aside, the version kept), the script
#     stops there with its words and exit status 2 (task T265).
#  3. Tries the new entry ONCE: the running entry is pinned as systemd-boot's
#     default (EFI variable LoaderEntryDefault) and the new one is set as the
#     one-shot entry (LoaderEntryOneShot), then the machine restarts.
#  4. If the machine comes back running the new image, the pin is removed so
#     bootc's own order (new image first, previous as rollback) applies.
#     If no SSH server answers within the time limit, the power is cut and
#     restored through the plug: the firmware then starts the pinned,
#     previous entry, and the script reports the failure and leaves the pin
#     in place. The failed image stays in bootc's list; `bootc rollback` is
#     not run, as it would queue the failed image again.
#
# The power is cut only when no SSH server answered at all (lab/ssh.sh
# probe: no-ssh). A server that answers runs: with another host key, or
# refusing the lab key even after it was typed in, the script reports which
# and stops, and never cuts the power (task T235). Nor does it when the
# machine answers at another address than build/lab/host (lab/find.sh).
#
# The lab's SSH key: before the restart the script adds the lab's public key
# to the ESP (lab/ssh.sh install-key), from where the dev image takes it at
# every start (os/docs/dev-image.md), so after the restart this only waits
# for SSH; if no SSH answers in LAB_SSH_WAIT seconds (default 120), or the
# server refuses the key, the key is typed in through the KVM (lab/ssh.sh
# bootstrap), the way for an image without the dev door.
#
# The SSH host key (task T235). Before the restart, over the connection whose
# host key was checked, the script asks the machine whether the host key it
# shows now is the one it will show after a restart: yes only on a dev image
# that was given a key at this start and keeps its host key in the machine
# area. If not (an image of the older kind, whose host key is made anew at
# every start, or a dev image started before its key was on the ESP), the
# change is expected, and the first connection after the restart (or after
# the power cut, if that comes first) may record the new host key, once:
# the old one is forgotten, the new one recorded, its fingerprint printed
# next to the one the machine logs ('rouge-dev: SSH host key ...', in its
# journal and on its console), and a picture of the console kept from the
# KVM as evidence. A host key that changes at any other moment (at the
# script's first connection, after the one recorded change, or across a
# restart that was to keep it) is refused, reported as such, and the script
# stops.
#
# Nothing is installed on the machine and no credential is put there but the
# lab's public key on the ESP: the package must be public.
# Results go to build/lab/results/update-TIME.txt.
#
# To rehearse against the same image in QEMU, set LAB_HOST and LAB_SSH_PORT
# (the forwarded SSH port), LAB_TYPE (a command that types a line on the
# VM's console, see lab/ssh.sh) and LAB_POWER_CYCLE (a command that resets
# the VM). Then no picture is taken of the console: the script reads the
# fingerprint the machine logs over SSH only.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
ref="${1:-ghcr.io/rougeos/rouge-dev:latest}"
ssh() { "$root/lab/ssh.sh" "$@"; }
mkdir -p "$root/build/lab/results"
out="$root/build/lab/results/update-$(date +%Y%m%d-%H%M%S).txt"
log() { echo "$*" | tee -a "$out"; }
host="${LAB_HOST:-$(cat "$root/build/lab/host")}"

probe() { "$root/lab/ssh.sh" probe 2>/dev/null; }

# reach MAX [WAIT]: wait up to MAX s for a root shell over SSH; the key is
# typed in through the KVM, as a fallback, WAIT s (LAB_SSH_WAIT) after the
# machine first answered ping. Returns
#   0  a root shell answered
#   3  an SSH server answered with another host key (at once: nothing typed,
#      nothing waited for)
#   4  an SSH server answered, until the end, but refused the lab key, even
#      after it was typed in: the machine runs
#   1  no SSH server answered at the end: the machine may be hung
# The last probe's word is in $reached.
reached=""
reach() {
  local t0 seen="" wait="${2:-${LAB_SSH_WAIT:-120}}" rc; t0=$(date +%s)
  while [ $(( $(date +%s) - t0 )) -lt "$1" ]; do
    if ping -c1 -t2 "$host" >/dev/null 2>&1; then
      [ -n "$seen" ] || seen=$(date +%s)
      rc=0; reached=$(probe) || rc=$?
      case "$rc" in 0|3) return "$rc" ;; esac
      if [ $(( $(date +%s) - seen )) -ge "$wait" ]; then
        log "$reached ${wait} s after the machine answered ping: typing the key in through the KVM"
        "$root/lab/ssh.sh" bootstrap >/dev/null 2>&1 || true
        sleep 3
        rc=0; reached=$(probe) || rc=$?
        case "$rc" in 0|3) return "$rc" ;; esac
        seen=$(date +%s)
      fi
    fi
    sleep 5
  done
  [ "$reached" = key-refused ] && return 4
  return 1
}

# The machine logs its SSH host key at every start ('rouge-dev: SSH host key
# SHA256:... (ED25519)', journal and console).
machine_fingerprint() {
  ssh "journalctl -b -o cat -t rouge-dev 2>/dev/null | sed -n 's/^rouge-dev: SSH host key \(SHA256:[^ ]*\).*/\1/p' | tail -1" 2>/dev/null || true
}

# Called after reach returned 3 at the first connection after the restart.
# Records the new host key if, and only if, the change was expected and no
# change was recorded yet in this run.
host_key_changed() {
  if [ "$expect_new_host_key" != yes ] || [ "$host_key_recorded" = yes ]; then
    log "== THE SSH HOST KEY CHANGED where it should not have$( [ "$host_key_recorded" = yes ] && echo " (a new key was already recorded once in this update)"):"
    log "   the machine was not restarted for an image whose key changes, or this is not the machine. Nothing"
    log "   was sent to it, and its power is left alone. Look at the console (lab/kvm.sh shot: 'rouge-dev: SSH"
    log "   host key ...'); if the change is right, lab/ssh.sh forget, and check the state with lab/update.sh --status."
    exit 3
  fi
  host_key_recorded=yes
  log "the SSH host key changed, as expected before the restart (an image whose host key changes, or a disk not yet given the key):"
  log "   recording the new one, once"
  "$root/lab/ssh.sh" forget >/dev/null 2>&1 || true
  local rc=0
  reached=$(probe) || rc=$?
  [ "$rc" = 0 ] || { log "after recording it: $reached"; return "$rc"; }
  local fp mfp
  fp=$("$root/lab/ssh.sh" fingerprint | awk '{for (i = 1; i <= NF; i++) if ($i ~ /^SHA256:/) {print $i; exit}}')
  mfp=$(machine_fingerprint)
  log "   recorded host key:          $fp"
  log "   the machine's own log says: ${mfp:-(no rouge-dev line: an image without the dev door)}"
  if [ -n "$mfp" ] && [ "$mfp" != "$fp" ]; then
    log "== the two differ: this is not the machine's own key; stopping (lab/ssh.sh forget once the console is checked)"
    "$root/lab/ssh.sh" forget >/dev/null 2>&1 || true
    exit 3
  fi
  if [ -z "${LAB_TYPE:-}" ]; then
    log "   the console as evidence: $("$root/lab/kvm.sh" shot update-host-key 2>/dev/null || echo 'no picture')"
  fi
  return 0
}

report() {  # what runs now, as the machine reports it
  ssh bash -s <<'REMOTE'
set -eu
b=$(bootc status --json)
img=$(echo "$b" | python3 -c 'import json,sys; s=json.load(sys.stdin)["status"]["booted"]; print(s["image"]["image"]["image"], s["image"]["imageDigest"], s["composefs"]["verity"])')
echo "image: $img"
entry=$(bootctl status 2>/dev/null | sed -n 's/^ *Current Entry: //p')
echo "boot entry: $entry"
# The loader names the entry without its boot counter; a version on trial still has one in its file name.
file=/boot/loader/entries/$entry
[ -e "$file" ] || file=$(echo /boot/loader/entries/"${entry%.conf}"+*.conf)
uki=/boot$(sed -n 's/^uki //p' "$file")
echo "secure boot: $(bootctl status 2>/dev/null | sed -n 's/^ *Secure Boot: //p')"
echo "kernel: $(uname -r); composefs= $(tr ' ' '\n' </proc/cmdline | sed -n 's/^composefs=//p' | cut -c1-16)"
signer() {  # the Authenticode signer certificate of a PE file
  python3 -I - "$1" <<'PY' | openssl pkcs7 -inform DER -print_certs 2>/dev/null | openssl x509 -noout -subject -issuer -fingerprint -sha256 2>/dev/null | tr '\n' ' '
import struct, sys
d = open(sys.argv[1], 'rb').read()
pe = struct.unpack_from('<I', d, 0x3c)[0]
opt = pe + 24
dirs = opt + (96 if struct.unpack_from('<H', d, opt)[0] == 0x10b else 112)
off, size = struct.unpack_from('<II', d, dirs + 4 * 8)
if size:
    length = struct.unpack_from('<I', d, off)[0]
    sys.stdout.buffer.write(d[off + 8:off + length])
PY
  echo
}
echo "UKI signer: $(signer "$uki")"
echo "systemd-boot signer: $(signer /boot/EFI/BOOT/BOOTX64.EFI)"
REMOTE
}

expect_new_host_key=no
host_key_recorded=no
# The machine is already running: if SSH does not answer now, type the key.
# A changed host key here is not expected: refused, and nothing else done.
rc=0; reach 30 0 || rc=$?
case "$rc" in
  0) ;;
  3) "$root/lab/ssh.sh" probe >/dev/null || true; echo "nothing done: the host key changed before this update started (above)"; exit 3 ;;
  4) echo "the machine's SSH server refuses the lab key, even typed in (lab/ssh.sh probe)"; exit 1 ;;
  *) echo "the machine does not answer over SSH ($reached)"; exit 1 ;;
esac
log "== before ($(date -u +%FT%TZ))"
report | tee -a "$out"
[ "$ref" = "--status" ] && exit 0

log "== pull and stage $ref"
# What rouge-update said and its exit status are kept apart (between the
# marker lines below), for the check after the staging (task T265).
said_file="$out.staging"
ssh bash -s -- "$ref" <<'REMOTE' 2>&1 | tee -a "$out" | tee "$said_file"
set -eu
ref="$1"
dev=$(ip -4 route show default | awk '{print $5; exit}')
rx0=$(cat "/sys/class/net/$dev/statistics/rx_bytes"); t0=$(date +%s)
cur=$(bootc status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["spec"]["image"]["image"])')
# rouge-update (T262) asks the account service for the room the update
# needs, which a signed-in person's folder otherwise holds; an image older
# than it is updated through bootc directly, as before.
if command -v rouge-update >/dev/null; then
  echo "--- rouge-update said:"
  rc=0
  if [ "$cur" = "$ref" ]; then rouge-update 2>&1 || rc=$?; else rouge-update --to "$ref" 2>&1 || rc=$?; fi
  echo "--- rouge-update exit status: $rc"
elif [ "$cur" = "$ref" ]; then bootc upgrade; else bootc switch "$ref"; fi
t1=$(date +%s); rx1=$(cat "/sys/class/net/$dev/statistics/rx_bytes")
echo "download: $(( (rx1 - rx0) / 1048576 )) MiB received on $dev in $(( t1 - t0 )) s (pull, import and staging)"
REMOTE
staged=$(ssh "bootc status --json" | python3 -c 'import json,sys; s=json.load(sys.stdin)["status"]["staged"]; print(s["composefs"]["verity"] if s else "")')
# rouge-update's answer (task T265): an image was named (the argument, or
# the default), so a run that failed, or that staged nothing while the
# machine does not already run that image (an older version than the one
# that runs, a version set aside, the version kept), stops here, non-zero,
# with the command's own words; it never reads as a success. "Already runs"
# is rouge-update's own answer when the machine runs the image named.
st=$(sed -n 's/^--- rouge-update exit status: //p' "$said_file" | tail -1)
said=$(sed -n '/^--- rouge-update said:$/,/^--- rouge-update exit status: /p' "$said_file" | sed '1d;$d')
rm -f "$said_file"
if [ -n "$st" ] && { [ "$st" != 0 ] || { [ -z "$staged" ] && ! printf '%s\n' "$said" | grep -q 'already runs'; }; }; then
  log "== rouge-update $( [ "$st" != 0 ] && echo "failed (exit status $st)" || echo "staged nothing") for $ref; it said:"
  printf '%s\n' "$said" | sed 's/^/   /' | tee -a "$out"
  log "nothing else was done: no restart"
  exit 2
fi
[ -n "$staged" ] || { log "nothing staged for $ref (the machine already runs it, or the updater refuses an image it holds; see its message above)"; exit 0; }
log "staged composefs digest: $staged"

# Try the new entry once; the running one stays the default.
# bootc's composefs backend writes the new boot entry only when the staged
# deployment is finalized, at shutdown (bootc-finalize-staged.service, on
# stop), and it renames the entries then: the new image takes the name that
# sorts first. So finalize now, then find both entries by their UKI's
# composefs digest, not by name.
set -o pipefail
ssh bash -s -- "$staged" <<'REMOTE' 2>&1 | tee -a "$out"
set -eu
booted=$(bootc status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["status"]["booted"]["composefs"]["verity"])')
systemctl stop bootc-finalize-staged.service
cur=$(grep -l -- "$booted" /boot/loader/entries/*.conf | head -1 || true)
new=$(grep -l -- "$1" /boot/loader/entries/*.conf | head -1 || true)
echo "entries: $(ls /boot/loader/entries | tr '\n' ' ')"
# The loader's entry ids leave out the boot counter in a file name (x+3.conf is x.conf).
id_of() { echo "${1##*/}" | sed 's/+[0-9-]*\.conf$/.conf/'; }
echo "pin default: $(id_of "$cur"); one-shot: $(id_of "$new")"
[ -n "$cur" ] && [ -n "$new" ] && [ "$cur" != "$new" ] || { echo "could not find both entries"; exit 1; }
bootctl set-default "$(id_of "$cur")"
bootctl set-oneshot "$(id_of "$new")"
REMOTE
# The lab key on the ESP, so that the image that starts next takes it; and
# whether the host key the machine shows now is the one it will show after
# the restart (see the header). Asked over the connection checked above.
log "== the lab key on the ESP; the host key across the restart"
ssh install-key 2>&1 | tee -a "$out"
kept=$(ssh 'k=ssh_host_ed25519_key.pub; a=/var/lib/rouge/area/dev/$k
  if [ -x /usr/libexec/rouge-test/dev/rouge-dev ] && [ -e /run/rouge-dev/keys-given ] && mountpoint -q /var/lib/rouge/area \
     && [ -s "$a" ] && cmp -s "/run/rouge-dev/$k" "$a"; then echo kept; else echo changes; fi')
if [ "$kept" = kept ]; then
  log "the host key is kept in the machine area: it must be the same after the restart"
else
  expect_new_host_key=yes
  log "the host key will change at the restart (an image whose host key is made at every start, or a disk started"
  log "   before its key was on the ESP): the first connection after the restart records the new one, once"
fi

# after_restart: the first contact after a restart (or a power cut) made by
# this script. reach's codes; 3 is handled here (the host key).
after_restart() {
  local rc=0
  reach 300 || rc=$?
  if [ "$rc" = 3 ]; then
    rc=0; host_key_changed || rc=$?
    # One more look, in case the machine was still starting.
    [ "$rc" = 0 ] || { rc=0; reach 120 || rc=$?; [ "$rc" != 3 ] || host_key_changed; }
  fi
  return "$rc"
}

log "== restart into the new image ($(date -u +%FT%TZ))"
t0=$(date +%s)
ssh "systemctl reboot" || true
sleep 20
ok=no
rc=0; after_restart || rc=$?
if [ "$rc" = 4 ]; then
  log "== the machine runs (its SSH server answers) but refuses the lab key, even typed in: its power is left alone."
  log "   Look at the console (lab/kvm.sh shot); the previous entry is still the default, the new one was tried once."
  exit 1
elif [ "$rc" = 0 ]; then
  now=$(ssh "bootc status --json" | python3 -c 'import json,sys; print(json.load(sys.stdin)["status"]["booted"]["composefs"]["verity"])')
  [ "$now" = "$staged" ] && ok=yes
else
  log "no SSH server answered in 300 s ($reached): a power cut through the plug, unless it is only at another address"
  if [ -n "${LAB_POWER_CYCLE:-}" ]; then "$LAB_POWER_CYCLE"; else
    if [ "$("$root/lab/find.sh" 2>/dev/null)" = other ]; then
      log "== the machine answers at another address: its power is left alone. Set it with lab/find.sh --write, then look with $0 --status."
      exit 1
    fi
    "$root/lab/kvm.sh" shot update-hang >/dev/null 2>&1 || true
    "$root/lab/plug.sh" cycle 15
  fi
  rc=0; after_restart || rc=$?
  case "$rc" in
    0) ;;
    4) log "the machine runs again but refuses the lab key, even typed in: look at the screen (lab/kvm.sh shot)"; exit 1 ;;
    *) log "still no SSH server after the power cycle ($reached): look at the screen (lab/kvm.sh shot)"; exit 1 ;;
  esac
fi
log "back after $(( $(date +%s) - t0 )) s"
if [ "$ok" = yes ]; then
  ssh "bootctl set-default ''" 2>&1 | tee -a "$out"
  log "== updated: running the new image"
  report | tee -a "$out"
  ssh "bootctl list --no-pager 2>/dev/null | grep -E 'title|id:|(default)' | head -12" | tee -a "$out"
else
  log "== UPDATE FAILED: the machine runs the previous image again; the previous entry stays pinned as default"
  report | tee -a "$out"
  exit 1
fi
