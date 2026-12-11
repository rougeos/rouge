# Build-time helpers for the OCI image step. Not part of the image.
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
