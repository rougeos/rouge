# Apple Silicon Touch ID D-Bus service (io.rouge.Biometrics, T463).
#
# The installed binary is built strictly offline with --no-default-features
# (never --features mock, never --all-features) and zero external crate
# dependencies. During build, both the --no-default-features suite and the
# --features mock integration suite (including dbus_e2e, using a separate
# target directory) run in debug and --release modes. Cargo's [profile.release]
# strips the binary (strip = true), so BuildStream's debug-split step is
# disabled (strip-binaries: ''); the install guard verifies the installed ELF
# is stripped of .symtab/.debug_* and contains no mock flags or mock strings.
# Activated on demand by D-Bus (io.rouge.Biometrics.service); no
# multi-user.target.wants symlink is installed.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 16e136c2615783ba491c5c37182b9e57d2a9e2c1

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
  - install -Dm644 hardware/apple/biometrics/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
      '726f75676562696f6d65747269637331'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "biometrics.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
