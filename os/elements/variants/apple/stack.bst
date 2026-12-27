# Everything the Apple Silicon hardware variant adds to the image besides its
# kernel (which rouge/system.bst takes).
kind: stack

depends:
- variants/apple/config.bst
- variants/apple/machine-secret.bst
- variants/apple/fwextract.bst
- variants/apple/biometrics.bst
- variants/apple/avd-fw.bst
- variants/apple/esp-bundle.bst
