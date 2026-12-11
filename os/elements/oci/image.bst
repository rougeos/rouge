# The product image: a bootc OCI layout with one layer. No login of any kind.
kind: script

(@):
- include/oci-image.yml

build-depends:
- freedesktop-sdk.bst:components/fakecap.bst
- freedesktop-sdk.bst:components/oci-builder.bst
- freedesktop-sdk.bst:vm/prepare-image.bst
- rouge/oci-tools.bst
- oci/init-scripts.bst
- filename: oci/filesystem.bst
  config:
    location: /layer

variables:
  variant-id: base
  variant-name: development
  console-kargs: '"console=%{serial-console},115200n8", "console=tty0"'
