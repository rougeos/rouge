#!/bin/sh
# Write a machine ID derived from the TPM to $1 (the new root's in-memory
# /etc/machine-id), so the ID is the same at every boot of this machine
# although /etc is rebuilt each time, and changes when the TPM is cleared
# (factory reset). Without a TPM nothing is written and systemd makes a new
# ID for each boot.
#
# How: an HMAC key is created as a primary object in the TPM's owner
# hierarchy. A primary object is derived from the hierarchy's seed and its
# template, so the same key comes back at every boot without storing
# anything; clearing the TPM replaces the seed. The ID is the HMAC of a
# fixed label, formatted as a version 4 UUID, as systemd does.
#
# Simplified from spec 04 section 8.4: the key is not yet bound to our
# signed boot policy, so another system booted on this machine can derive
# the same ID. The machine ID is an identifier, not a secret.
set -eu
target="$1"
i=0
while [ ! -e /dev/tpmrm0 ] && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
if [ ! -e /dev/tpmrm0 ]; then
    echo "rouge-machine-id: no TPM; the machine ID changes at every boot"
    exit 0
fi
export TPM2TOOLS_TCTI=device:/dev/tpmrm0
d=$(mktemp -d)
trap 'rm -rf "$d"' EXIT
# Attributes of an unrestricted signing key: tpm2_createprimary's default
# ones are a storage key's (restricted, decrypt), which a keyed-hash key
# with the HMAC scheme cannot have; the TPM refused it ("unsupported or
# incompatible scheme", integrity run 48923250018, E1).
# noda: no dictionary-attack protection, which guards nothing for a key
# with an empty authorization value. Without it, power cuts after the key
# was used counted as failed authorizations, and after three (swtpm's
# limit) the TPM refused the key (spec 23, Part B).
tpm2_createprimary -Q -C o -G hmac -g sha256 \
    -a 'fixedtpm|fixedparent|sensitivedataorigin|userwithauth|sign|noda' -c "$d/key.ctx"
printf 'rouge machine-id v1' > "$d/label"
h=$(tpm2_hmac -c "$d/key.ctx" -g sha256 --hex "$d/label")
h=$(printf '%s' "$h" | cut -c1-32)
v=$(printf '%x' $(( (0x$(printf '%s' "$h" | cut -c17) & 3) | 8 )))
id="$(printf '%s' "$h" | cut -c1-12)4$(printf '%s' "$h" | cut -c14-16)${v}$(printf '%s' "$h" | cut -c18-32)"
printf '%s\n' "$id" > "$target"
echo "rouge-machine-id: machine ID derived from the TPM: $id"
