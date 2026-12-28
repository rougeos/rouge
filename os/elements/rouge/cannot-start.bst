# The screen of a computer that cannot start (os/docs/cannot-start.md; task
# T1540, D425): a UEFI application of ours, one C file built with clang and
# lld-link, no EFI library and no font engine. Its letters are those of the
# desktop's font, Inter (SIL Open Font License 1.1, installed beside it),
# rasterised at build time with FreeType by glyphs.c. os/tools/seal-image
# signs it. keep-screen puts the signed copy on the EFI partition, where
# systemd-boot lists it by itself (EFI/Linux).
kind: manual

sources:
- kind: local
  path: files/stop

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/llvm.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/freetype.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# Inter's variable font and its licence.
- rouge/desktop-fonts.bst

variables:
  # A PE file: nothing to strip.
  strip-binaries: ''

config:
  build-commands:
  - ./build.sh out %{arch} %{datadir}/fonts/rouge/InterVariable.ttf
  install-commands:
  - install -Dm644 out/cannot-start.efi "%{install-root}%{indep-libdir}/rouge/stop/cannot-start.efi"
  - install -Dm755 keep-screen "%{install-root}%{libexecdir}/rouge/keep-screen"
  - install -Dm755 shared-efi "%{install-root}%{libexecdir}/rouge/shared-efi"
  - install -Dm755 into-boot-bootctl "%{install-root}%{libexecdir}/rouge/into-boot/bootctl"
  - install -Dm644 50-rouge-keep-screen.conf "%{install-root}%{indep-libdir}/systemd/system/systemd-boot-update.service.d/50-rouge-keep-screen.conf"
  - install -Dm644 -t "%{install-root}%{datadir}/licenses/rouge-cannot-start" %{datadir}/licenses/rouge-desktop-fonts/Inter-LICENSE.txt
