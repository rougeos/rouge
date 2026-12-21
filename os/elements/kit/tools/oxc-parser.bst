# Build tool, never in an image (task T257, stage 2): the parser our style
# compiler uses (packages/style: oxc-parser), as Node loads it while an
# app's bundle is made in the build sandbox. Its N-API binding is built here
# from oxc's source at the tag of the version kit's lock file names
# (oxc-parser 0.163.0, oxc's tag crates_v0.163.0), not taken from the npm
# registry, where it is a prebuilt binary per platform (D179). Its
# JavaScript is taken from the same tag (napi/parser/src-js, all committed
# there and identical to the published files), not from the npm tarball,
# which also holds a WebAssembly build of the parser that D179's check
# refuses.
#
# Built without the package's optional `allocator` feature (mimalloc, a C
# allocator for speed): the system's allocator serves a build tool.
#
# Installed as a package folder that a build's node_modules can link to:
# %{kitbuilddir}/node_modules/oxc-parser, the binding beside bindings.js
# under the name bindings.js looks for first on this platform.
kind: manual

sources:
- kind: git_repo
  url: github:oxc-project/oxc.git
  track: crates_v0.163.0
  ref: crates_v0.163.0-0-gfb1f146b8c52beeda053eca28fc0cf0fb48b7c9d
- kind: cargo-vendor
  manifest: napi/parser/Cargo.toml
  ref: 1c255e827e7916456255e2070f37c78af97db45040910c78c1615086554af6a9

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  kitbuilddir: '%{libdir}/rouge-kit-build'
  pkg: '%{kitbuilddir}/node_modules/oxc-parser'
  licensedir: '%{datadir}/licenses/rouge-kit-build/oxc-parser'
  (?):
  - arch == "aarch64":
      napi-triple: linux-arm64-gnu
  - arch == "x86_64":
      napi-triple: linux-x64-gnu

environment:
  MAXJOBS: '%{max-jobs}'
  CARGO_HOME: '%{build-root}/.cargo-home'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  # oxc's rust-toolchain.toml names a version rustup would fetch; built
  # with freedesktop-sdk's Rust (oxc's rust-version is 1.98.0).
  - rm -f rust-toolchain.toml
  - cargo build --release --frozen --offline -p oxc_parser_napi --jobs "${MAXJOBS}"

  install-commands:
  - install -Dm644 napi/parser/package.json "%{install-root}%{pkg}/package.json"
  # Exactly the files the published package lists (its package.json
  # "files"), so the WASI and browser loaders the folder also holds stay out.
  - |
    cd napi/parser
    for f in \
      src-js/bindings.js \
      src-js/index.d.ts \
      src-js/index.js \
      src-js/wasm.d.ts \
      src-js/wasm.js \
      src-js/webcontainer-fallback.cjs \
      src-js/wrap.js \
      src-js/generated/constants.js \
      src-js/raw-transfer/common.js \
      src-js/raw-transfer/eager.js \
      src-js/raw-transfer/lazy-common.js \
      src-js/raw-transfer/lazy.js \
      src-js/raw-transfer/node-array.js \
      src-js/raw-transfer/supported.js \
      src-js/raw-transfer/visitor.js \
      src-js/visit/index.js \
      src-js/visit/visitor.js \
      src-js/generated/deserialize/js.js \
      src-js/generated/deserialize/js_range.js \
      src-js/generated/deserialize/ts.js \
      src-js/generated/deserialize/ts_range.js \
      src-js/generated/lazy/constructors.js \
      src-js/generated/lazy/type_ids.js \
      src-js/generated/lazy/walk.js \
      src-js/generated/visit/keys.js \
      src-js/generated/visit/type_ids.js \
      src-js/generated/visit/visitor.d.ts \
      src-js/generated/visit/walk.js \
      ; do
      install -Dm644 "$f" "%{install-root}%{pkg}/$f"
    done
  - install -Dm755 target/release/liboxc_parser_napi.so "%{install-root}%{pkg}/src-js/parser.%{napi-triple}.node"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  # Licences, as kit/node-host.bst does them. Vendoring follows oxc's
  # workspace lock file, which holds far more than this crate compiles, so
  # the check is on the crates COMPILED: cargo tree for
  # this build's package, features and platform. Each one's licence files
  # are installed with an index; the build fails on a vendored folder count
  # that differs from the lock file, on a compiled crate with neither a
  # licence file nor a licence field, and on a compiled crate whose licence
  # is MPL or GPL-family with no permissive alternative. The build sandbox
  # has no sed or grep: plain shell.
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
    (cargo tree --frozen --offline -p oxc_parser_napi -e normal,build \
       --prefix none --format '{p}|{l}') | sort -u > compiled.txt
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0; ours=0
    while IFS='|' read -r p lic; do
      lic=${lic% (\*)}
      set -- $p
      c="$1-${2#v}"
      [ ! -e "$out/$c" ] || continue
      case "$lic" in
        *MPL*|*GPL*|*EUPL*|*EPL-*|*CDDL*|*OSL-*)
          case "$lic" in
            *MIT*|*Apache-2.0*) ;;
            *) echo "licences: $c is compiled in and its licence is $lic, with no permissive alternative"; exit 1 ;;
          esac ;;
      esac
      d="$v/$c"
      if [ ! -d "$d" ]; then
        # oxc's own workspace crates (path packages): its LICENSE, installed above.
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
    echo "licences: $have vendored crates ($want in the lock file); $n compiled crates with their licence files, $ours of oxc's own"
