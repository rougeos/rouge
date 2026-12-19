# The relink kit of the pages16k kernel (variants/pages16k/kernel.bst), as
# kernel/relink-kit.bst is ours: part of the sealing tools when the image
# is built with --option variant pages16k, never of the image.
kind: filter

build-depends:
- variants/pages16k/kernel.bst

config:
  include:
  - devel
