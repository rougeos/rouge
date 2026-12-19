#!/bin/sh
# Write this machine's ID to $1 (the new root's in-memory /etc/machine-id),
# so that the ID is the same at every start although /etc is rebuilt each
# time (spec 04 section 8.4; task T260 for a machine without a TPM).
#
# With a TPM (/usr/lib/rouge/tpm-expected says one is there or expected):
# derived from it, as before. An HMAC key is created as a primary object in
# the TPM's owner hierarchy. A primary object is derived from the
# hierarchy's seed and its template, so the same key comes back at every
# boot without storing anything; clearing the TPM replaces the seed. The ID
# is the HMAC of a fixed label, formatted as a version 4 UUID, as systemd
# does. If the TPM does not answer in 5 s, nothing is written and systemd
# makes a new ID for this start, as before.
#
# With no TPM (the firmware says there is none): the ID kept in the file
# machine-id at the top of the @machine subvolume, read here from the root's
# own btrfs filesystem. rouge-machine-id-keep.service writes it at the first
# start, from the ID systemd made at random for that start, so the first
# start's ID is every later start's. A file that is not exactly one valid ID,
# root's alone, is refused: nothing is written, the file is left as it is
# for a person to look at, and the keep service fails with the reason.
#
# The outcome is written to /run/rouge/machine-id-source (carried into the
# system with /run) for rouge-machine-id-keep.service: "tpm", "tpm-absent"
# (a TPM was expected and did not answer), "stored", "new" (no file yet) or
# "bad: <reason>".
#
# Simplified from spec 04 section 8.4: the TPM key is not yet bound to our
# signed boot policy, so another system booted on this machine can derive
# the same ID. The machine ID is an identifier, not a secret; the kept file
# is readable by whoever has the disk, as /etc/machine-id is on any Linux.
set -eu
target="$1"
status=/run/rouge/machine-id-source
mkdir -p /run/rouge

say() { echo "rouge-machine-id: $*"; }
outcome() { printf '%s\n' "$1" > "$status"; }

from_tpm() {
    i=0
    while [ ! -e /dev/tpmrm0 ] && [ "$i" -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
    if [ ! -e /dev/tpmrm0 ]; then
        outcome tpm-absent
        say "no TPM answered; the machine ID changes at every boot"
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
    outcome tpm
    say "machine ID derived from the TPM: $id"
}

# The kept ID in folder $1 (the top of @machine, mounted read-only): its
# value on stdout, or the reason it is refused on stderr and exit 1, or
# exit 2 when there is none yet.
read_kept() {
    f="$1/machine-id"
    n="@machine/machine-id"
    if [ -L "$1" ] || [ ! -d "$1" ]; then
        echo "the top of @machine is not a folder" >&2; return 1
    fi
    if [ -L "$f" ]; then
        echo "$n is a link" >&2; return 1
    fi
    [ -e "$f" ] || return 2
    if [ ! -f "$f" ]; then
        echo "$n is not a regular file" >&2; return 1
    fi
    # Root's alone, as rouge-machine-id-keep writes it.
    if [ "$(stat -c '%u %a' "$f")" != "0 600" ]; then
        echo "$n is not owned by root with mode 600 ($(stat -c '%u %a' "$f"))" >&2; return 1
    fi
    # Exactly one ID: 32 lowercase hexadecimal digits and a newline.
    if [ "$(wc -c < "$f")" -ne 33 ]; then
        echo "$n is not 33 bytes long" >&2; return 1
    fi
    id=
    IFS= read -r id < "$f" || true
    case "$id" in
        *[!0-9a-f]*) echo "$n does not hold a machine ID" >&2; return 1 ;;
    esac
    if [ "${#id}" -ne 32 ] || [ "$id" = 00000000000000000000000000000000 ]; then
        echo "$n does not hold a machine ID" >&2; return 1
    fi
    printf '%s\n' "$id"
}

from_machine() {
    # Whatever stops this function early (a command that fails under set -e)
    # is said to the keep service, which fails and says so: never a silent
    # new ID.
    trap '[ -s "$status" ] || outcome "bad: the initramfs could not read @machine (exit $?)"' EXIT
    # The root's btrfs filesystem: the device mounted with the @os
    # subvolume (bootc's root setup has mounted it by now); @machine is a
    # subvolume of the same filesystem (decision D101).
    dev=$(awk '$4 == "/@os" { for (i = 7; $i != "-"; i++); if ($(i + 1) == "btrfs") { print $(i + 2); exit } }' /proc/self/mountinfo)
    if [ -z "$dev" ]; then
        outcome "bad: the root's btrfs filesystem was not found"
        say "the root's btrfs filesystem was not found; the machine ID changes at every boot"
        exit 0
    fi
    m=$(mktemp -d)
    if ! mount -t btrfs -o ro,nosuid,nodev,noexec,subvol=/@machine "$dev" "$m"; then
        rmdir "$m" 2>/dev/null || true
        outcome "bad: @machine could not be mounted"
        say "@machine could not be mounted; the machine ID changes at every boot"
        exit 0
    fi
    rc=0
    id=$(read_kept "$m" 2>"$m.err") || rc=$?
    why=$(cat "$m.err" 2>/dev/null || true)
    rm -f "$m.err"
    umount "$m" || true
    rmdir "$m" 2>/dev/null || true
    case "$rc" in
        0)
            printf '%s\n' "$id" > "$target"
            outcome stored
            say "no TPM on this machine ($1); machine ID kept on @machine: $id"
            ;;
        2)
            outcome new
            say "no TPM on this machine ($1); no machine ID kept yet: this start's will be kept"
            ;;
        *)
            outcome "bad: ${why:-unreadable}"
            say "no TPM on this machine ($1); the kept machine ID is refused: ${why:-unreadable}; it is left as it is, and this start's ID is not kept"
            ;;
    esac
}

# Only tpm-expected's own "no" (exit 1) skips the TPM: if the check itself
# cannot run (126, 127) or fails otherwise, the TPM is waited for as before.
rc=0
why=$(/usr/lib/rouge/tpm-expected) || rc=$?
if [ "$rc" -eq 1 ]; then
    from_machine "$why"
else
    from_tpm
fi
