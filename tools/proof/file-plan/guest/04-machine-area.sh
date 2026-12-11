#!/usr/bin/env bash
# Guest, step 4: the machine area. A small LUKS2 image file opened by a secret
# the TPM *computes* (HMAC with a TPM-resident key under a PCR policy, over an
# encrypted session), plus one keyslot per user whose secret is a file in that
# user's home. Also: does systemd-cryptsetup try LUKS2 tokens when a key file
# is given?
#   04-machine-area.sh setup     create key, image, slots, crypttab, unit
#   04-machine-area.sh verify    after reboot: what opened, how
#   04-machine-area.sh tokens    the token-vs-keyfile question
#   04-machine-area.sh refuse    make the TPM refuse; open with a user slot
#   04-machine-area.sh removeuser bob
set -uo pipefail
OUT=/opt/proof/results; mkdir -p "$OUT"; exec > >(tee -a "$OUT/04-machine-area.log") 2>&1
A=/var/lib/rouge-machine; IMG=$A/machine.area; K=$A/tpm; mkdir -p "$A" "$K"
HANDLE=0x81000100
LABEL="rouge machine area v1"
x() { echo "+ $*"; "$@"; echo "[rc=$?]"; }

tpm_secret() {  # $1 output file; HMAC(label) with the TPM-resident key, encrypted session
  local s=/run/ma-sess.ctx o=$1 rc
  # Policy session salted with the storage primary (recreated from the TPM's seed each
  # time): the HMAC result is returned encrypted, so it cannot be read off the bus.
  tpm2_createprimary -Q -C o -G ecc -c /run/ma-prim.ctx || return 1
  tpm2_startauthsession --policy-session -S $s -c /run/ma-prim.ctx >/dev/null || return 1
  tpm2_flushcontext /run/ma-prim.ctx >/dev/null 2>&1; rm -f /run/ma-prim.ctx
  tpm2_policypcr -S $s -l sha256:7,16 >/dev/null || { tpm2_flushcontext $s; return 1; }
  tpm2_sessionconfig $s --enable-encrypt >/dev/null 2>&1
  # TPM2_Sign with the keyed-hash key = HMAC(key, SHA256(label)) in one command.
  # (tpm2_hmac uses an HMAC sequence, whose SequenceUpdate cannot use the policy
  # session: TPM_RC_AUTH_UNAVAILABLE.)
  printf '%s' "$LABEL" | sha256sum | cut -d' ' -f1 | xxd -r -p > /run/ma-digest
  tpm2_sign -c $HANDLE -p session:$s -g sha256 -d -f plain -o "$o" /run/ma-digest 2>/run/ma-hmac.err; rc=$?
  rm -f /run/ma-digest
  tpm2_flushcontext $s >/dev/null 2>&1
  [ $rc -eq 0 ] && [ -s "$o" ]
}

