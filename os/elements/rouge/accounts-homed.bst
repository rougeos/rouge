# The earlier account service (spec 23, decision D114): the front end
# through which every call to systemd-homed is made, and its command-line
# client, in one Rust binary (os/accounts built with the cargo feature
# homed). Chosen with the project option accounts=homed; kept buildable
# until the service of rouge/accounts.bst (spec 26, D134) is accepted.
kind: manual

(@):
- include/accounts-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

# What it runs at run time (homectl, mount, btrfs, cryptsetup, losetup,
# systemctl) comes with rouge/system.bst, which lists both elements.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/rouge-accounts'

config:
  build-commands:
  - cargo build --release --frozen --features homed --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-accounts "%{install-root}%{bindir}/rouge-accounts"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-accounts.service
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-accounts.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-accounts.service"
  # homed's directories on the machine area (D111), and its shutdown.
  - install -Dm644 homed/50-rouge-machine-area.conf "%{install-root}%{unitdir}/systemd-homed.service.d/50-rouge-machine-area.conf"
  - install -Dm644 homed/50-rouge-no-deactivate-all.conf "%{install-root}%{unitdir}/systemd-homed-activate.service.d/50-rouge-no-deactivate-all.conf"
  - install -Dm644 homed/50-rouge-homed-cards.conf "%{install-root}%{unitdir}/rouge-machine-area.service.d/50-rouge-homed-cards.conf"
  # The empty skeleton the account service gives homed for new folders.
  - install -d "%{install-root}%{indep-libdir}/rouge/skel"
  # homed's units are enabled by this preset only: rouge/presets.bst ends with
  # `disable *` (spec 24 section 12).
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system-preset" homed/05-rouge-accounts-homed.preset
  # License texts (T1730): ours, and every vendored crate's, as
  # services/apps/apps.bst has them.
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    for d in ../.vendored-crates/*/; do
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
