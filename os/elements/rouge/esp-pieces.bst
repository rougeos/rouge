# A hardware variant's boot bundle on the EFI partition (task T261;
# os/docs/hardware-variant.md, "Boot pieces on the EFI partition"): the
# program, its two units and a drop-in for bootc's finalize unit. In no generic image: the variant that declares a
# bundle lists this element.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/bootc/rouge-esp-pieces
  directory: program
- kind: local
  path: files/esp-pieces

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/grep.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst
- rouge/bootc.bst
- rouge/machine-area.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 program/rouge-esp-pieces "%{install-root}%{libexecdir}/rouge/esp-pieces"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-esp-pieces.service rouge-esp-pieces-confirm.service
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-esp-pieces.service ../rouge-esp-pieces-confirm.service "%{install-root}%{unitdir}/multi-user.target.wants/"
  # The drop-in replaces bootc's stop command with `gate` and then that same
  # command: the build stops when bootc's unit says anything else.
  - test "$(grep '^ExecStop=' %{indep-libdir}/systemd/system/bootc-finalize-staged.service)" = "ExecStop=/usr/bin/bootc composefs-finalize-staged"
  - install -Dm644 finalize-gate.conf "%{install-root}%{unitdir}/bootc-finalize-staged.service.d/50-rouge-esp-pieces.conf"
  # Its folder's size limit in the machine area (files/machine-area).
  - install -Dm644 area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-esp-pieces.conf"
