# What the base gives the service rouge-disks (T2034), and takes from
# everybody else: which disks it may read and what their folders are called
# (udev), what may be asked of udisks and by whom (polkit, the bus), how a
# volume is opened, the folder of its files, and its start with a person's
# sign-in. Apart from the service's own element (services/disks/disks.bst),
# whose files os/tools/service-check holds to units that run as its own user
# and to none of these: so a change to the service cannot widen its rights.
#
# Only with the service: without it, these files leave nobody but root who can
# open a disk.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/disks-rights

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:components/udisks.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/udev/rules.d" 59-rouge-disks.rules 75-rouge-disks.rules
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 60-rouge-disks.rules
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge-disks.conf
  # udisks reads this file in /etc and nowhere else.
  - install -Dm644 -t "%{install-root}%{sysconfdir}/udisks2" mount_options.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/tmpfiles.d" rouge-disks-state.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system/user@.service.d" 60-rouge-disks-service.conf

# The bus file that comes with udisks is left out: ours stands alone for that
# name, and the image is not made with another file that speaks of it. Done
# when the image is composed, as it is another element's file.
#
# Nor is it made with a program that opens one of these file systems in the
# kernel's place (such as ntfs-3g): it can still write after the volume is
# closed, and what rouge-disks looks at before it says `done` is the kernel's.
public:
  bst:
    integration-commands:
    - |
      cd "%{datadir}/dbus-1/system.d"
      rm org.freedesktop.UDisks2.conf
      others="$(grep -rlF '"org.freedesktop.UDisks2"' . %{sysconfdir}/dbus-1 | grep -vx './rouge-disks.conf' || true)"
      if [ -n "${others}" ]; then echo "another bus file for the disks: ${others}" >&2; exit 1; fi
    - |
      for kind in vfat msdos exfat ntfs lowntfs ext2 ext3 ext4 xfs btrfs f2fs hfs iso9660 udf; do
        for helper in %{bindir}/mount.${kind}* %{sbindir}/mount.${kind}* %{bindir}/${kind}-3g*; do
          if [ -e "${helper}" ]; then echo "a disk would be opened by ${helper}, and not by the kernel" >&2; exit 1; fi
        done
      done
