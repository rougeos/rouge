# /keys/linux-module-cert.crt, where freedesktop-sdk's kernel configuration
# looks for the module-signing certificate, as a link into /tmp: staged
# dependencies are read-only, and kernel/linux.bst generates the
# certificate in /tmp during its own build.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - mkdir -p "%{install-root}/keys"
  - ln -s /tmp/rouge-module-key/cert.pem "%{install-root}/keys/linux-module-cert.crt"
