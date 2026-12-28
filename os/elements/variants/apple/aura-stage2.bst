# Apple Silicon Stage-2 boot loader payload (build-only) for the T261 ESP
# bundle (T1874). Built from our pinned public fork rougeos/aura
# (rouge-aura-t261-rev1: T261 Stage-1 selector + Stage-2 FDT u32 cell handoff).
#
# Never enters the runtime image directly: variants/apple/esp-bundle.bst
# build-depends on this element to assemble bundle.bin and copies its license
# texts into /usr/share/licenses/rouge-esp-bundle-apple/aura/.
# Update git_repo.ref and cargo-vendor.ref via:
#   os/tools/bst -o arch aarch64 -o variant apple source track variants/apple/aura-stage2.bst
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/aura.git
  track: rouge-t261-selector
  ref: rouge-aura-t261-rev1-0-g3be6029f0c8d8c7238ae3d17eeeadd0f7786b516
- kind: cargo-vendor
  manifest: rust/Cargo.toml

  ref: 5a1de8e5938d196e58c1fa9cd6a282939fc041aedccdf2905b201df2f1b20766
build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/rust-src.bst
- freedesktop-sdk.bst:components/llvm.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/gzip.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'
  SOURCE_DATE_EPOCH: '1320937200'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  stagedir: '/usr/lib/rouge-boot/apple'
  licensedir: '%{datadir}/licenses/rouge-esp-bundle-apple/aura'

config:
  build-commands:
  - |
    set -eu
    # Host tests: T261 FDT u32 cell encoding and Rust selector unit tests.
    mkdir -p build
    clang -std=gnu11 -D_GNU_SOURCE -O1 -Wall -Wextra -Werror -Isrc \
      tests/kboot_rouge_host.c src/kboot_rouge.c \
      src/libfdt/fdt.c src/libfdt/fdt_ro.c src/libfdt/fdt_rw.c \
      src/libfdt/fdt_wip.c src/libfdt/fdt_sw.c src/libfdt/fdt_empty_tree.c \
      -o build/kboot_rouge_host
    ./build/kboot_rouge_host
    rm -f build/kboot_rouge_host
    RUSTC_BOOTSTRAP=1 cargo test --frozen --offline --manifest-path rust/Cargo.toml --features esp_log --jobs "${MAXJOBS}"
    # Merge freedesktop-sdk's rust-src vendored stdlib crates with aura's own
    # vendored crates into a build-only CARGO_HOME so -Z build-std=alloc,core
    # resolves 100% offline while keeping .cargo-home/vendor strictly aura's.
    rm -rf build/.cargo-std-home
    mkdir -p build/.cargo-std-home/vendor
    for src in "${PWD}"/.cargo-home/vendor/* /usr/lib/rustlib/src/rust/library/vendor/* /usr/lib/rustlib/src/rust/vendor/*; do
      [ -d "$src" ] || continue
      name=$(basename "$src")
      [ -L "build/.cargo-std-home/vendor/$name" ] || [ -e "build/.cargo-std-home/vendor/$name" ] || ln -s "$src" "build/.cargo-std-home/vendor/$name"
    done
    sed "s|directory = \".*\"|directory = \"${PWD}/build/.cargo-std-home/vendor\"|g" \
      .cargo-home/config.toml > build/.cargo-std-home/config.toml
    # Bare-metal aarch64 Stage-2 build (matches upstream esp-stage2-size.yml).
    CARGO_HOME="${PWD}/build/.cargo-std-home" make -j"${MAXJOBS}" \
      ARCH= \
      USE_CLANG=1 \
      OBJCOPY=objcopy \
      AURA_VERSION_TAG=rouge-aura-t261-rev1 \
      RELEASE=1 \
      CHAINLOADING=1 \
      ESP_STAGE2=1 \
      BUILDSTD=1 \
      BUILTIN_LOGO=aurora \
      build/aura.bin verify-logo

  install-commands:
  - install -Dm644 build/aura.bin "%{install-root}%{stagedir}/aura-stage2.bin"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    for f in LICENSES/* 3rdparty_licenses/*; do
      [ -f "$f" ] || continue
      install -Dm644 "$f" "%{install-root}%{licensedir}/$f"
    done
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      texts=0
      for f in "$d"*; do
        [ -f "$f" ] || continue
        b=$(basename "$f")
        case "$(printf '%s' "$b" | tr '[:upper:]' '[:lower:]')" in
          license*|licence*|copying*) texts=$((texts + 1)) ;;
          notice*) ;;
          *) continue ;;
        esac
        install -Dm644 "$f" "%{install-root}%{licensedir}/crates/$c/$b"
      done
      [ "$texts" -gt 0 ] || { echo "no licence text in crate $c" >&2; exit 1; }
    done
