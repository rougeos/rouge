# Small configuration files of the Apple Silicon hardware variant: modprobe
# policy for apple-sep, udev rules for PCIe runtime PM / SEP / audio sensors,
# bootc kargs additions, and dracut initramfs driver drop-in.
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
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
  path: files/variants/apple/audio-dsp
  directory: usr/share/rouge/variants/apple/audio-dsp
- kind: local
  path: files/variants/apple/pipewire
  directory: usr/share/pipewire/pipewire.conf.d
- kind: local
  path: files/variants/apple/wireplumber
  directory: usr/share/wireplumber/wireplumber.conf.d
- kind: local
  path: files/variants/apple/wireplumber-scripts
  directory: usr/share/rouge/variants/apple/wireplumber
- kind: local
  path: files/variants/apple/ucm2
  directory: usr/share/alsa/ucm2
- kind: local
  path: files/variants/apple/power
  directory: usr/share/rouge/variants/apple/power
