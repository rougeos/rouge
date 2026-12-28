# rouge-permissions (T1733): puts the questions about what an app may do to the
# person, and tells the starts that wait. A user unit started by its socket
# (os/services/permissions/README.md). In the TEST/dev image only until both
# outside readings are done and the desktop asks (os/files/product-absent).
kind: manual

sources:
- kind: local
  path: services/permissions
  directory: services/permissions
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/permissions/Cargo.toml
  ref: f32a2c513639a58c5c6e225559cd2594484585e783c660f3a57e619dbc843f3e

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

# Who keeps the answers, and who knows where an app is from.
runtime-depends:
- services/answers/answers.bst
- services/apps/apps.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-permissions
  userunitdir: '%{indep-libdir}/systemd/user'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/permissions/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/permissions/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/permissions/target/release/rouge-permissions
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/permissions/units/*
  # The socket is on in every person's session; the service starts at its
  # first connection.
  - install -d "%{install-root}%{userunitdir}/default.target.wants"
  - ln -s ../rouge-permissions.socket "%{install-root}%{userunitdir}/default.target.wants/rouge-permissions.socket"
  # The licence of every crate in the binaries: ours and each vendored one.
  # A crate needs a licence text (LICENSE, LICENCE, COPYING, any case); a
  # NOTICE is installed beside it but is not one.
  - install -Dm644 services/permissions/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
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
      [ "$texts" -gt 0 ] || { echo "no licence text in the crate $c (a NOTICE alone is not one)" >&2; exit 1; }
    done
