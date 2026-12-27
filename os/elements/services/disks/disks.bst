# rouge-disks (T2034): external disks, for the person at the screen. What is
# here so far is its user and its interface (os/services/disks). What the base
# gives it is in an element of its own (rouge/disks-rights.bst). In the
# TEST/dev image only until both outside readings are done
# (os/files/product-absent).
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: services/disks
  directory: services/disks

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/disks-rights.bst

variables:
  name: rouge-disks
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/%{name}" services/disks/com.rougeos.Disks.varlink
  - install -Dm644 services/disks/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-disks.conf"
