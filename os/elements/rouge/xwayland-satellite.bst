# xwayland-satellite (MPL-2.0; D118, D196; task T919): the window manager that
# turns an X11 app's windows into Wayland windows, beside an Xwayland that it
# starts. One runs for each app (os/docs/x11-apps.md); this element only puts
# the program in the image, beside freedesktop-sdk's Xwayland.
#
# Built as released (v0.8.3) from its pinned commit, with its default
# features, with freedesktop-sdk's Rust; its crates vendored by our own
# cargo-vendor source (docs/cargo-source.md). Moving the pin:
# `os/tools/bst source track rouge/xwayland-satellite.bst`.
#
# Patches (os/patches/xwayland-satellite/, with its NOTICE, D423; the rows in
# os/docs/upstream.md): the project's proposed change 534, drops from a Wayland
# client into an X11 window; a later commit of its tests' harness, which the
# test of that change needs; one of ours, so that no X event is left
# waiting in the library's queue; and one of ours on the drops, so that nothing
# is read before the drop. At each move of the pin, see whether all but the
# second are still needed.
#
# No test is run here: the project's own wait by the clock, and would stop an
# image by chance on a busy machine. At each move of the pin or of a patch they are run by
# os/tests/satellite-upstream.sh, which its head says how.
#
# Licences: its own; every vendored crate's licence files with an index, as in
# rouge/compositor.bst (a superset of what is linked: cargo vendor takes every
# platform's crates and the dev-dependencies too); and Open Sans (OFL-1.1),
# which the program carries in itself.
kind: manual

sources:
- kind: git_repo
  url: github:Supreeeme/xwayland-satellite.git
  track: v0.8.3
  ref: v0.8.3-0-gb83eab900644e4c7c77982ce3d44cb490f0c5e1d
- kind: cargo-vendor
  ref: d03a4b58b044feeb4bf127fc3b27331b11591f556ac99ef3e459ac253b913d78
- kind: local
  path: files/xwayland-satellite
  directory: os-files
- kind: local
  path: patches/xwayland-satellite
  directory: .rouge-patches
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/xwayland-satellite
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/pkg-config.bst
- freedesktop-sdk.bst:components/patch.bst
# libclang, for the bindings of xcb-util-cursor.
- freedesktop-sdk.bst:components/llvm.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/xorg-lib-xcb.bst
- freedesktop-sdk.bst:components/xcb-util-cursor.bst
- freedesktop-sdk.bst:components/xwayland.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/xwayland-satellite'

config:
  build-commands:
  - |
    set -eu
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
  - cargo build --release --frozen --offline --bin xwayland-satellite --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{bindir}" target/release/xwayland-satellite
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - install -Dm644 os-files/OpenSans-LICENSE.txt "%{install-root}%{licensedir}/OpenSans-LICENSE.txt"
  - |
    set -eu
    v=.cargo-home/vendor
    out="%{install-root}%{licensedir}/crates"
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
    echo "licences: $have vendored crates, $want packages of the lock file besides ours, $n folders"
  # A crate that is built and brings no license text is given one by its line
  # in files/license-texts/index.d/xwayland-satellite, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
