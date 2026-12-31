# The initramfs, generated with dracut from the system itself, including
# bootc's 51bootc module so the composefs root can be mounted.
# Output: /usr/lib/modules/<version>/initramfs.img, where bootc expects it.
# License texts: none. It holds copies of the image's own files, whose texts the image has.
kind: script

build-depends:
- freedesktop-sdk.bst:components/fakecap.bst
- freedesktop-sdk.bst:vm/prepare-image.bst
- rouge/system.bst
- rouge/initial-scripts.bst

# A hardware variant's small config element (dracut.conf.d and modprobe.d
# files, not its full stack.bst so service changes never rebuild the
# initramfs; os/docs/hardware-variant.md, fourth place that names a variant
# beside rouge/system.bst, rouge/firmware.bst and rouge/seal-tools.bst).
(?):
- variant == "apple":
    build-depends:
      (>):
      - variants/apple/config.bst

environment:
  LD_PRELOAD: /usr/libexec/fakecap/fakecap.so
  FAKECAP_DB: /fakecap

variables:
  uuidnamespace: 3c6b3b4e-6f0a-4b47-9a55-0b8f3f1f6d21

config:
  commands:
  - mkdir -p /fakecap /tmp /var/tmp
  - prepare-image.sh --sysroot / --seed "%{uuidnamespace}" --noroot --noboot >/dev/null
  - echo '%{libdir}' >/etc/ld.so.conf
  - |
    version="$(ls -1 /usr/lib/modules)"
    [ "$(echo "${version}" | wc -l)" = 1 ]
    mkdir -p "%{install-root}/usr/lib/modules/${version}"
    dracut --verbose --force --reproducible --no-hostonly --no-machineid \
           --zstd \
           --kver "${version}" \
           "%{install-root}/usr/lib/modules/${version}/initramfs.img"
    lsinitrd "%{install-root}/usr/lib/modules/${version}/initramfs.img" | grep -E 'bootc|initramfs-setup' 
    # The hook of a start that fails is in (T1540), and the running system's
    # way for emergency mode, whose program is not here, is not.
    contents="$(lsinitrd "%{install-root}/usr/lib/modules/${version}/initramfs.img")"
    echo "${contents}" | grep -q 'shutdown-emergency/50-rouge-boot-failed.sh'
    # What the hook calls to turn the computer off, and what that is.
    echo "${contents}" | grep -Eq '(s?bin)/poweroff( -> .*systemctl)?$'
    echo "${contents}" | grep -Eq 'bin/systemctl$'
    if echo "${contents}" | grep -q '50-rouge-boot-failed.conf'; then exit 1; fi
    # The units that run the hook have no terminal (T2452).
    for u in emergency.service dracut-emergency.service; do
      echo "${contents}" | grep -q "$u.d/50-rouge-no-terminal.conf"
    done
    # PID 1 writes no status line there, which it would wait for.
    echo "${contents}" | grep -q 'systemd/system.conf.d/70-rouge-initrd-no-status.conf'
