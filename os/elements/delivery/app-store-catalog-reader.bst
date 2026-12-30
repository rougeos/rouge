# Software's catalog reader (apps/app-store/catalog-reader; tasks T2068 and
# T2070, D552): the one compiled program the app's package carries, its
# helper (kit T2067). Built from source without network, natively on each
# architecture, for the stock Freedesktop Platform. In an image only inside
# Software's package: the app's element (delivery/app-store.bst) hands the two
# parts to `kit-react package`.
#
#   /catalog-reader   the program, for --helper
#   /licenses/        our LICENSE, and each compiled crate's license files
#                     with an index, for --helper-licenses
#
# It is no service: it holds no privilege, opens no socket and takes no bus
# name. The app starts it as its child, with the open file as descriptor 3.
#
# The build refuses a program that the Platform could not start: one that
# links a library outside files/delivery/platform-libraries, or needs a
# newer glibc than the Platform's (files/delivery/check-helper).
#
# Another commit of ours: the reader's crates were brought up to date alone (T2707); moving the others with it would bring the desktop's changes.
# The crates are those of its own Cargo.lock, vendored at fetch time and
# pinned by a digest; its release profile is the one of its Cargo.toml.
# Moving the commit: with the others built from our repository
# (os/docs/apps.md, "Moving the pin"), at the next such move.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: f986f33465c769a9738821063eb523e013796886
- kind: cargo-vendor
  manifest: apps/app-store/catalog-reader/Cargo.toml
  ref: 902df4514eb941f399b78a20a4ae1398b4a1f6567e203c66a9c46fe55643b2aa
- kind: local
  path: files/delivery
  directory: os-delivery
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/app-store-catalog-reader
  directory: license-texts

build-depends:
# binutils' readelf, for the check, comes with it.
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

(@):
- include/delivery.yml

variables:
  # Cargo's release profile strips (Cargo.toml).
  strip-binaries: ''
  licensedir: /licenses

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  # rust-toolchain.toml, if the folder gets one, names a toolchain rustup
  # would fetch; the element builds with freedesktop-sdk's Rust.
  - |
    set -eu
    cd apps/app-store/catalog-reader
    rm -f rust-toolchain.toml
    echo "$(rustc --version); $(cargo --version)"
    cargo build --release --frozen --offline --jobs "${MAXJOBS}"
  - bash os-delivery/check-helper apps/app-store/catalog-reader/target/release/catalog-reader os-delivery/platform-libraries '%{platform-glibc}'

  install-commands:
  - install -Dm755 apps/app-store/catalog-reader/target/release/catalog-reader "%{install-root}/catalog-reader"
  - 'echo "the catalog reader: $(du -b "%{install-root}/catalog-reader" | cut -f1) bytes"'
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  # The license files each compiled crate brings, with an index. A crate
  # that is built and brings none is given one by its line in
  # files/license-texts/index.d/app-store-catalog-reader, or stops the build.
  - |
    set -eu
    reader=apps/app-store/catalog-reader
    v=.cargo-home/vendor
    out="%{install-root}%{licensedir}/crates"
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path $reader/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    sort -u compiled.raw > compiled.txt
    mkdir -p "$out"
    printf 'crate\tlicense field\tfiles\n' > "$out/INDEX"
    n=0
    while IFS='|' read -r p lic; do
      lic=${lic% (\*)}
      # Ours, a path package.
      case "$p" in ''|*"(/"*) continue ;; esac
      set -- $p
      c="$1-${2#v}"
      [ ! -e "$out/$c" ] || continue
      d="$v/$c"
      [ -d "$d" ] || { echo "licenses: $c is compiled but not vendored"; exit 1; }
      files=""
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done < compiled.txt
    [ "$n" -gt 0 ] || { echo "licenses: no compiled crate was listed"; exit 1; }
    echo "licenses: $n compiled crates"
    bash license-texts/collect - compiled.raw $reader/Cargo.lock $v "%{install-root}%{licensedir}"
