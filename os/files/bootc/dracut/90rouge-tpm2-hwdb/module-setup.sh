#!/bin/bash
# dracut module: udev's hardware database for the initrd, built from the TPM
# entries alone (spec 24 section 12.12).
#
# dracut's own hwdb module copies the whole database (13.9 MB uncompressed),
# and the initrd needs one entry of it: systemd's TPM setup in the initrd
# (systemd-tpm2-setup-early) reads TPM2_BROKEN_NVPCR, which udev's rule
# 60-tpm2-id.rules imports from 60-tpm2.hwdb, to leave alone the NvPCRs of
# TPMs whose firmware is known to break them. No rule that finds a disk
# reads the database. The full module is left out in 10-rouge.conf.
# The entries are our copy of systemd's (60-tpm2.hwdb, beside this file).

check() {
    require_binaries systemd-hwdb || return 1
    return 255
}

depends() {
    echo udev-rules
    return 0
}

install() {
    local full="${dracutsysrootdir-}${udevdir}/hwdb.bin"
    local tmp prop
    # Every TPM2_ property of the system's full database must be in our copy.
    [[ -f $full ]] || {
        derror "rouge-tpm2-hwdb: $full is missing"
        return 1
    }
    for prop in $(grep -a -o 'TPM2_[A-Z0-9_]*' "$full" | sort -u); do
        grep -q "^ ${prop}=" "$moddir/60-tpm2.hwdb" || {
            derror "rouge-tpm2-hwdb: the system's hwdb has ${prop}, missing from 60-tpm2.hwdb"
            return 1
        }
    done
    tmp=$(mktemp -d "${DRACUT_TMPDIR:-/var/tmp}/rouge-hwdb.XXXXXX")
    # (not install(1): inside install() the name is this function)
    mkdir -p "$tmp/usr/lib/udev/hwdb.d"
    cp "$moddir/60-tpm2.hwdb" "$tmp/usr/lib/udev/hwdb.d/60-tpm2.hwdb"
    if ! systemd-hwdb update --strict --usr --root "$tmp"; then
        rm -rf "$tmp"
        derror "rouge-tpm2-hwdb: systemd-hwdb failed"
        return 1
    fi
    inst_simple "$tmp/usr/lib/udev/hwdb.bin" "${udevdir}/hwdb.bin"
    rm -rf "$tmp"

    # No NvPCRs (T1548; presets/50-rouge-no-nvpcr.conf): dracut's pcrextend
    # module copies systemd's definitions into the initramfs, where the TPM
    # setup would write them, so each is masked here as in the system.
    local def
    mkdir -p "${initdir}/etc/nvpcr"
    for def in "${dracutsysrootdir-}"/usr/lib/nvpcr/*.nvpcr; do
        [[ -e $def ]] || {
            derror "rouge-tpm2-hwdb: no NvPCR definition to mask"
            return 1
        }
        ln -s /dev/null "${initdir}/etc/nvpcr/${def##*/}" || return 1
    done
}
