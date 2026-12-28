# TEST IMAGE ONLY (task T069): Smithay's example compositor, anvil, with its
# udev backend only: DRM/KMS, GBM, libinput and libseat, drawing with
# OpenGL ES through EGL. No XWayland, winit or X11 backend. From the
# Smithay commit pinned in include/graphics-test-sources.yml, through our
# small wrapper (graphics-test/anvil), with three patches of ours
# (graphics-test/patches). Two are inert unless their variable is set: the
# output's scale from ANVIL_SCALE, so that a test can start it at a
# fractional scale with nobody at the keyboard; and ANVIL_ALLOW_SOFTWARE,
# which lets it render with a software EGL device (llvmpipe), for the VM
# test, where stock anvil refuses to start. The third builds it without
# libdisplay-info: the Rust bindings Smithay uses accept only versions
# below 0.4, and freedesktop-sdk has 0.4.0; anvil only read the screen's
# make, model and serial number with it, and logs "Unknown" instead.
# Started by rouge-test-graphics (test/graphics-helper.bst) in a logind
# session of its own, through libseat's logind backend. libseat also brings
# seatd's program and unit, which nothing enables (T140). Never in the
# product image.
# License texts for: test/gfx-client.bst
kind: manual

(@):
- include/graphics-test-sources.yml

# The texts for crates that bring none (T1730), beside the shared sources.
sources:
  (>):
  - kind: local
    path: files/license-texts/collect
    directory: license-texts
  - kind: local
    path: files/license-texts/texts
    directory: license-texts/texts
  - kind: local
    path: files/license-texts/index.d/anvil
    directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# libgbm to link against; at run time Mesa's own libgbm is found first
# (freedesktop-sdk's vm/mesa-default.bst) and loads the card's GBM backend.
- freedesktop-sdk.bst:components/dummy-gbm.bst

# What anvil links against. EGL (libEGL.so.1, glvnd) and the Vulkan loader
# are loaded at run time; they come with the image's Mesa
# (rouge/system.bst).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/libdrm.bst
- freedesktop-sdk.bst:components/libinput.bst
- freedesktop-sdk.bst:components/libseat.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/pixman.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/wayland.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst

variables:
  testdir: '%{libexecdir}/rouge-test/graphics'

config:
  build-commands:
  - |
    for p in patches/*.patch; do
      patch -d smithay -p1 --no-backup-if-mismatch -i "$(pwd)/${p}"
    done
  - cargo build --release --frozen -p rouge-test-anvil --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/anvil "%{install-root}%{testdir}/anvil"
  - install -Dm644 smithay/LICENSE.txt "%{install-root}%{datadir}/licenses/rouge-test-anvil/LICENSE.txt"
  # The crates of graphics-test/Cargo.lock, which are also the ones of
  # test/gfx-client.bst, in the same image (T1730).
  - |
    set -eu
    v=.vendored-crates
    out="%{install-root}%{datadir}/licenses/rouge-test-anvil/crates"
    want=0; name=""; ver=""
    while IFS= read -r line; do
      case "$line" in
        '[[package]]') name=""; ver="" ;;
        'name = "'*) name=${line#name = \"}; name=${name%\"} ;;
        'version = "'*) ver=${line#version = \"}; ver=${ver%\"} ;;
        'source = '*)
          want=$((want + 1))
          [ -d "$v/$name-$ver" ] || { echo "licences: $name $ver is in the lock file but not vendored"; exit 1; } ;;
      esac
    done < Cargo.lock
    have=$(( $(ls "$v" | wc -l) ))
    [ "$have" -eq "$want" ] || { echo "licences: $have vendored folders, $want packages in the lock file"; exit 1; }
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0
    for d in "$v"/*/; do
      d=${d%/}; c=${d##*/}
      lic=""; lf=""; files=""
      while IFS= read -r l; do
        case "$l" in
          'license = "'*) [ -n "$lic" ] || { lic=${l#license = \"}; lic=${lic%\"}; } ;;
          'license-file = "'*) [ -n "$lf" ] || { lf=${l#license-file = \"}; lf=${lf%\"}; } ;;
        esac
      done < "$d/Cargo.toml"
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      case " $files " in *" ${lf##*/} "*) ;; *) [ -z "$lf" ] || [ ! -e "$d/$lf" ] || files="$files $lf" ;; esac
      [ -n "$lic$files" ] || { echo "licences: $c has neither a licence file nor a licence field"; exit 1; }
      mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done
    # The build sandbox has coreutils but no sed or grep: plain shell above.
    echo "licences: $have vendored crates, $want packages of the lock file besides ours, $n folders"
  # A crate that is built and brings no license text is given one by its line
  # in files/license-texts/index.d/anvil, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline -p rouge-test-anvil -p rouge-gfx-client -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw Cargo.lock .vendored-crates "%{install-root}%{datadir}/licenses/rouge-test-anvil"
