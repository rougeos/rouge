#!/bin/bash
# dracut module: the machine ID in the initrd, before the system's PID 1
# reads /etc/machine-id: derived from the TPM, or, on a machine with none,
# kept on @machine (spec 04 section 8.4, simplified; task T260; see
# rouge-machine-id.sh).

check() {
    require_binaries tpm2_createprimary tpm2_hmac /usr/libexec/rouge/tpm-expected || return 1
    return 255
}

depends() {
    echo tpm2-tss
    return 0
}

installkernel() {
    instmods '=drivers/char/tpm'
}

install() {
    # Every command the two scripts run; a missing one stopped the first
    # version (rmdir: base run 50485552500, aarch64 on a Mac).
    inst_multiple tpm2_createprimary tpm2_hmac cut mktemp awk grep stat wc tail tr mount umount rmdir rm cat
    # The same check as the machine area's (rouge/machine-area.bst).
    inst_script /usr/libexec/rouge/tpm-expected /usr/lib/rouge/tpm-expected
    inst_libdir_file "libtss2-tcti-device.so*"
    inst_script "$moddir/rouge-machine-id.sh" /usr/lib/rouge/machine-id-from-tpm
    inst_simple "$moddir/rouge-machine-id.service" "$systemdsystemunitdir/rouge-machine-id.service"
    $SYSTEMCTL -q --root "$initdir" add-wants initrd.target rouge-machine-id.service
}
