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
# The page: a test compares its table of Links with the answers.
- kind: local
  path: docs/apps-service.md
  directory: docs
- kind: cargo-vendor
  manifest: services/apps/Cargo.toml
  ref: a45887327adaf03a38a862ef23adcf0060aa74416ebe6371bd1203a89709d732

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
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/apps/units/*
  # The same program under the name that Settings starts an app's settings page
  # by (src/page.rs).
  - ln -s rouge-apps "%{install-root}%{libexecdir}/%{name}/settings-page"
  # The sockets are on in every person's session, and the units beside the
  # service start at a connection. The service itself is there from the start,
  # for its own updates. The step at sign-in (T515) says Before=basic.target:
  # default.target's start pulls it in, and it comes before all the rest.
  - install -d "%{install-root}%{userunitdir}/default.target.wants"
  - |
    for u in rouge-apps.service rouge-apps-sweep.service rouge-apps.socket rouge-apps-rules.socket rouge-apps-pull.socket rouge-apps-place.socket rouge-apps-bus.socket rouge-apps-hold.socket; do
      ln -s "../$u" "%{install-root}%{userunitdir}/default.target.wants/$u"
    done
  # The step starts only where the account has a copy under a kept id, by the
  # names in its unit: each name of the image's list has its two lines there.
  - |
    u=services/apps/units/rouge-apps-sweep.service
    list=/usr/share/rouge/flatpak/reserved-ids
    names=$(sed '1d; /^#/d; /^$/d' "$list")
    [ -n "$names" ] || { echo "no name in $list"; exit 1; }
    want=$(for n in $names; do
      printf 'ConditionPathExistsGlob=|%%h/config/flatpak/app/%s.*\nConditionPathExistsGlob=|%%h/config/flatpak/runtime/%s.*\n' "$n" "$n"
    done)
    has=$(grep '^ConditionPathExistsGlob=' "$u")
    [ "$want" = "$has" ] || { printf 'the unit of the step at sign-in does not name the kept ids.\nThe list asks for:\n%s\nThe unit has:\n%s\n' "$want" "$has"; exit 1; }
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
