# rouge-memory, the memory guard (task T1308; spec 32 section 2.2;
# os/memory-guard/README.md). By itself it only watches; what switches pausing
# on is rouge/memory-pausing.bst, in the images that have the desktop.
kind: manual

sources:
- kind: local
  path: memory-guard
  directory: memory-guard
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: memory-guard/Cargo.toml
  ref: 803660620c2e76c7a66d6cd133c7bc2a4f6b7668218c1a072adc9dcfeb0df46d

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/rouge-memory'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}" --no-run
  # A test that waits for ever fails by itself.
  - timeout --kill-after=10 300 cargo test --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 memory-guard/target/release/rouge-memory "%{install-root}%{libexecdir}/rouge-memory/rouge-memory"
  - install -Dm644 -t "%{install-root}%{unitdir}" memory-guard/units/rouge-memory.service
  - install -Dm644 memory-guard/LICENSE "%{install-root}%{licensedir}/LICENSE"
  # The licence texts of the crates in the binary.
  - |
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      texts=0
      for f in "$d"*; do
        [ -f "$f" ] || continue
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]*) texts=$((texts + 1)) ;;
          [Nn][Oo][Tt][Ii][Cc][Ee]*) ;;
          *) continue ;;
        esac
        install -Dm644 "$f" "%{install-root}%{licensedir}/crates/$c/${f##*/}"
      done
      [ "$texts" -gt 0 ] || { echo "licences: $c has no licence text"; exit 1; }
    done
