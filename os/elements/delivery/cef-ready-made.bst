# The web engine's files, ready-made: the Chromium Embedded Framework's
# minimal distribution that kit's crates/web-cef/fetch.sh pins, unpacked into
# one folder and without debug symbols (T1662, os/docs/web-engine-delivery.md).
#
# A PRODUCT MAY NOT TAKE IT. It is not our build of Chromium: it is for the
# TEST and development images only (D570), the app repository never holds it,
# and the program built over it runs with Chromium's own sandbox off.
# os/files/product-absent names it, its mark
# `ready-made` goes into the extension's metadata, and os/tools/app-publish
# refuses what carries the mark.
#
# THE ONE PLACE that says where the engine's files come from: our own build of
# Chromium takes this element's place, without the mark.
#
#   %{libdir}/rouge-cef/   what the `cef` crate expects of CEF_PATH (include,
#                          libcef_dll, cmake, CMakeLists.txt, archive.json,
#                          the files of Release/ and Resources/ side by side),
#                          with `version`, `sha1` and `ready-made`
#
# web-engine.bst compares the version and the SHA-1 with fetch.sh's.
kind: manual

(?):
- arch == 'x86_64':
    variables:
      cef-platform: linux64
      cef-sha1: 8254a68ce46a6eff19c76ad964dcab5f5d50b02d
    sources:
    - kind: remote
      url: cef:cef_binary_158.0.7%2Bg8900448%2Bchromium-158.0.8127.108_linux64_minimal.tar.bz2
      ref: c3000d1c405d083ecc8607908a1c211a1ea069c208a129de32d1fdf462381085
      filename: cef.tar.bz2
- arch == 'aarch64':
    variables:
      cef-platform: linuxarm64
      cef-sha1: 3631929f252895b585ed044fa4c3ee26d1d6727d
    sources:
    - kind: remote
      url: cef:cef_binary_158.0.7%2Bg8900448%2Bchromium-158.0.8127.108_linuxarm64_minimal.tar.bz2
      ref: db98ffce22dc76d5cadc4a5ca3df0b861a17515d597d05112c7966511352e405
      filename: cef.tar.bz2

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/binutils.bst
- freedesktop-sdk.bst:components/bzip2.bst
- freedesktop-sdk.bst:components/tar.bst

variables:
  cef-version: '158.0.7+g8900448+chromium-158.0.8127.108'
  # Stripped below, without the copy of the debug symbols that would be kept.
  strip-binaries: ''
  out: '%{install-root}%{libdir}/rouge-cef'

config:
  install-commands:
  - |
    set -eu
    sha1=$(sha1sum < cef.tar.bz2); sha1=${sha1%% *}
    [ "$sha1" = %{cef-sha1} ] || { echo "the archive's SHA-1 is $sha1"; exit 1; }
    mkdir x
    tar --no-same-owner -xjf cef.tar.bz2 -C x --strip-components=1
    rm cef.tar.bz2
    install -d "%{out}"
    cp -R x/include x/libcef_dll x/cmake x/CMakeLists.txt "%{out}/"
    cp -R x/Release/. x/Resources/. "%{out}/"
    install -m644 x/LICENSE.txt x/CREDITS.html "%{out}/"
    install -Dm644 x/LICENSE.txt "%{install-root}%{datadir}/licenses/rouge-cef/LICENSE.txt"
    install -Dm644 x/CREDITS.html "%{install-root}%{datadir}/licenses/rouge-cef/CREDITS.html"
    rm -rf x
    # setuid, which nothing in a Flatpak can use; the engine asks for no
    # sandbox of Chromium's.
    rm "%{out}/chrome-sandbox"
    strip --strip-unneeded "%{out}/libcef.so" "%{out}/libvk_swiftshader.so" "%{out}/libvulkan.so.1"
    name=cef_binary_%{cef-version}_%{cef-platform}_minimal.tar.bz2
    printf '{"type": "minimal", "name": "%s", "sha1": "%s"}\n' "$name" "$sha1" > "%{out}/archive.json"
    echo "%{cef-version}" > "%{out}/version"
    echo "$sha1" > "%{out}/sha1"
    echo "not our build of Chromium: for tests only" > "%{out}/ready-made"
    du -sb "%{out}"
