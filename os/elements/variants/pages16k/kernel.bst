# The kernel of the hardware variant pages16k: our kernel's recipe
# (kernel/linux.bst, included whole, so that the two cannot drift apart)
# with 16 KiB pages in place of 4 KiB, and its release named
# <version>-pages16k. aarch64 only. Built our way, like ours: modules
# unsigned, an empty certificate slot, MODULE_SIG_FORCE, the relink kit
# recorded and checked (os/tools/seal-image signs it at sealing).
#
# The worked example of os/docs/hardware-variant.md. It stands in for the
# kernel of a machine family that needs 16 KiB pages (Apple Silicon;
# spec 36, D176) and needs nobody's sources but ours.
#
# Including the element file leaves kernel/linux.bst and its cache key
# untouched. The page size is set in the kernel's arm64 defconfig before
# `make defconfig` runs, by one command put first in the list; the
# recipe's own commands then configure as for our kernel. freedesktop-sdk's
# configuration scripts set no page size, and the recipe's check of every
# option they ask for still runs. One command put last checks the page
# size and the release as built. The check against what our user space
# needs (os/tools/kernel-check) runs on the image, in the variant's job of
# .github/workflows/base.yml.

kind: manual

(@):
- elements/kernel/linux.bst

config:
  install-commands:
    (<):
    - |
      set -e
      [ "%{arch}" = aarch64 ] || { echo "variant pages16k: aarch64 only" >&2; exit 1; }
      scripts/config --file arch/arm64/configs/defconfig \
        -d ARM64_4K_PAGES -d ARM64_64K_PAGES -e ARM64_16K_PAGES \
        --set-str LOCALVERSION "-pages16k"
      grep -E '^CONFIG_(ARM64_[0-9]+K_PAGES|LOCALVERSION)=' arch/arm64/configs/defconfig
    (>):
    - |
      set -e
      # The page size, as built.
      rel=$(ls %{install-root}%{indep-libdir}/modules)
      grep -qx 'CONFIG_ARM64_16K_PAGES=y' "%{install-root}%{indep-libdir}/modules/${rel}/config"
      if grep -q '^CONFIG_ARM64_4K_PAGES=y' "%{install-root}%{indep-libdir}/modules/${rel}/config"; then exit 1; fi
      case "${rel}" in *-pages16k) ;; *) echo "release ${rel} lacks -pages16k" >&2; exit 1;; esac
      echo "kernel ${rel}: 16 KiB pages"
