# TEST/dev IMAGE ONLY (task T214, os/docs/install.md): rouge-install, the
# command that installs this image onto a disk, wiping it whole, from the
# image started from a USB stick. It asks for the disk's name typed back and
# refuses the disk the system runs from. The product image does not carry
# it; the lint job checks.
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-install

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 rouge-install "%{install-root}%{bindir}/rouge-install"
