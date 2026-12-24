# rouge-leave (T878): one call to sign out, restart or shut down, for the
# person at the screen. A system service, socket-activated, as its own user
# with no capability (os/services/leave/README.md). What it may ask of the
# login service and of systemd is given by the base, in an element of its
# own (rouge/leave-rights.bst). In the TEST/dev image only until both outside
# readings are done and the desktop calls it (os/files/product-absent).
kind: manual

sources:
- kind: local
  path: services/leave
  directory: services/leave
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/leave/Cargo.toml
  ref: df071b88dab569c1884c6464ffd32fb4fc499d8cdd06a7468da3e0d43c6ab262

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/polkit.bst
- rouge/leave-rights.bst
# What signs a person out.
- rouge/accounts.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-leave
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/leave/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/leave/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/leave/target/release/rouge-leave
  - install -Dm644 -t "%{install-root}%{unitdir}" services/leave/units/rouge-leave.service services/leave/units/rouge-leave.socket
  # The socket is on; the service starts at its first connection.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-leave.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-leave.socket"
  - install -Dm644 services/leave/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-leave.conf"
  # The licence of every crate in the binaries: ours and each vendored one.
  # A crate needs a licence text (LICENSE, LICENCE, COPYING, any case); a
  # NOTICE is installed beside it but is not one.
  - install -Dm644 services/leave/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
