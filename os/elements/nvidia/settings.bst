# The modprobe settings that make an Nvidia card use Nvidia's modules
# rather than nouveau (os/files/nvidia/nvidia.conf; spec 28). Part of
# nvidia/stack.bst.
kind: manual

sources:
- kind: local
  path: files/nvidia

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 nvidia.conf "%{install-root}%{indep-libdir}/modprobe.d/50-rouge-nvidia.conf"
