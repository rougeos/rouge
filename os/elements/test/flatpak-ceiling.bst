# TEST IMAGE ONLY: the TEST image's Flatpak ceiling (os/docs/flatpak-ceiling.md,
# task T277), read by our Flatpak's patch 0003 at
# /usr/share/rouge/flatpak/ceiling: the owner's rulings (D190), with the
# points asked again in an #open block and what needs the person's yes
# in a #yes block, both of which os/tools/flatpak-ceiling-lint refuses
# on a product image. The product image carries no ceiling: there, no
# app is granted anything.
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
  - install -Dm644 ceiling "%{install-root}%{datadir}/rouge/flatpak/ceiling"
