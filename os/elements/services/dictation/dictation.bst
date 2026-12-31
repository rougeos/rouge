# rouge-dictation: confined on-device speech-to-text service (T2621;
# os/services/dictation/README.md).
#
# Uses rouge-peer (os/peer/) for caller verification and pure-Rust std for
# Ed25519/SHA-256 verification, log-mel extraction, Linux DRM accel ioctl
# submission, and FP16 NEON decoding. Only libc (via rouge-peer) is vendored.
#
# Cargo's [profile.release] strips the binary itself (strip = true), so
# BuildStream's debug-split step is disabled (strip-binaries: '') and the
# install guard verifies the shipped binary is a stripped ELF64 with no
# .symtab/.debug_* sections and no test/signing helper compiled in.
#
# Kept in oci/test/stack.bst only (os/files/product-absent keeps it out of
# every product image until both outside security readings and unprivileged
# refusal tests pass).
kind: manual

sources:
- kind: local
  path: services/dictation
  directory: services/dictation
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/dictation/Cargo.toml
  ref: 441b1856edc771eaad694ebae890236b0286fdf4f9d3aa0be5b52d250e2a1968

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/dictation-rights.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'
  RUSTFLAGS: '-D warnings'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  name: rouge-dictation
  unitdir: '%{indep-libdir}/systemd/system'
  sharedir: '%{datadir}/%{name}'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo test --release --frozen --offline --manifest-path services/dictation/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo build --release --frozen --offline --manifest-path services/dictation/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 services/dictation/target/release/rouge-dictation "%{install-root}%{libexecdir}/%{name}/rouge-dictation"
  - install -Dm644 -t "%{install-root}%{unitdir}" services/dictation/units/rouge-dictation.service services/dictation/units/rouge-dictation.socket
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-dictation.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-dictation.socket"
  - install -Dm644 services/dictation/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-dictation.conf"
  - install -Dm644 services/dictation/com.rougeos.Dictation.varlink "%{install-root}%{sharedir}/com.rougeos.Dictation.varlink"
  - install -Dm644 services/dictation/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
  - |
    set -eu
    bin="%{install-root}%{libexecdir}/%{name}/rouge-dictation"
    [ -f "$bin" ]
    [ ! -L "$bin" ]
    python3 -I - "$bin" <<'PY'
    import struct, sys
    data = open(sys.argv[1], "rb").read()
    assert data[:4] == b"\x7fELF" and data[4] == 2, "not ELF64"
    endian = "<" if data[5] == 1 else ">"
    e_shoff = struct.unpack_from(endian + "Q", data, 40)[0]
    e_shentsize, e_shnum, e_shstrndx = struct.unpack_from(endian + "HHH", data, 58)
    assert e_shnum > 0 and e_shstrndx < e_shnum, "invalid ELF section headers"
    shstr_off, shstr_sz = struct.unpack_from(endian + "QQ", data, e_shoff + e_shstrndx * e_shentsize + 24)
    shstr = data[shstr_off:shstr_off + shstr_sz]
    for i in range(e_shnum):
        sh_name, sh_type = struct.unpack_from(endian + "II", data, e_shoff + i * e_shentsize)
        name = shstr[sh_name:shstr.find(b"\0", sh_name)].decode("ascii", "replace")
        assert sh_type != 2, f"binary is not stripped: SHT_SYMTAB section {name!r} present"
        assert not name.startswith(".debug"), f"binary is not stripped: debug section {name!r} present"
    PY
    for forbidden in \
      'sign-manifest' \
      'ed25519_sign' \
      'ROUGE_DICTATION_TEST_MOCK'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "dictation.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
