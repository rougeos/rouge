#!/bin/bash
# dracut module: an initrd that fails counts the start before it restarts
# (T1540; see rouge-boot-failed.sh).

check() {
    require_binaries mount umount chattr sync rm poweroff || return 1
    return 255
}

install() {
    inst_multiple mount umount mv sync mkdir cat tail tr rm chattr sleep poweroff
    inst_hook shutdown-emergency 50 "$moddir/rouge-boot-failed.sh"
}
