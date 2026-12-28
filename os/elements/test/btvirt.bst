# TEST IMAGE ONLY (task T896): btvirt, BlueZ's own program for its tests. It
# makes virtual Bluetooth controllers through the kernel's hci_vhci, which
# see and pair with each other: integrity test BT1 pairs two of them.
# freedesktop-sdk builds BlueZ without its test programs, so this one is
# compiled here, from the same sources, with the files its Makefile.tools
# names and no configure step.
kind: manual

(@):
- freedesktop-sdk.bst:elements/include/bluez.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

config:
  build-commands:
  - |
    gcc %{target_flags} -D_GNU_SOURCE -DVERSION='"test"' -I. -Ilib -o btvirt \
      emulator/{main,serial,server,vhci,btdev,bthost,smp,phy,le,vhost,virtio,timetravel,vconsole,ttclient,timeout}.c \
      src/shared/{mainloop,mainloop-notify,io-mainloop,util,queue,crypto,ecc,ad}.c \
      lib/bluetooth/{bluetooth,hci,uuid}.c

  install-commands:
  - install -Dm755 btvirt "%{install-root}%{libexecdir}/rouge-test/btvirt"
  # BlueZ's license texts, as freedesktop-sdk's elements install them (T1730).
  - |
    %{install-licenses}
