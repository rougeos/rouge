# rouge-memory, the memory guard (task T1308; spec 32 section 2.2;
# os/memory-guard/README.md). As shipped it only watches. What switches
# pausing on is installed where nothing reads it, under
# /usr/share/rouge/memory-pausing/, laid out as /run/systemd is.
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
  ref: f32a2c513639a58c5c6e225559cd2594484585e783c660f3a57e619dbc843f3e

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
  pausingdir: '%{datadir}/rouge/memory-pausing'
  licensedir: '%{datadir}/licenses/rouge-memory'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 memory-guard/target/release/rouge-memory "%{install-root}%{libexecdir}/rouge-memory/rouge-memory"
  - install -Dm644 -t "%{install-root}%{unitdir}" memory-guard/units/rouge-memory.service
  - |
    cd memory-guard/pausing
    find . -type f | while read -r f; do
      install -Dm644 "$f" "%{install-root}%{pausingdir}/${f#./}"
    done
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
