#!/usr/bin/env bash
# Guest, step 1: two systemd-homed LUKS2 homes with btrfs inside; what homed
# writes into the home root; locking on sign-out; whether the root can be
# root-owned and read-only with exactly apps/ config/ user/ as subvolumes.
# Test passwords are throwaway values for a disposable VM.
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee "$OUT/01-homed.log") 2>&1
PW_ALICE='alice-test-pw-1'; PW_BOB='bob-test-pw-1'
x() { echo "+ $*"; "$@"; echo "[rc=$?]"; }

# PAM: let sshd/login sign homed users in (unlocking the home).
x authselect enable-feature with-systemd-homed
grep -n systemd_home /etc/pam.d/system-auth /etc/pam.d/password-auth
cat > /etc/ssh/sshd_config.d/90-proof.conf <<'EOF'
Match User alice,bob
    PasswordAuthentication yes
    KbdInteractiveAuthentication yes
EOF
systemctl reload sshd

for u in alice bob; do
  pw=PW_${u^^}
  homectl inspect "$u" >/dev/null 2>&1 && continue
  echo "== create $u"
  /usr/bin/time -f "create $u: %e s" env NEWPASSWORD="${!pw}" \
    homectl create "$u" --storage=luks --fs-type=btrfs \
      --disk-size=$([ "$u" = alice ] && echo 40G || echo 4G) \
      --enforce-password-policy=no --luks-discard=yes --auto-resize-mode=off
done
ls -la /home
lsattr -d /home/*.home 2>/dev/null; lsattr /home/*.home
x homectl list

echo "== activate alice (root helper path, as the greeter would)"
/usr/bin/time -f "activate alice: %e s" env PASSWORD="$PW_ALICE" homectl activate alice
homectl inspect alice | sed -n '1,60p'
findmnt -R /home/alice
DEV=$(findmnt -n -o SOURCE /home/alice | sed 's/\[.*//')
echo "backing device: $DEV"
echo "== the home root as homed leaves it"
ls -la /home/alice
stat -c '%U:%G %a %n' /home/alice /home/alice/.identity* 2>/dev/null
btrfs subvolume show /home/alice | head -5

echo "== the btrfs filesystem root (outside the home directory)"
mkdir -p /run/proof/alice-fsroot
x mount -o subvolid=5 "$DEV" /run/proof/alice-fsroot
ls -la /run/proof/alice-fsroot
btrfs subvolume list -a /run/proof/alice-fsroot
