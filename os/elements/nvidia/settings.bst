# The modprobe settings that make an Nvidia card use Nvidia's modules
# rather than nouveau (os/files/nvidia/nvidia.conf; spec 28), and the udev
# rule and program that make the driver's device nodes when it loads
# (60-rouge-nvidia.rules, nvidia-device-nodes; task T234). Our own files:
# Nvidia's are not changed (D156). Part of nvidia/stack.bst.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/nvidia

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# nvidia-device-nodes: sh, sed, stat, mknod, chown, chmod, mv (udev, which
# runs it, is the base image's).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 nvidia.conf "%{install-root}%{indep-libdir}/modprobe.d/50-rouge-nvidia.conf"
  - install -Dm644 60-rouge-nvidia.rules "%{install-root}%{indep-libdir}/udev/rules.d/60-rouge-nvidia.rules"
  - install -Dm755 nvidia-device-nodes "%{install-root}%{libexecdir}/rouge/nvidia-device-nodes"
