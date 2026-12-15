# TEST IMAGE ONLY, x86_64: the lab's Nvidia proof (spec 28). Nvidia's open
# kernel modules and the minimum of its userspace, plus the modprobe
# settings that decide whether they load at boot.
kind: manual

sources:
- kind: local
  path: files/nvidia

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- nvidia/kernel-modules.bst
- nvidia/userspace.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 lab-nvidia.conf "%{install-root}%{indep-libdir}/modprobe.d/50-rouge-lab-nvidia.conf"
