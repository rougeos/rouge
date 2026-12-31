# Kernel settings that narrow what a program reaches, in every image
# (files/hardening): only a parent may attach to a running program; only
# root's programs read the kernel's log; the running kernel is not replaced
# by another; opening a socket loads no module that nothing here uses, and a
# Bluetooth adapter brings its protocols; and only root changes which terminal
# is in front (task T1980): the text console's own switch keys are off, except
# on a development image. And what of a person's is read at a sign-in
# (T2157): no container unit files and no temporary-file rules of theirs,
# and no lingering that a person turns on themselves.
# Listed by rouge/system.bst.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/hardening

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/sysctl.d" 60-rouge-ptrace.conf 60-rouge-kernel-log.conf 60-rouge-kernel-stays.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/modprobe.d" 60-rouge-no-autoload.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/udev/rules.d" 60-rouge-bluetooth-protocols.rules
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" 10-rouge-front.rules 10-rouge-linger.rules
  - install -Dm644 -t "%{install-root}%{indep-libdir}/environment.d" 60-rouge-containers.conf
  - |
    for u in systemd-tmpfiles-setup systemd-tmpfiles-clean; do
      install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/user/${u}.service.d" 50-rouge-image-rules.conf
    done
  - install -Dm755 console-keys "%{install-root}%{libexecdir}/rouge/console-keys"
  - install -Dm644 50-rouge-console-keys.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-vconsole-setup.service.d/50-rouge-console-keys.conf"
