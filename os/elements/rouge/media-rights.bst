# What the base gives rouge-media (services/media/media.bst; T2628): the bound
# on all its streams together. A .slice is not among the files a service's own
# element may install.
# License texts: none. Only our own two unit files.
kind: manual

sources:
- kind: local
  path: files/services/media
  directory: media

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/user" media/session-media.slice media/session-media-streams.slice
