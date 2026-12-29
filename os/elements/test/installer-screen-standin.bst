# TEST IMAGE ONLY (task T2512): a stand-in for the installer's screens, at the
# path where Kit's program will be (os/docs/install.md). It goes when that
# program is in the image.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-installer-screen-standin

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst
- services/setup/setup.bst
- test/gfx-client.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 program "%{install-root}%{libexecdir}/rouge-installer/program"
