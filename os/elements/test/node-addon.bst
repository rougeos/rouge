# TEST IMAGE ONLY (task T231): what the Node test runs inside the booted
# image (integrity test N1). A native module of ten lines, built here
# against rouge/nodejs.bst's installed headers with the image's compiler
# (N-API 8, no npm, no network), the script that uses what the desktop's
# apps use (check.mjs), and the program that runs it.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-node

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst

depends:
- rouge/nodejs.bst

variables:
  testdir: '%{libexecdir}/rouge-test/node'

config:
  build-commands:
  - gcc %{target_flags} -shared -fPIC -I%{includedir}/node -o addon.node addon.c

  install-commands:
  - install -Dm755 addon.node "%{install-root}%{testdir}/addon.node"
  - install -Dm644 check.mjs "%{install-root}%{testdir}/check.mjs"
  - install -Dm755 rouge-test-node "%{install-root}%{testdir}/rouge-test-node"
