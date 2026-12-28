# TEST IMAGE ONLY: the TEST image's Flatpak ceiling (os/docs/flatpak-ceiling.md,
# task T277), read by our Flatpak's patch 0003 at
# /usr/share/rouge/flatpak/ceiling: the owner's rulings (D190, D196,
# D451), with what needs the person's yes in a #yes block, which
# os/tools/flatpak-ceiling-lint refuses on a product image. The product
# image carries no ceiling yet: there, no app is granted anything. Its
# list is os/files/flatpak-ceiling/ceiling.
# And the list of the tests' own apps whose publisher this image confirms
# (task T1733; os/docs/apps-service.md, "About(id)"), read by rouge-apps: an
# app that nobody confirmed is a question at its first start. No product image
# may have it (os/files/product-absent).
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-flatpak

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/flatpak" ceiling confirmed
