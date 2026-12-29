# The TEST/dev image's container policy (task T1546, spec 21 section 8): what
# is pulled from ghcr.io/rougeos/rouge-dev is taken only with a signature by
# one of two TEST keys, whoever asks for it (rouge-update, a typed bootc
# command). Everything else is accepted as before. TEST keys: the first signs
# (.github/workflows/base.yml, job dev-sign), the second is the owner's spare.
# TEST/dev image only: no product image may trust them (D107, D133; what a
# product trusts is T246's), so this element is in os/files/product-absent.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/image-policy

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 policy.json "%{install-root}%{sysconfdir}/containers/policy.json"
  - install -Dm644 40-rouge-TEST-dev.yaml "%{install-root}%{sysconfdir}/containers/registries.d/40-rouge-TEST-dev.yaml"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/rouge/keys" TEST-dev-1.pub TEST-dev-2.pub
