# TEST IMAGE ONLY (task T1757): a stand-in for the first start's setup, at the
# path where the real program will be (os/docs/setup.md). It goes when that
# program is in the image.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-setup-standin

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst
- services/setup/setup.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 program "%{install-root}%{libexecdir}/rouge-setup/program"
  - install -Dm644 50-rouge-test-standin.conf "%{install-root}%{indep-libdir}/systemd/system/rouge-setup-first.service.d/50-rouge-test-standin.conf"
