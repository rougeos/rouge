# rouge-metadata-room: gives the partition's metadata its room, once (spec 26
# section 10; os/metadata-room/README.md). Run at each start by its unit, and
# by rouge-install on a new partition.
kind: manual

sources:
- kind: local
  path: metadata-room
  directory: metadata-room
- kind: cargo-vendor
  manifest: metadata-room/Cargo.toml
  ref: 441b1856edc771eaad694ebae890236b0286fdf4f9d3aa0be5b52d250e2a1968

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
  licensedir: '%{datadir}/licenses/rouge-metadata-room'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path metadata-room/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path metadata-room/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 metadata-room/target/release/rouge-metadata-room "%{install-root}%{bindir}/rouge-metadata-room"
  - install -Dm644 -t "%{install-root}%{unitdir}" metadata-room/units/rouge-metadata-room.service
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-metadata-room.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-metadata-room.service"
  - install -Dm644 metadata-room/LICENSE "%{install-root}%{licensedir}/LICENSE"
  # The licence texts of the crates in the binary.
  - |
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      texts=0
      for f in "$d"*; do
        [ -f "$f" ] || continue
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]*) texts=$((texts + 1)) ;;
          *) continue ;;
        esac
        install -Dm644 "$f" "%{install-root}%{licensedir}/crates/$c/${f##*/}"
      done
      [ "$texts" -gt 0 ] || { echo "licences: $c has no licence text"; exit 1; }
    done
