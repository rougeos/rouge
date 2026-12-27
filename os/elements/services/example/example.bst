# rouge-example, the skeleton of a service on Rouge (os/docs/service.md;
# task T213): one system service, socket-activated, as its own user with
# no capability, and one per-user service. In the TEST/dev image only
# (oci/test/stack.bst); os/files/product-absent keeps it out of every product image.
#
# Its source is ours, so it comes from this repository by path: the
# skeleton and the caller check it uses (os/peer). Another team's service
# takes its source from its own repository at a pinned commit instead:
#
#   sources:
#   - kind: git_repo
#     url: github:<org>/<repo>.git
#     track: main
#     ref: <commit>
#   - kind: cargo-vendor
#     manifest: <path>/Cargo.toml
#     ref: <digest, written by os/tools/bst source track>
#
# as rouge/compositor.bst does for desktop/compositor.
kind: manual

sources:
- kind: local
  path: services/example
  directory: services/example
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/example/Cargo.toml
  ref: be53021050a3367d743044b9bddb07aabb25bf3a08c674d89f4a086463b973ba

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# Its state is in the machine area (rouge-machine-area.service).
- rouge/machine-area.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-example
  unitdir: '%{indep-libdir}/systemd/system'
  userunitdir: '%{indep-libdir}/systemd/user'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/example/Cargo.toml --jobs "${MAXJOBS}"
  # The crate's tests and the skeleton's own (the real-kernel test asserts
  # the one refusal this sandbox gives: every kernel call answered).
  - cargo test --release --frozen --offline --manifest-path peer/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/example/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/example/target/release/rouge-example services/example/target/release/rouge-example-user
  - install -Dm644 -t "%{install-root}%{unitdir}" services/example/units/rouge-example.service services/example/units/rouge-example.socket
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/example/units/rouge-example-user.service
  # The socket is on; the service starts at its first connection.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-example.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-example.socket"
  - install -Dm644 services/example/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-example.conf"
  # The size limit of its folder in the machine area (os/docs/service.md).
  - install -Dm644 services/example/area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-example.conf"
  # The licence of every crate in the binaries: ours and each vendored one.
  # A crate needs a licence text (LICENSE, LICENCE, COPYING, any case); a
  # NOTICE is installed beside it but is not one.
  - install -Dm644 services/example/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
