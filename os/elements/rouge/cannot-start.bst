# The screen of a computer that cannot start (os/docs/cannot-start.md; task
# T1540, D425): a UEFI application of ours, one C file built with clang and
# lld-link alone, no EFI library. os/tools/seal-image signs it. Nothing puts
# it on the EFI partition yet (T1540, part 2).
kind: manual

sources:
- kind: local
  path: files/stop

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/llvm.bst
- freedesktop-sdk.bst:components/python3.bst

variables:
  # A PE file: nothing to strip.
  strip-binaries: ''

config:
  build-commands:
  - ./build.sh out %{arch}
  install-commands:
  - install -Dm644 out/cannot-start.efi "%{install-root}%{indep-libdir}/rouge/stop/cannot-start.efi"
