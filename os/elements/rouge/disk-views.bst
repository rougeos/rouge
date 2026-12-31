# rouge-disk-views: one more person's folder on an external volume that somebody
# has open, for the service rouge-disks (os/disk-views/README.md). It runs as root,
# so it is the base's and not the service's, whose files os/tools/service-check
# holds to units of its own user.
#
# Only with the service: its socket belongs to that service's user.
kind: manual

sources:
- kind: local
  path: disk-views
  directory: disk-views
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: disk-views/Cargo.toml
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
  name: rouge-disk-views
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path disk-views/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path disk-views/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" disk-views/target/release/rouge-disk-views
  - install -Dm644 -t "%{install-root}%{unitdir}" disk-views/units/rouge-disk-views.socket disk-views/units/rouge-disk-views@.service
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-disk-views.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-disk-views.socket"
  - install -Dm644 disk-views/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
