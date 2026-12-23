# Apple Silicon Touch ID Varlink service (com.rougeos.Biometrics, T477).
#
# Built strictly offline with --no-default-features (never --features mock,
# never --all-features) against os/peer and vendored crates (libc, serde,
# serde_json). During build, both the --no-default-features suite and the
# --features mock integration suite (varlink_e2e, using a separate target
# directory) run in debug and --release modes. Cargo's [profile.release]
# strips the binary (strip = true), so BuildStream's debug-split step is
# disabled (strip-binaries: ''); the install guard verifies the installed ELF
# is stripped of .symtab/.debug_* and contains no mock flags or legacy D-Bus
# interface strings.
#
# Socket-activated via rouge-apple-biometrics.socket (linked into
# sockets.target.wants); no multi-user.target.wants symlink is installed.
# Update git_repo.ref and cargo-vendor.ref via:
#   os/tools/bst source track variants/apple/biometrics.bst
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 350a5d2469e70fcc27fbeaf0d6b9e42d7eb4fe3c
- kind: cargo-vendor
  manifest: hardware/apple/biometrics/Cargo.toml
  ref: df071b88dab569c1884c6464ffd32fb4fc499d8cdd06a7468da3e0d43c6ab262

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'
  RUSTFLAGS: '-D warnings'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/rouge-biometrics-apple'

config:
  build-commands:
  - cargo test --frozen --offline --no-default-features --manifest-path hardware/apple/biometrics/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo test --frozen --offline --no-default-features --release --manifest-path hardware/apple/biometrics/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo test --frozen --offline --features mock --manifest-path hardware/apple/biometrics/Cargo.toml --target-dir hardware/apple/biometrics/target-mock --all-targets --jobs "${MAXJOBS}"
  - cargo test --frozen --offline --features mock --release --manifest-path hardware/apple/biometrics/Cargo.toml --target-dir hardware/apple/biometrics/target-mock --all-targets --jobs "${MAXJOBS}"
  - cargo build --release --frozen --offline --no-default-features --manifest-path hardware/apple/biometrics/Cargo.toml --bin rouge-biometrics-apple --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 hardware/apple/biometrics/target/release/rouge-biometrics-apple "%{install-root}%{libexecdir}/rouge/variants/apple/biometrics"
  # Enable socket activation; the service starts on its first connection.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-apple-biometrics.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-apple-biometrics.socket"
  # License texts: ours and every vendored crate's (os/docs/service.md).
  - install -Dm644 hardware/apple/biometrics/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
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
    bin="%{install-root}%{libexecdir}/rouge/variants/apple/biometrics"
    [ -f "$bin" ]
    [ ! -L "$bin" ]
    python3 -I -B - "$bin" <<'PY'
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
      '--mock' \
      '--mock-external' \
      '--self-test' \
      'ROUGE_BIOMETRICS_SELFTEST' \
      'MockBiometricsBackend' \
      'io.rouge.Biometrics' \
      'sep-bio-rearm'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "biometrics.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