case "${1:-}" in
setup)
  echo "== $(date -u +%T) create the TPM-resident HMAC key, usable only under PCR 7+16 policy"
  tpm2_readpcr() { tpm2_pcrread sha256:7,16; }
  tpm2_readpcr
  tpm2_evictcontrol -C o -c $HANDLE >/dev/null 2>&1  # remove a previous one
  x tpm2_createprimary -Q -C o -G ecc -c $K/primary.ctx
  x tpm2_startauthsession -S $K/trial.ctx
  x tpm2_policypcr -Q -S $K/trial.ctx -l sha256:7,16 -L $K/pcr.policy
  tpm2_flushcontext $K/trial.ctx
  # Sensitive data generated inside the TPM (no -i): the key never exists outside it.
  x tpm2_create -Q -C $K/primary.ctx -G hmac -L $K/pcr.policy -a "fixedtpm|fixedparent|sensitivedataorigin|sign" \
      -u $K/hmac.pub -r $K/hmac.priv
  x tpm2_load -Q -C $K/primary.ctx -u $K/hmac.pub -r $K/hmac.priv -c $K/hmac.ctx
  x tpm2_evictcontrol -C o -c $K/hmac.ctx $HANDLE
  rm -f $K/hmac.priv $K/*.ctx   # nothing but the public part stays on disk

  echo "== compute the secret twice (must match), 32 bytes"
  tpm_secret /run/ma1.key && tpm_secret /run/ma2.key && cmp /run/ma1.key /run/ma2.key && echo "deterministic: yes, $(stat -c %s /run/ma1.key) bytes"
  echo "== image: 128 MiB sparse file (btrfs refuses devices under 109 MiB), LUKS2, btrfs inside"
  rm -f "$IMG"; truncate -s 128M "$IMG"; chattr +C "$IMG" 2>/dev/null
  # slot 0: the TPM-computed secret (cheap KDF: it is already full-entropy)
  x cryptsetup luksFormat -q --type luks2 --pbkdf pbkdf2 --pbkdf-force-iterations 1000 \
      --label rouge-machine "$IMG" --key-file /run/ma1.key
  x cryptsetup open "$IMG" machine-area --key-file /run/ma1.key
  x mkfs.btrfs -q -L machine /dev/mapper/machine-area
  mkdir -p /var/lib/rouge/area && mount /dev/mapper/machine-area /var/lib/rouge/area
  mkdir -p /var/lib/rouge/area/shared/{networkmanager,bluetooth} /var/lib/rouge/area/cards
  hostname > /var/lib/rouge/area/shared/hostname
  chmod 700 /var/lib/rouge/area/shared
  umount /var/lib/rouge/area; cryptsetup close machine-area
  rm -f /run/ma2.key
  echo "== boot unit: compute the secret into /run, crypttab opens with it, then erases it"
  install -D -m 755 /opt/proof/04-machine-area.sh /usr/local/sbin/machine-area
  cat > /etc/systemd/system/machine-area-key.service <<'EOF'
[Unit]
Description=Compute the machine area key with the TPM
DefaultDependencies=no
After=tpm2.target dev-tpmrm0.device
Wants=tpm2.target
Before=systemd-cryptsetup@machine\x2darea.service
[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/local/sbin/machine-area computekey
[Install]
RequiredBy=systemd-cryptsetup@machine\x2darea.service
EOF
  sed -i '/^machine-area /d' /etc/crypttab
  echo "machine-area $IMG /run/machine-area.key headless=yes,keyfile-erase,nofail" >> /etc/crypttab
  cat > /etc/systemd/system/var-lib-rouge-area.mount <<'EOF'
[Unit]
After=systemd-cryptsetup@machine\x2darea.service
Requires=systemd-cryptsetup@machine\x2darea.service
[Mount]
What=/dev/mapper/machine-area
Where=/var/lib/rouge/area
Type=btrfs
[Install]
WantedBy=local-fs.target
EOF
  systemctl daemon-reload
  systemctl enable machine-area-key.service var-lib-rouge-area.mount
  cat /etc/crypttab
  ;;
computekey)
  umask 077; t0=$(date +%s%N)
  if tpm_secret /run/machine-area.key; then echo "machine-area key computed in $(( ($(date +%s%N)-t0)/1000000 )) ms"
  else echo "TPM refused: $(cat /run/ma-hmac.err | tail -1)"; rm -f /run/machine-area.key; fi
  exit 0
  ;;
adduser)  # $2 user: secret in ~/config/machine/area.key (home must be active), slot + token
  u=$2; h=/home/$u; d=$h/config/machine; mkdir -p "$d"; chmod 700 "$d"
  head -c 32 /dev/urandom > "$d/area.key"; chmod 400 "$d/area.key"; chown root:root "$d" "$d/area.key"
  tpm_secret /run/ma-add.key || { echo "need the area key"; exit 1; }
  x cryptsetup luksAddKey -q --pbkdf pbkdf2 --pbkdf-force-iterations 1000 --key-file /run/ma-add.key "$IMG" "$d/area.key"
  rm -f /run/ma-add.key
  slot=$(cryptsetup luksDump --dump-json-metadata "$IMG" | jq -r '.keyslots|keys|map(tonumber)|max')
  echo "{\"type\":\"rouge-user\",\"keyslots\":[\"$slot\"],\"user\":\"$u\"}" | x cryptsetup token import "$IMG"
  x cryptsetup open --test-passphrase "$IMG" --key-file "$d/area.key"
  ;;
removeuser)
  u=$2
  slot=$(cryptsetup luksDump --dump-json-metadata "$IMG" | jq -r --arg u "$u" '.tokens[]|select(.user==$u)|.keyslots[0]')
  tok=$(cryptsetup luksDump --dump-json-metadata "$IMG" | jq -r --arg u "$u" '.tokens|to_entries[]|select(.value.user==$u)|.key')
  echo "user $u: slot $slot token $tok"
  cp "/home/$u/config/machine/area.key" /run/old-$u.key 2>/dev/null
  x cryptsetup token remove --token-id "$tok" "$IMG"
  # -q: batch mode needs no passphrase while other slots remain (a key file from the
  # slot being killed is refused, rc=2)
  x cryptsetup luksKillSlot -q "$IMG" "$slot"
  echo "old secret after removal (must fail):"; x cryptsetup open --test-passphrase "$IMG" --key-file /run/old-$u.key
  rm -f /run/old-$u.key
  cryptsetup luksDump "$IMG" | sed -n '/Keyslots:/,/Digests:/p' | grep -E '^ +[0-9]+: '
  ;;
verify)
  echo "== $(date -u +%T) after boot"
  systemctl status machine-area-key.service --no-pager | tail -4
  systemctl status 'systemd-cryptsetup@machine\x2darea.service' --no-pager | tail -6
  ls -la /run/machine-area.key 2>&1
  findmnt /var/lib/rouge/area; ls -la /var/lib/rouge/area/shared
  cryptsetup luksDump "$IMG" | sed -n '/Keyslots:/,$p' | grep -E '^ +[0-9]+: |type|user|Tokens'
  ;;
tokens)
  echo "== does systemd-cryptsetup use enrolled tokens when a key file is given?"
  # The area stays open; test activations use a second mapping name (mt).
  tpm_secret /run/ma-t.key
  # enroll an ordinary sealed systemd-tpm2 token (what an attacker could plant) as a new slot
  x env PASSWORD= systemd-cryptenroll --unlock-key-file=/run/ma-t.key --tpm2-device=auto --tpm2-pcrs=7 "$IMG"
  head -c 32 /dev/urandom > /run/wrong.key
  for opts in "headless=yes" "headless=yes,token-timeout=0" "headless=yes,tpm2-device=" ; do
    echo "-- key file WRONG, options: $opts"
    /usr/lib/systemd/systemd-cryptsetup attach mt "$IMG" /run/wrong.key "$opts"; echo "[rc=$?]"
    [ -e /dev/mapper/mt ] && { echo "OPENED (a token was used)"; /usr/lib/systemd/systemd-cryptsetup detach mt; } || echo "not opened"
  done
  echo "-- no key file (none), headless"
  /usr/lib/systemd/systemd-cryptsetup attach mt "$IMG" - "headless=yes"; echo "[rc=$?]"
  [ -e /dev/mapper/mt ] && { echo "OPENED via token"; /usr/lib/systemd/systemd-cryptsetup detach mt; }
  echo "-- plain cryptsetup open --key-file WRONG (no token use expected)"
  cryptsetup open "$IMG" mt --key-file /run/wrong.key; echo "[rc=$?]"
  echo "-- plain cryptsetup open with no key file and no tty (tokens are tried by default)"
  cryptsetup open "$IMG" mt </dev/null; echo "[rc=$?]"; [ -e /dev/mapper/mt ] && { echo "OPENED via token"; cryptsetup close mt; }
  echo "-- plain cryptsetup --token-only"
  cryptsetup open --token-only "$IMG" mt; echo "[rc=$?]"; [ -e /dev/mapper/mt ] && { echo "OPENED via token"; cryptsetup close mt; }
  # remove the planted token and its slot again
  tslot=$(cryptsetup luksDump --dump-json-metadata "$IMG" | jq -r '.tokens[]|select(.type=="systemd-tpm2")|.keyslots[0]')
  x systemd-cryptenroll --unlock-key-file=/run/ma-t.key --wipe-slot=tpm2 "$IMG"
  rm -f /run/ma-t.key /run/wrong.key
  ;;
refuse)
  echo "== extend PCR 16 so the policy no longer matches (stands in for a changed boot)"
  tpm2_pcrextend 16:sha256=$(printf '%064d' 1)
  /usr/local/sbin/machine-area computekey
  echo "== a signed-in user's slot opens the area instead"
  u=$2; systemctl stop var-lib-rouge-area.mount 'systemd-cryptsetup@machine\x2darea.service'
  t0=$(date +%s%N)
  x cryptsetup open "$IMG" machine-area --key-file /home/$u/config/machine/area.key
  echo "opened by $u's slot in $(( ($(date +%s%N)-t0)/1000000 )) ms"
  mount /dev/mapper/machine-area /var/lib/rouge/area && ls /var/lib/rouge/area/shared
  echo "(re-enrolling the TPM slot needs the TPM to compute again, i.e. a good boot; PCR 16 resets at reboot)"
  ;;
*) echo "usage: $0 setup|computekey|adduser U|removeuser U|verify|tokens|refuse U"; exit 2 ;;
esac
