# TEST/dev IMAGE ONLY (task T260, stage 3): machine-secret's stand-in keeper,
# `none`, and the TEST image's list that appends it after the image's own
# (tpm2 first). With it, a machine without a TPM (a Mac's VM, a PC without
# one) opens its machine area and keeps its accounts on the TEST/dev image;
# the area says at every opening that it is not protected against someone
# holding the disk. Never in a product image: listed in
# os/files/product-absent, and the lint job checks that a product image's
# list is tpm2 alone and that it has no `none`.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/machine-area

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# Python (its hmac and hashlib) comes with the image (rouge/system.bst).
depends:
- rouge/machine-area.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 machine-secret-none "%{install-root}%{libexecdir}/rouge/machine-secret.d/none"
  - install -Dm644 backends-test "%{install-root}%{indep-libdir}/rouge/machine-secret/backends-test"
