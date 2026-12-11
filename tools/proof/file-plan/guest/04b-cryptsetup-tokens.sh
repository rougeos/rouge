#!/usr/bin/env bash
# Guest, step 4b: does plain cryptsetup try LUKS2 tokens when given a key file?
# Plants an ordinary sealed systemd-tpm2 token on the machine area, then opens
# with a WRONG key file, with and without options that stop token use.
set -uo pipefail
OUT=/opt/proof/results; exec > >(tee -a "$OUT/04b-cryptsetup-tokens.log") 2>&1
IMG=/var/lib/rouge-machine/machine.area
umask 077
/usr/local/sbin/machine-area computekey >/dev/null; cp /run/machine-area.key /run/good.key 2>/dev/null || { echo "need key"; exit 1; }
cryptsetup --version
env PASSWORD= systemd-cryptenroll --unlock-key-file=/run/good.key --tpm2-device=auto --tpm2-pcrs=7 "$IMG" 2>&1 | tail -1
head -c 32 /dev/urandom > /run/wrong.key
try() { echo "-- cryptsetup open $* --key-file WRONG"; cryptsetup open "$IMG" mt --key-file /run/wrong.key "$@" </dev/null 2>&1 | tail -2
        if [ -e /dev/mapper/mt ]; then echo "   => OPENED (token used)"; cryptsetup close mt; else echo "   => refused"; fi; }
try
try --disable-external-tokens
try --key-slot 0
try --token-id 99
echo "-- systemd-cryptsetup attach, key file WRONG, headless=yes"
/usr/lib/systemd/systemd-cryptsetup attach mt "$IMG" /run/wrong.key headless=yes </dev/null 2>&1 | tail -1
[ -e /dev/mapper/mt ] && { echo "   => OPENED"; /usr/lib/systemd/systemd-cryptsetup detach mt; } || echo "   => refused"
echo "-- systemd-cryptsetup attach, no key file, headless=yes"
/usr/lib/systemd/systemd-cryptsetup attach mt "$IMG" - headless=yes </dev/null 2>&1 | tail -1
[ -e /dev/mapper/mt ] && { echo "   => OPENED via token"; /usr/lib/systemd/systemd-cryptsetup detach mt; } || echo "   => refused"
systemd-cryptenroll --unlock-key-file=/run/good.key --wipe-slot=tpm2 "$IMG" 2>&1 | tail -1
rm -f /run/good.key /run/wrong.key
