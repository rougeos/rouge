# Build-time helpers for the OCI image step, and how the image is cut into
# layers (spec 29). Not part of the image.
kind: manual

sources:
- kind: local
  path: files/oci

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 normalize-layers.py "%{install-root}%{libexecdir}/rouge/normalize-layers"
  # How the image is cut into layers (spec 29).
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/layers" layers/config.json
