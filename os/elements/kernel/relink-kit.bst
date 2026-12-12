# The relink kit of our kernel (kernel/linux.bst): vmlinux, the files the
# last build steps read, and the recorded commands, used by the signing
# step to write the module certificate into the kernel and rebuild its boot
# image (os/tools/seal-image). Part of the sealing tools, never of the
# image.
kind: filter

build-depends:
- kernel/linux.bst

config:
  include:
  - devel
