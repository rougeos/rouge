# rouge-media, the system's decoder of H.264, H.265 and AAC (os/services/media;
# T2628, D479): a user unit started by its socket, one process a stream. Its
# tests run against the decoders of services/media/ffmpeg.bst: clips of our own
# and pictures our own encoder writes; no network.
kind: manual

sources:
- kind: local
  path: services/media
  directory: services/media
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/media/Cargo.toml
  ref: f32a2c513639a58c5c6e225559cd2594484585e783c660f3a57e619dbc843f3e

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
# FFmpeg's headers, which its runtime leaves out.
- services/media/ffmpeg.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- services/media/ffmpeg.bst
- rouge/media-rights.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'
  FFMPEG_PREFIX: '%{libexecdir}/rouge-media'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-media
  userunitdir: '%{indep-libdir}/systemd/user'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/media/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/media/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/media/Cargo.toml -p rouge-media-protocol --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/media/target/release/rouge-media
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/media/units/*
  - install -d "%{install-root}%{userunitdir}/default.target.wants"
  - ln -s ../rouge-media.socket "%{install-root}%{userunitdir}/default.target.wants/rouge-media.socket"
  - install -Dm644 services/media/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
