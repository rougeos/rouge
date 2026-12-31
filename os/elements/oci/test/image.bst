# The TEST image, which is also the development image (task T216,
# os/docs/dev-image.md): the product image plus a root shell on the serial
# console and on the screen, so that CI (and the hardware lab) can run
# checks inside the booted system, and an SSH server that takes the keys
# given to the machine when its disk or VM is made, with the test account
# dev signed in. It must never be published or installed on a real machine,
# except the lab's machines and developers' VMs (lab/README.md).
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
- filename: oci/test/owners.bst
  config:
    location: /owners
- oci/test/init-scripts.bst
- filename: oci/test/filesystem.bst
  config:
    location: /layer

variables:
  variant-id: test
  variant-name: TEST and development, root on the consoles, SSH by key
  # Serial last: systemd's status output and emergency messages go there,
  # where the test harness reads them.
  console-kargs: '"console=tty0", "console=%{serial-console},115200n8"'
  # A hardware variant names itself (os/docs/hardware-variant.md). Last in
  # this block: BuildStream 2.8 refuses a conditional between its keys.
  (?):
  - variant == "pages16k":
      variant-id: test-pages16k
      variant-name: TEST and development, 16 KiB pages, root on the consoles, SSH by key
  - variant == "apple":
      variant-id: test-apple
      variant-name: TEST and development, Apple Silicon, root on the consoles, SSH by key
      # linux-firmware's brcm/ and cypress/ are left out (rouge/firmware.bst).
      firmware-check-options: --absent brcm/ --absent cypress/
