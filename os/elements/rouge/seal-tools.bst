# Build-time tools for sealing an image (os/tools/seal-image): bootc's
# `container ukify` and digest commands, systemd's ukify, stub and
# systemd-sbsign, and openssl. Checked out as a directory and run with
# podman --rootfs; never part of the image.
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
