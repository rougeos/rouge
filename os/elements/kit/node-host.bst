# The framework's native module, kit_node_host.node (kit/crates/node-host),
# with the renderer built in, and the design language's fonts (tasks T074,
# T257; kit/docs/proposals/framework-on-the-image.md, stage 1). TEST and dev
# images only (oci/test/stack.bst); the lint checks that no product image
# carries it.
#
# Built WITH the renderer's spell checking (kit's `hunspell` feature, named
# here rather than left to kit's defaults): it links `spellbook`, which is
# MPL-2.0. The owner chose on 2026-12-21 that it ships unchanged for now and
# is replaced by our own later (D211). MPL-2.0 is copyleft per file: unchanged,
# it asks that its licence text ship with the module and that whoever gets
# the module be told where its source is; the licence step below does both
# (crates/spellbook-*/LICENSE and SOURCE under the licence folder) and fails
# the build on any other MPL-2.0 crate, and on any GPL-family one. Cargo
# checks every vendored file against the crate's published checksums, so a
# changed copy would not build.
#
# The dictionaries are not this element's: the checker reads the ones the
# image already carries from freedesktop-sdk (components/dictionaries.bst),
# with their own licences. What the renderer at the pinned commit does
# (rune-spell, linux.rs and lib.rs):
# - It looks for <name>.aff and <name>.dic pairs, in this order: $DICPATH,
#   $XDG_DATA_HOME/hunspell (or ~/.local/share/hunspell),
#   each $XDG_DATA_DIRS/hunspell, /usr/local/share/hunspell,
#   /usr/share/hunspell, /usr/share/myspell/dicts and /usr/share/myspell. On
#   our image only /usr/share/hunspell holds any: 160 pairs (seen in the
#   TEST image, 2026-12-21), under its cap of 256, mostly links into
#   /usr/share/locale/<language>/hunspell/ (en_US's are files there).
#   /usr/share/myspell is a link to it. The image's locale is en_US.UTF-8.
# - It opens one dictionary per language named by LANGUAGE (a list), then
#   LC_ALL, LC_MESSAGES and LANG; C and POSIX are skipped. It takes the exact
#   match, else the bare language, else any regional one of that language.
# - It adds en_US when none of those is English. So in a C or unset locale
#   it checks with en_US only. An app may choose others; at most 8
#   dictionaries and 64 MB are loaded at once.
# Removing /usr/share/hunspell, its links, or the locale folders they point
# into, or en_US, takes spell checking away.
#
# Sources: our repository at a pinned commit (kit/ lives outside os/, which
# is all that os/tools/bst sees), then the cargo-vendor source
# (docs/cargo-source.md), which vendors every crate of kit/Cargo.lock, the
# renderer's fork included, at fetch time and pins the tree by a digest.
# Moving the commit: `os/tools/bst source track kit/node-host.bst`.
#
# The module links only libc, libm and libgcc_s; Wayland, xkbcommon, EGL,
# Vulkan and fontconfig are loaded at run time (dlopen), so they are
# run-time dependencies. Node is not needed to build it: Node-API's symbols
# are resolved when Node loads it.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 3242d26a6fae4268d11709474eadf1881ee7c271
- kind: cargo-vendor
  manifest: kit/Cargo.toml
  ref: d73d42cc90dd7338b05d35efa93c03f6c4db77095acf6f4d2c92dd87602c4754
- kind: local
  path: files/kit
  directory: os-files

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# Headers and .pc files that some -sys crates look for at build time even
# though the libraries are loaded at run time.
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/wayland.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# Loaded at run time by the renderer (dlopen).
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/libglvnd.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/vulkan-icd-loader.bst
- freedesktop-sdk.bst:components/wayland.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  licensedir: '%{datadir}/licenses/rouge-kit'
  # Compile jobs; the measurement may set it lower (proposal section 1,
  # the first lever).
  kit-jobs: '${MAXJOBS}'

