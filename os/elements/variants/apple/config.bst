# Small configuration files of the Apple Silicon hardware variant: modprobe
# policy for apple-sep, udev rules for PCIe runtime PM / SEP / audio sensors,
# bootc kargs additions, and dracut initramfs driver drop-in.
kind: import

sources:
- kind: local
  path: files/variants/apple/modprobe.d
  directory: usr/lib/modprobe.d
- kind: local
  path: files/variants/apple/udev
  directory: usr/lib/udev/rules.d
- kind: local
  path: files/variants/apple/kargs.d
  directory: usr/lib/bootc/kargs.d
- kind: local
  path: files/variants/apple/dracut.conf.d
  directory: usr/lib/dracut/dracut.conf.d
- kind: local
  path: files/variants/apple/systemd
  directory: usr/lib/systemd/system
- kind: local
  path: files/variants/apple/sysusers
  directory: usr/lib/sysusers.d
- kind: local
  path: files/variants/apple/dbus/system.d
  directory: usr/share/dbus-1/system.d
- kind: local
  path: files/variants/apple/dbus/system-services
  directory: usr/share/dbus-1/system-services
