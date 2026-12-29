# TEST IMAGE ONLY (task T069): rouge-test-graphics, which starts anvil on
# its own virtual terminal and runs the test clients and kmscube, for the
# VM test and the lab; and rouge-test-gpu-driver, the lab's switch between
# Nvidia's driver and nouveau at the next boot.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-graphics

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# chvt (kbd), systemd-run, timeout, pkill.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/kbd.bst
- freedesktop-sdk.bst:components/procps.bst
- freedesktop-sdk.bst:components/systemd.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'
  testdir: '%{libexecdir}/rouge-test/graphics'

config:
  install-commands:
  - install -Dm755 rouge-test-graphics "%{install-root}%{bindir}/rouge-test-graphics"
  - install -Dm755 rouge-test-gpu-driver "%{install-root}%{testdir}/gpu-driver"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-test-gpu-driver.service
  - install -d "%{install-root}%{unitdir}/sysinit.target.wants"
  - ln -s ../rouge-test-gpu-driver.service "%{install-root}%{unitdir}/sysinit.target.wants/rouge-test-gpu-driver.service"
