# The description of the graphics cards for containers (CDI; spec 37; task
# T1562): the program that writes /run/cdi from the cards there are, its unit,
# and the udev rule that starts it (files/gpu-cdi). In every image; in rouge-nvidia it
# also reads the list of Nvidia's files (nvidia/userspace.bst). Listed by
# rouge/system.bst.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/gpu-cdi

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# sh, sed, sort, readlink, cat, mv. systemd and udev are the base image's.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 rouge-gpu-cdi "%{install-root}%{libexecdir}/rouge/gpu-cdi"
  - install -Dm644 rouge-gpu-cdi.service "%{install-root}%{indep-libdir}/systemd/system/rouge-gpu-cdi.service"
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../rouge-gpu-cdi.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-gpu-cdi.service"
  - install -Dm644 61-rouge-gpu-cdi.rules "%{install-root}%{indep-libdir}/udev/rules.d/61-rouge-gpu-cdi.rules"
