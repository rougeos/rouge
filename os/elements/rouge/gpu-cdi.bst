# The description of the graphics cards for containers (CDI; spec 37; task
# T1562): the program that writes /run/cdi from the cards there are, and the
# udev rule that runs it (files/gpu-cdi). In every image; in rouge-nvidia it
# also reads the list of Nvidia's files (nvidia/userspace.bst). Listed by
# rouge/system.bst.
kind: manual

sources:
- kind: local
  path: files/gpu-cdi

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# sh, sed, sort, readlink, mv; flock (util-linux). udev, which runs it, and
# systemd-cat are the base image's.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/util-linux.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 rouge-gpu-cdi "%{install-root}%{libexecdir}/rouge/gpu-cdi"
  - install -Dm644 61-rouge-gpu-cdi.rules "%{install-root}%{indep-libdir}/udev/rules.d/61-rouge-gpu-cdi.rules"
