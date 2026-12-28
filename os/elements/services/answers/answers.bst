# rouge-answers (T1733): keeps each person's answers to what an app may do. A
# system service, socket-activated, as its own user with no capability
# (os/services/answers/README.md). In the TEST/dev image only until both
# outside readings are done and the desktop asks (os/files/product-absent).
kind: manual

sources:
- kind: local
  path: services/answers
  directory: services/answers
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/answers/Cargo.toml
  ref: f32a2c513639a58c5c6e225559cd2594484585e783c660f3a57e619dbc843f3e

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# The answers are in the machine area (rouge-machine-area.service).
- rouge/machine-area.bst
# The folder that says that something changed.
- rouge/answers-rights.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-answers
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/answers/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/answers/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/answers/target/release/rouge-answers
  - install -Dm644 -t "%{install-root}%{unitdir}" services/answers/units/rouge-answers.service services/answers/units/rouge-answers.socket
  # The socket is on; the service starts at its first connection.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-answers.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-answers.socket"
  - install -Dm644 services/answers/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-answers.conf"
  - install -Dm644 services/answers/area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-answers.conf"
  # The licence of every crate in the binaries: ours and each vendored one.
  # A crate needs a licence text (LICENSE, LICENCE, COPYING, any case); a
  # NOTICE is installed beside it but is not one.
  - install -Dm644 services/answers/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
