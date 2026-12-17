kind: compose

build-depends:
- oci/nvidia/stack.bst

config:
  exclude:
  - debug
  - devel
  - doc
  - extra
  - static-blocklist
  # Test-only files that elements shared with the TEST image carry (our
  # kernel's test module, kernel/linux.bst).
  - rouge-test
