# The TEST/dev image's container policy (task T1546, spec 21 section 8): what
# is pulled from ghcr.io/rougeos/rouge-dev is taken only with a signature by
# a TEST key whose certificate one of the two TEST image roots issued, whoever asks
# for it (rouge-update, a typed bootc command). Everything else is accepted as
# before. The firmware never trusts an image root. The roots are with the owner, offline; the key that signs is in
# GitHub (.github/workflows/base.yml, job dev-sign; os/tools/dev-keys).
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
  - install -Dm644 -t "%{install-root}%{indep-libdir}/rouge/keys" TEST-dev-roots.pem
