# TEST IMAGE ONLY: the TEST image's Flatpak ceiling (os/docs/flatpak-ceiling.md,
# task T277), read by our Flatpak's patch 0003 at
# /usr/share/rouge/flatpak/ceiling. It keeps Flatpak's own behaviour as
# closely as a list can until the owner rules on the permission audit
# (D184): every OPEN-ANY line is reported as open by
# os/tools/flatpak-ceiling-lint, which refuses any on a product image.
# The product image carries no ceiling: there, no app is granted anything.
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
  - install -Dm644 ceiling-%{arch} "%{install-root}%{datadir}/rouge/flatpak/ceiling"
