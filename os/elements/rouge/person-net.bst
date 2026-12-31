# rouge-person-net, the network and names of each signed-in person's apps and
# containers (task T2143, D454, D455; os/person-net/README.md): the person's
# holder, the helper (pasta) that joins it to the computer's network, and what
# puts Flatpak's sandboxes and Podman's service into it.
kind: manual

sources:
- kind: local
  path: person-net
  directory: person-net
- kind: cargo-vendor
  manifest: person-net/Cargo.toml
  ref: 441b1856edc771eaad694ebae890236b0286fdf4f9d3aa0be5b52d250e2a1968

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/grep.bst
# The drop-in below states Podman's whole command; it is compared.
- freedesktop-sdk.bst:components/podman.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# ip, for the way back of what comes from the home network.
- freedesktop-sdk.bst:components/iproute2.bst
# pasta; newuidmap and newgidmap.
- freedesktop-sdk.bst:components/passt.bst
- freedesktop-sdk.bst:components/shadow.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'
  userunitdir: '%{indep-libdir}/systemd/user'
  programdir: '%{libexecdir}/rouge-person-net'
  licensedir: '%{datadir}/licenses/rouge-person-net'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path person-net/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path person-net/Cargo.toml --jobs "${MAXJOBS}"
  # Our drop-in states the whole command: it must not outlive a change of theirs.
  - |
    grep -qxF 'ExecStart=/usr/bin/podman $LOGGING system service' "%{indep-libdir}/systemd/user/podman.service"
  install-commands:
  - install -Dm755 person-net/target/release/rouge-person-net "%{install-root}%{programdir}/rouge-person-net"
  # Flatpak's launcher is the same program under this name.
  - ln -s rouge-person-net "%{install-root}%{programdir}/enter"
  - install -Dm644 person-net/network-launcher "%{install-root}%{datadir}/flatpak/network-launcher"
  - install -Dm644 person-net/containers.conf "%{install-root}%{datadir}/rouge/person-net/containers.conf"
  - install -Dm644 -t "%{install-root}%{userunitdir}" person-net/units/rouge-person-net.service person-net/units/rouge-person-net.socket person-net/units/rouge-person-reached.service person-net/units/rouge-person-reached.path
  - install -Dm644 person-net/units/50-rouge-person-net.conf "%{install-root}%{userunitdir}/podman.service.d/50-rouge-person-net.conf"
  - install -Dm644 -t "%{install-root}%{unitdir}" "person-net/units/rouge-apps-net@.service" "person-net/units/rouge-apps-relay@.service"
  - install -Dm644 person-net/units/60-rouge-person-net.conf "%{install-root}%{unitdir}/user@.service.d/60-rouge-person-net.conf"
  - install -Dm644 person-net/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
