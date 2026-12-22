# The relink kit of the Apple Silicon universal kernel
# (variants/apple/kernel.bst): part of the sealing tools when the image is
# built with --option variant apple, never part of the runtime image.
kind: filter

build-depends:
- variants/apple/kernel.bst

config:
  include:
  - devel
