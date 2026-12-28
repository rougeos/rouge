# rouge-memory, the memory guard (task T1308; spec 32 section 2.2;
# os/memory-guard/README.md). As shipped it only watches. What switches
# pausing on is installed where nothing reads it, under
# /usr/share/rouge/memory-pausing/, laid out as /run/systemd is.
kind: manual

sources:
- kind: local
  path: memory-guard
  directory: memory-guard
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: memory-guard/Cargo.toml
  ref: f32a2c513639a58c5c6e225559cd2594484585e783c660f3a57e619dbc843f3e

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
# The helper's tests load it, as the helper does.
- freedesktop-sdk.bst:components/systemd-libs.bst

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
  pausingdir: '%{datadir}/rouge/memory-pausing'
  licensedir: '%{datadir}/licenses/rouge-memory'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}" --no-run
  # A test that waits for ever fails by itself.
  - timeout --kill-after=10 300 cargo test --release --frozen --offline --manifest-path memory-guard/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 memory-guard/target/release/rouge-memory "%{install-root}%{libexecdir}/rouge-memory/rouge-memory"
  - install -Dm644 -t "%{install-root}%{unitdir}" memory-guard/units/rouge-memory.service
  # The whole tree, then one file of each folder by name: an install that
  # comes out empty fails the build. (The sandbox has no find.)
  - |
    install -d "%{install-root}%{pausingdir}"
    cp -R memory-guard/pausing/. "%{install-root}%{pausingdir}/"
    for f in system/rouge-memory.socket system/rouge-memory-accounts.socket system/rouge-memory.service.d/60-rouge-pausing.conf \
             user/session.slice.d/60-rouge-memory.conf oomd.conf.d/60-rouge-memory.conf; do
      test -f "%{install-root}%{pausingdir}/$f" || { echo "not installed: $f"; exit 1; }
    done
  - install -Dm644 memory-guard/LICENSE "%{install-root}%{licensedir}/LICENSE"
  # The licence texts of the crates in the binary.
  - |
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      texts=0
      for f in "$d"*; do
        [ -f "$f" ] || continue
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]*) texts=$((texts + 1)) ;;
          [Nn][Oo][Tt][Ii][Cc][Ee]*) ;;
          *) continue ;;
        esac
        install -Dm644 "$f" "%{install-root}%{licensedir}/crates/$c/${f##*/}"
      done
      [ "$texts" -gt 0 ] || { echo "licences: $c has no licence text"; exit 1; }
    done