environment:
  MAXJOBS: '%{max-jobs}'
  CARGO_HOME: '%{build-root}/.cargo-home'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  - |
    cd kit
    # rust-toolchain.toml names the version rustup would fetch; the element
    # builds with freedesktop-sdk's Rust.
    rm -f rust-toolchain.toml
    {
      echo "rustc=$(rustc --version)"; echo "cargo=$(cargo --version)"
      echo "processors=$(nproc)"; echo "jobs=%{kit-jobs}"
      echo "features=--no-default-features --features hunspell (D211)"
      echo "kit's release profile:"; while IFS= read -r l; do case "$l" in '[profile.release'*) p=1 ;; '') p= ;; esac; [ -n "${p:-}" ] && echo "$l"; done < Cargo.toml
    } | tee ../kit-build-settings.txt
    bash ../os-files/build-measured ../kit-build-memory.txt \
      cargo build --release --frozen --offline -p kit-node-host --no-default-features --features hunspell --jobs "%{kit-jobs}"

  install-commands:
  - install -Dm755 kit/target/release/libkit_node_host.so "%{install-root}%{kitdir}/kit_node_host.node"
  # The commit of our repository this module was built from (the git_repo
  # source stages it as .git), so that kit/launcher.bst, whose bundles talk
  # to this module, can refuse to build from another one (task T257).
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    [ ${#h} -eq 40 ] || { echo "source-commit: cannot read the commit ($h)"; exit 1; }
    printf '%s\n' "$h" > source-commit
    install -Dm644 source-commit "%{install-root}%{kitdir}/source-commit"
  - install -Dm644 kit/fonts/files/InterVariable.ttf "%{install-root}%{kitdir}/fonts/InterVariable.ttf"
  - install -Dm644 kit/fonts/files/InterVariable-Italic.ttf "%{install-root}%{kitdir}/fonts/InterVariable-Italic.ttf"
  - install -Dm644 kit/fonts/files/FiraCode-VF.ttf "%{install-root}%{kitdir}/fonts/FiraCode-VF.ttf"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - install -Dm644 kit/fonts/files/Inter-LICENSE.txt "%{install-root}%{licensedir}/fonts/Inter-LICENSE.txt"
  - install -Dm644 kit/fonts/files/FiraCode-LICENSE.txt "%{install-root}%{licensedir}/fonts/FiraCode-LICENSE.txt"
  # How it was built and what it took (the measurement, T257).
  - install -Dm644 kit-build-settings.txt "%{install-root}%{datadir}/rouge-kit/build/settings.txt"
  - install -Dm644 kit-build-memory.txt "%{install-root}%{datadir}/rouge-kit/build/memory.txt"
  # Licences. Vendoring follows the lock file, which also holds crates this
  # build does not compile, so the check is on the crates COMPILED: cargo
  # tree for this build's package, features and platform. Each one's licence
  # files are installed with an index; the build fails on a vendored folder
  # count that differs from the lock file, on a compiled crate with neither a
  # licence file nor a licence field, and on a compiled crate whose licence
  # is MPL or GPL-family with no permissive alternative, but for the one
  # MPL-2.0 crate the owner accepted unchanged (D211: spellbook), which gets
  # a SOURCE file beside its licence: where its unchanged source is, by the
  # checksum the lock file pins. The build sandbox has no sed or grep: plain
  # shell.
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
    done < kit/Cargo.lock
    have=$(( $(ls "$v" | wc -l) ))
    [ "$have" -eq "$want" ] || { echo "licences: $have vendored folders, $want packages in the lock file"; exit 1; }
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    (cd kit && cargo tree --frozen --offline -p kit-node-host --no-default-features --features hunspell -e normal,build \
       --prefix none --format '{p}|{l}') > compiled.raw
    sort -u compiled.raw > compiled.txt
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0; ours=0; mpl=""
    while IFS='|' read -r p lic; do
      lic=${lic% (\*)}
      set -- $p
      c="$1-${2#v}"
      [ ! -e "$out/$c" ] || continue
      case "$lic" in
        *MPL*|*GPL*|*EUPL*|*EPL-*|*CDDL*|*OSL-*)
          case "$lic" in
            *MIT*|*Apache-2.0*) ;;
            *)
              # D211: the spell checker, MPL-2.0, unchanged; no other.
              if [ "$1" = spellbook ] && [ "$lic" = MPL-2.0 ]; then
                mpl="$mpl $c"
              else
                echo "licences: $c is compiled in and its licence is $lic, with no permissive alternative"; exit 1
              fi ;;
          esac ;;
      esac
      d="$v/$c"
      if [ ! -d "$d" ]; then
        # Our own workspace crates (path packages): the repository's LICENSE.
        case "$p" in *"(/"*) ours=$((ours + 1)); mkdir -p "$out/$c"; continue ;; esac
        echo "licences: $c is compiled but not vendored"; exit 1
      fi
      files=""
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      [ -n "$lic$files" ] || { echo "licences: $c has neither a licence file nor a licence field"; exit 1; }
      mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done < compiled.txt
    # MPL-2.0 section 3.2(a): the Executable Form comes with where its
    # Source Code Form is. The checksum is the lock file's, which cargo
    # checked the vendored copy against.
    for c in $mpl; do
      name=${c%-*}; ver=${c##*-}; sum=""; repo=""; at=""
      while IFS= read -r line; do
        case "$line" in
          '[[package]]') at="" ;;
          "name = \"$name\"") at=name ;;
          "version = \"$ver\"") [ "$at" = name ] && at=both ;;
          'checksum = "'*) [ "$at" = both ] && { sum=${line#checksum = \"}; sum=${sum%\"}; } ;;
        esac
      done < kit/Cargo.lock
      while IFS= read -r line; do
        case "$line" in 'repository = "'*) repo=${line#repository = \"}; repo=${repo%\"} ;; esac
      done < "$v/$c/Cargo.toml"
      [ -n "$sum" ] && [ -e "$out/$c/LICENSE" ] || { echo "licences: $c: no checksum in the lock file or no LICENSE file"; exit 1; }
      {
        echo "$name $ver is used unchanged in kit_node_host.node, under the Mozilla Public License 2.0 (LICENSE, beside this file)."
        echo "Its source, as published: https://crates.io/api/v1/crates/$name/$ver/download"
        echo "SHA-256 of that archive: $sum"
        echo "Its project: $repo"
        echo "This image's own source, which names it in kit/Cargo.lock: https://github.com/rougeos/rouge"
      } > "$out/$c/SOURCE"
      echo "licences: $c is MPL-2.0, unchanged (D211): LICENSE and SOURCE installed"
    done
    [ "$n" -gt 0 ] || { echo "licences: no compiled crate was listed"; exit 1; }
    echo "licences: $have vendored crates ($want in the lock file); $n compiled crates with their licence files, $ours of our own"
