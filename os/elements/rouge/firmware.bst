# Device firmware: freedesktop-sdk's linux-firmware, unchanged and from its
# public cache, less the files that no driver of the kernel in the image can
# ask for (T095). Stands in the image for linux-firmware itself.
#
# What is kept is derived from the kernel as built, on each architecture,
# by os/files/oci/firmware.py: the names the modules and the built-in
# drivers declare, the firmware paths their code names (vmlinux included
# when the kernel ships it, as ours does in its relink kit), whole directory
# groups rather than single files, and whatever a kept link points to. The
# script's header has the rules. Nothing of the kernel or of linux-firmware
# is changed, so both keep their cache keys.
#
# Beside the tree, outside the image (split domain devel, which every image
# compose excludes): the report of what was kept and why, and the list of
# every file of the unfiltered tree, which the image elements' firmware
# check reads (include/oci-image.yml).
kind: script

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst
- rouge/oci-tools.bst
- filename: freedesktop-sdk.bst:components/linux-firmware.bst
  config:
    location: /firmware-full

# The kernel in the image: the same choice as in rouge/system.bst
# (and rouge/seal-tools.bst; a variant's initramfs config is in rouge/initramfs.bst).
(?):
- kernel == "fdsdk" and variant not in ["pages16k", "apple"]:
    build-depends:
      (>):
      - filename: freedesktop-sdk.bst:components/linux.bst
        config:
          location: /kernel
- kernel == "rouge" and variant not in ["pages16k", "apple"]:
    build-depends:
      (>):
      - filename: kernel/linux.bst
        config:
          location: /kernel
- variant == "pages16k":
    build-depends:
      (>):
      - filename: variants/pages16k/kernel.bst
        config:
          location: /kernel
- variant == "apple":
    build-depends:
      (>):
      - filename: variants/apple/kernel.bst
        config:
          location: /kernel
    # A Mac's radios take the files read from its own macOS partition
    # (rouge-apple-fwextract), and the Mac's image, which is published, holds
    # none of their maker's (D186, task T1877; os/tools/mac-firmware-check).
    config:
      commands:
        (>):
        - rm -rf "%{install-root}%{indep-libdir}/firmware/brcm" "%{install-root}%{indep-libdir}/firmware/cypress"

variables:
  firmware-notes: '%{datadir}/rouge/firmware'

config:
  commands:
  - |
    set -e
    install -d "%{install-root}%{firmware-notes}"
    python3 %{libexecdir}/rouge/firmware keep --firmware /firmware-full --kernel /kernel \
      --out "%{install-root}" --report "%{install-root}%{firmware-notes}/report.txt" \
      --list "%{install-root}%{firmware-notes}/unfiltered.list"
    # linux-firmware's licences (WHENCE and the rest), as it installs them.
    install -d "%{install-root}%{datadir}/licenses/freedesktop-sdk"
    cp -a /firmware-full%{datadir}/licenses/freedesktop-sdk/linux-firmware "%{install-root}%{datadir}/licenses/freedesktop-sdk/"
    # The report in the build log: totals, then every group removed.
    python3 -c 'import sys; l = open(sys.argv[1]).read().splitlines(); print("\n".join(l[:3] + [x for x in l if x.startswith("remove")]))' \
      "%{install-root}%{firmware-notes}/report.txt"

public:
  bst:
    split-rules:
      devel:
        (>):
        - '%{firmware-notes}'
        - '%{firmware-notes}/**'
      # nouveau's firmware, a split of its own so that rouge-nvidia, which
      # blacklists nouveau, leaves it out (oci/nvidia/filesystem.bst, T1508).
      # It is a layer of its own (the firmware is cut by directory,
      # layerkeep), so the two images still share every other layer. The
      # driver's own firmware comes from nvidia/userspace.bst, not from here.
      nouveau-firmware:
      - '%{indep-libdir}/firmware/nvidia'
      - '%{indep-libdir}/firmware/nvidia/**'
      # As linux-firmware's own rule.
      doc:
        (>):
        - '%{indep-libdir}/firmware/**/README*'
