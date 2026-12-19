#!/bin/bash
# Lab helper: update the lab machine's installed system through bootc from
# the registry, instead of reinstalling it (spec 25). Run from the Mac while
# the machine runs our TEST image from its internal disk:
#
#   lab/update.sh [IMAGE]      default ghcr.io/rougeos/rouge-lab:lab
#   lab/update.sh --status     only report what runs now
#
# What it does:
#  1. Reports the running image (digest, composefs digest, boot entry) and
#     the signer of the running UKI and of systemd-boot, read on the machine
#     from the files' own signatures.
#  2. `bootc switch IMAGE` (the first time, from the installed image's own
#     reference) or `bootc upgrade` (afterwards): pulls, imports and stages
#     the image and writes its signed UKI. Its boot entry appears only when
#     the staged deployment is finalized, which step 3 triggers. Download size (bytes received on the wired link) and time
#     are recorded.
#  3. Tries the new entry ONCE: the running entry is pinned as systemd-boot's
#     default (EFI variable LoaderEntryDefault) and the new one is set as the
#     one-shot entry (LoaderEntryOneShot), then the machine restarts.
#  4. If the machine comes back running the new image, the pin is removed so
#     bootc's own order (new image first, previous as rollback) applies.
#     If it does not come back within the time limit, the power is cut and
#     restored through the plug: the firmware then starts the pinned,
#     previous entry, and the script reports the failure and leaves the pin
#     in place. The failed image stays in bootc's list; `bootc rollback` is
#     not run, as it would queue the failed image again.
#
# After every boot the dev image takes the lab's SSH key from its ESP
# (lab/ssh.sh install-key, once per disk; os/docs/dev-image.md), so this
# waits for SSH; only if it does not answer in LAB_SSH_WAIT seconds (default
# 120) is the key typed in through the KVM (lab/ssh.sh bootstrap), the way
# for an image or a disk without it. Nothing is installed on
# the machine and no credential is put there: the package must be public.
# Results go to build/lab/results/update-TIME.txt.
#
# To rehearse against the same image in QEMU, set LAB_HOST and LAB_SSH_PORT
# (the forwarded SSH port), LAB_TYPE (a command that types a line on the
# VM's console, see lab/ssh.sh) and LAB_POWER_CYCLE (a command that resets
# the VM).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
ref="${1:-ghcr.io/rougeos/rouge-lab:lab}"
ssh() { "$root/lab/ssh.sh" "$@"; }
mkdir -p "$root/build/lab/results"
out="$root/build/lab/results/update-$(date +%Y%m%d-%H%M%S).txt"
log() { echo "$*" | tee -a "$out"; }
host="${LAB_HOST:-$(cat "$root/build/lab/host")}"

reach() {  # wait up to $1 s for SSH; the key typed through the KVM, as a fallback, after $2 s (LAB_SSH_WAIT)
  local t0 seen="" wait="${2:-${LAB_SSH_WAIT:-120}}"; t0=$(date +%s)
  while [ $(( $(date +%s) - t0 )) -lt "$1" ]; do
    if ping -c1 -t2 "$host" >/dev/null 2>&1; then
      [ -n "$seen" ] || seen=$(date +%s)
      "$root/lab/ssh.sh" true 2>/dev/null && return 0
      if [ $(( $(date +%s) - seen )) -ge "$wait" ]; then
        log "no SSH ${wait} s after the machine answered ping: typing the key in through the KVM"
        "$root/lab/ssh.sh" bootstrap >/dev/null 2>&1 || true
        sleep 3
        "$root/lab/ssh.sh" true 2>/dev/null && return 0
        seen=$(date +%s)
      fi
    fi
    sleep 5
  done
  return 1
}

report() {  # what runs now, as the machine reports it
  ssh bash -s <<'REMOTE'
set -eu
b=$(bootc status --json)
img=$(echo "$b" | python3 -c 'import json,sys; s=json.load(sys.stdin)["status"]["booted"]; print(s["image"]["image"]["image"], s["image"]["imageDigest"], s["composefs"]["verity"])')
echo "image: $img"
entry=$(bootctl status 2>/dev/null | sed -n 's/^ *Current Entry: //p')
echo "boot entry: $entry"
uki=/boot$(sed -n 's/^uki //p' "/boot/loader/entries/$entry")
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

# The machine is already running: if SSH does not answer now, type the key.
reach 30 0 || { echo "the machine does not answer over SSH"; exit 1; }
log "== before ($(date -u +%FT%TZ))"
report | tee -a "$out"
[ "$ref" = "--status" ] && exit 0

log "== pull and stage $ref"
ssh bash -s -- "$ref" <<'REMOTE' 2>&1 | tee -a "$out"
set -eu
ref="$1"
dev=$(ip -4 route show default | awk '{print $5; exit}')
rx0=$(cat "/sys/class/net/$dev/statistics/rx_bytes"); t0=$(date +%s)
cur=$(bootc status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["spec"]["image"]["image"])')
if [ "$cur" = "$ref" ]; then bootc upgrade; else bootc switch "$ref"; fi
t1=$(date +%s); rx1=$(cat "/sys/class/net/$dev/statistics/rx_bytes")
echo "download: $(( (rx1 - rx0) / 1048576 )) MiB received on $dev in $(( t1 - t0 )) s (pull, import and staging)"
REMOTE
staged=$(ssh "bootc status --json" | python3 -c 'import json,sys; s=json.load(sys.stdin)["status"]["staged"]; print(s["composefs"]["verity"] if s else "")')
[ -n "$staged" ] || { log "nothing staged for $ref (bootc refuses an image the machine already runs or holds as its rollback; see its message above)"; exit 0; }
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
echo "pin default: ${cur##*/}; one-shot: ${new##*/}"
[ -n "$cur" ] && [ -n "$new" ] && [ "$cur" != "$new" ] || { echo "could not find both entries"; exit 1; }
bootctl set-default "${cur##*/}"
bootctl set-oneshot "${new##*/}"
REMOTE
log "== restart into the new image ($(date -u +%FT%TZ))"
t0=$(date +%s)
ssh "systemctl reboot" || true
sleep 20
ok=no
if reach 300; then
  now=$(ssh "bootc status --json" | python3 -c 'import json,sys; print(json.load(sys.stdin)["status"]["booted"]["composefs"]["verity"])')
  [ "$now" = "$staged" ] && ok=yes
else
  log "no answer after 300 s: power cut and restore through the plug"
  if [ -n "${LAB_POWER_CYCLE:-}" ]; then "$LAB_POWER_CYCLE"; else
    "$root/lab/kvm.sh" shot update-hang >/dev/null 2>&1 || true
    "$root/lab/plug.sh" cycle 15
  fi
  reach 300 || { log "still no answer after the power cycle: look at the screen (lab/kvm.sh shot)"; exit 1; }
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
