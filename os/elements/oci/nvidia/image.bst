# rouge-nvidia: the product image plus Nvidia's driver (D142, spec 28
# section 8), a bootc OCI layout cut into layers by file owner (spec 29).
# No login of any kind, like the product image. x86_64 with our kernel
# only. Sealed and signed on its own (os/tools/seal-image), released only
# together with the product image of the same run.
# License texts: none. It packs what the other elements installed, with their texts.
kind: script

(@):
- include/oci-image.yml

build-depends:
- freedesktop-sdk.bst:components/fakecap.bst
- freedesktop-sdk.bst:components/oci-builder.bst
- freedesktop-sdk.bst:vm/prepare-image.bst
- rouge/oci-tools.bst
- rouge/layerkeep.bst
# The list of every file of linux-firmware, for the firmware check
# (include/oci-image.yml; rouge/firmware.bst).
- filename: rouge/firmware.bst
  config:
    location: /firmware-notes
- filename: oci/nvidia/owners.bst
  config:
    location: /owners
- oci/nvidia/init-scripts.bst
- filename: oci/nvidia/filesystem.bst
  config:
    location: /layer

variables:
  variant-id: nvidia
  variant-name: development, Nvidia
  # linux-firmware's nvidia/ is nouveau's, which this image never loads
  # (oci/nvidia/filesystem.bst leaves it out, T1508).
  firmware-check-options: --absent nvidia/
  # quiet and the rest: as in oci/image.bst (T217, D424).
  console-kargs: '"console=%{serial-console},115200n8", "console=tty0", "quiet", "loglevel=3", "vt.global_cursor_default=0"'
