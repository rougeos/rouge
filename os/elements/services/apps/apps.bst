# rouge-apps, the App Store's service (os/docs/apps-service.md; task T807): a
# user unit started by its socket, and the small program that reads a source's
# catalogue for it. It serves the person's own unsandboxed programs.
#
# Its tests make a signed source of their own and read it through Flatpak's
# library, so the build has Flatpak's commands, gpg and the few tools their
# scripts use; it needs no network.
kind: manual

sources:
- kind: local
  path: services/apps
  directory: services/apps
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/apps/Cargo.toml
  ref: 3dfa8ce2b28cf3efc1ebb8a6d3bb9f6d5d5073de058c19e1d52a2fce47e96347

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/gnupg.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/gzip.bst
- freedesktop-sdk.bst:components/sed.bst
# The list of the ids kept for the image (T527): without it our Flatpak
# installs nothing, and the tests install.
- rouge/flatpak-config.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# libflatpak, with our patches.
- rouge/flatpak.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-apps
  userunitdir: '%{indep-libdir}/systemd/user'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/apps/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/apps/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/apps/target/release/rouge-apps services/apps/target/release/rouge-apps-names
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/apps/units/rouge-apps.service services/apps/units/rouge-apps.socket services/apps/units/rouge-apps-rules@.service services/apps/units/rouge-apps-rules.socket
  # The sockets are on in every person's session; a service starts at a
  # connection.
  - install -d "%{install-root}%{userunitdir}/default.target.wants"
  - ln -s ../rouge-apps.socket "%{install-root}%{userunitdir}/default.target.wants/rouge-apps.socket"
  - ln -s ../rouge-apps-rules.socket "%{install-root}%{userunitdir}/default.target.wants/rouge-apps-rules.socket"
  # The licence of every crate in the binaries: ours and each vendored one.
  # A crate needs a licence text (LICENSE, LICENCE, COPYING, any case); a
  # NOTICE is installed beside it but is not one.
  - install -Dm644 services/apps/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
