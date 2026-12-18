# TEST IMAGE ONLY (task T085): the program the memory tests run inside the
# booted image (integrity test M1): a memory filler with a realistic mix of
# content, a stand-in for the desktop's own process that measures how late
# it runs, and a fork bomb.
kind: manual

sources:
- kind: local
  path: files/test-memory

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm755 rouge-test-memload "%{install-root}%{libexecdir}/rouge/test-memload"
  - install -Dm755 rouge-test-memory "%{install-root}%{libexecdir}/rouge/test-memory"
