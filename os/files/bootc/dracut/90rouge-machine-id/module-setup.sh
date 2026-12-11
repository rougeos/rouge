#!/bin/bash
# dracut module: derive the machine ID from the TPM in the initrd, before
# the system's PID 1 reads /etc/machine-id (spec 04 section 8.4, simplified;
# see rouge-machine-id.sh).

check() {
    require_binaries tpm2_createprimary tpm2_hmac || return 1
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
    inst_multiple tpm2_createprimary tpm2_hmac cut mktemp
    inst_libdir_file "libtss2-tcti-device.so*"
    inst_script "$moddir/rouge-machine-id.sh" /usr/lib/rouge/machine-id-from-tpm
    inst_simple "$moddir/rouge-machine-id.service" "$systemdsystemunitdir/rouge-machine-id.service"
    $SYSTEMCTL -q --root "$initdir" add-wants initrd.target rouge-machine-id.service
}
