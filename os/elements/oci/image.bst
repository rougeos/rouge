# The product image: a bootc OCI layout, cut into layers by file owner
# (spec 29). No login of any kind.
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
- filename: oci/owners.bst
  config:
    location: /owners
- oci/init-scripts.bst
- filename: oci/filesystem.bst
  config:
    location: /layer

variables:
  variant-id: base
  variant-name: development
  # quiet, loglevel=3 and the hidden cursor: nothing ordinary is written to
  # the screen, so the picture of start-up stays on it (T217, D424). A failure
  # still writes: the kernel's lines at level 2 and below, and systemd's status
  # lines when a unit fails or is slow. The TEST image keeps its text.
  console-kargs: '"console=%{serial-console},115200n8", "console=tty0", "quiet", "loglevel=3", "vt.global_cursor_default=0"'
  # A hardware variant names itself (os/docs/hardware-variant.md). Last in
  # this block: BuildStream 2.8 refuses a conditional between its keys.
  (?):
  - variant == "pages16k":
      variant-id: pages16k
      variant-name: development, 16 KiB pages
  - variant == "apple":
      variant-id: apple
      variant-name: development, Apple Silicon
      # linux-firmware's brcm/ and cypress/ are left out (rouge/firmware.bst).
      firmware-check-options: --absent brcm/ --absent cypress/
