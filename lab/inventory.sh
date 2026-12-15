#!/bin/bash
# Lab helper: record what our TEST image sees on the lab machine. Runs a list
# of read-only commands over lab/ssh.sh and writes their output, one section
# per command, to build/lab/results/NAME-TIME.txt (gitignored: it holds serial
# numbers and addresses). Spec 25 quotes what matters from it.
#
#   lab/inventory.sh NAME
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/build/lab/results/${1:-inventory}-$(date +%Y%m%d-%H%M%S).txt"
mkdir -p "$(dirname "$out")"
"$root/lab/ssh.sh" bash -s > "$out" 2>&1 <<'REMOTE' || true
run() { printf '\n##### %s\n' "$1"; timeout 120 bash -c "$1" 2>&1 || echo "(exit $?)"; }
run 'grep -E "^(PRETTY_NAME|VARIANT_ID)=" /etc/os-release; uname -r'
run 'cat /proc/cmdline'
run 'bootctl status 2>&1 | head -40'
run 'mokutil --sb-state 2>/dev/null || od -An -tx1 /sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c'
run 'cat /sys/kernel/security/lockdown; cat /proc/sys/kernel/tainted'
run 'findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS / /sysroot /etc /var /home /var/lib/rouge/machine /boot 2>&1; for p in / /sysroot /etc /var /home /var/lib/rouge/machine /var/lib/rouge/area /boot; do findmnt -rno TARGET,SOURCE,FSTYPE,OPTIONS "$p"; done'
run 'lsblk -o NAME,SIZE,TYPE,TRAN,MODEL,FSTYPE,PARTTYPENAME,MOUNTPOINTS'
run 'systemctl --failed --no-legend --plain; systemctl is-system-running'
run 'cat /etc/machine-id; journalctl -b -o short-monotonic --no-pager -u rouge-machine-id.service 2>&1 | tail -5'
run 'systemctl status --no-pager rouge-machine-area.service systemd-homed.service rouge-accounts.service 2>&1 | grep -E "●|Active:|Main PID" '
run 'ls -la /dev/tpm* ; tpm2_getcap properties-fixed 2>&1 | grep -A2 -E "TPM2_PT_MANUFACTURER|TPM2_PT_FIRMWARE_VERSION_1|TPM2_PT_MAX_AUTH_FAIL|TPM2_PT_LOCKOUT_INTERVAL|TPM2_PT_LOCKOUT_RECOVERY|TPM2_PT_FAMILY_INDICATOR"'
run 'tpm2_getcap properties-variable 2>&1 | grep -A1 -E "TPM2_PT_LOCKOUT_COUNTER|TPM2_PT_PERMANENT|inLockout" | head -20'
run 'tpm2_pcrread sha256:0,1,2,3,4,5,7,11,12 2>&1'
run 'lspci -nnk 2>&1'
run 'lsusb 2>&1'
run 'ip -br link; ip -4 -br addr; networkctl --no-pager 2>&1 | head'
run 'iw dev 2>&1; ls /sys/class/net; ls /sys/class/bluetooth 2>&1'
run 'ls -l /sys/class/drm/; cat /sys/class/drm/*/status 2>/dev/null; cat /proc/fb; ls /dev/dri 2>&1'
run 'cat /sys/power/state /sys/power/mem_sleep /sys/power/disk 2>&1'
run 'journalctl -k -b --no-pager | grep -iE "firmware|direct firmware load|failed to load|nouveau|simpledrm|efifb|iwlwifi|r8169|nvme|tpm|i915|xe |snd|bluetooth|thunderbolt|error|fail|warn" | head -200'
run 'journalctl -b -p warning --no-pager | grep -v kernel: | head -80'
run 'lsmod | sort'
run 'journalctl -k -b --no-pager | grep -c "FILE CORRUPTED"'
run 'systemd-analyze 2>&1; systemd-analyze blame 2>&1 | head -15'
REMOTE
echo "$out"
