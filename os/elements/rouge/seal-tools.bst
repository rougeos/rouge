# Build-time tools for sealing an image (os/tools/seal-image): bootc's
# `container ukify` and digest commands, systemd's ukify, stub and
# systemd-sbsign, openssl and sign-file; with our kernel, also the kernel's
# relink kit (kernel/relink-kit.bst) and the toolchain its recorded commands
# use (the same elements the kernel was built with); layerkeep, which
# writes the sealed image back layer by layer. Checked out as a
# directory and run with podman --rootfs; never part of the image.
kind: stack

depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/findutils.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/sed.bst
- freedesktop-sdk.bst:components/systemd.bst
- freedesktop-sdk.bst:components/systemd-ukify.bst
- freedesktop-sdk.bst:components/openssl.bst
- freedesktop-sdk.bst:components/binutils.bst
- freedesktop-sdk.bst:components/composefs.bst
- freedesktop-sdk.bst:components/sign-file.bst
- freedesktop-sdk.bst:components/zstd.bst
- rouge/bootc.bst
- rouge/layerkeep.bst

# The relink kit of the kernel in the image: ours, or the hardware variant's
# (the same list as in rouge/system.bst and rouge/firmware.bst; a variant's
# initramfs config is in rouge/initramfs.bst), with the tools its commands use.
(?):
- kernel == "rouge" or variant in ["pages16k", "apple"]:
    depends:
      (>):
      - freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
      - freedesktop-sdk.bst:components/gzip.bst
      - freedesktop-sdk.bst:components/xz.bst
      - freedesktop-sdk.bst:components/python3.bst
- kernel == "rouge" and variant not in ["pages16k", "apple"]:
    depends:
      (>):
      - kernel/relink-kit.bst
- variant == "pages16k":
    depends:
      (>):
      - variants/pages16k/relink-kit.bst
- variant == "apple":
    depends:
      (>):
      - variants/apple/relink-kit.bst
