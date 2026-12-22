# Apple Silicon Secure Enclave (apple-sep) keeper of the machine's secret
# (T260, T305, T324; os/docs/hardware-variant.md, "Your keeper of the
# machine's secret").
#
# Built strictly offline with --no-default-features (never --features mock,
# never --all-features), with zero external crate dependencies. The crate's
# test suite runs in both debug and --release modes on the builder's
# architecture alongside the independent Python reference check
# (tests/second-implementation.py). Cargo's [profile.release] strips the
# binary itself (strip = true), so BuildStream's debug-split step is disabled
# (strip-binaries: '') and no /usr/lib/debug file is emitted; the install
# guard verifies the installed binary is an ELF stripped of .symtab/.debug_*
# sections and contains no mock flag or mock seed strings.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: base/variant-apple
  ref: 07cdc71c5b6d69e3c3d4e9ff4df891803ea68d72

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
  licensedir: '%{datadir}/licenses/rouge-machine-secret-apple'

config:
  build-commands:
  - python3 -I hardware/apple/sep/tests/second-implementation.py hardware/apple/sep/src/crypto.rs hardware/apple/sep/src/machine_secret.rs
  - cargo test --frozen --offline --no-default-features --manifest-path hardware/apple/sep/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo test --frozen --offline --no-default-features --release --manifest-path hardware/apple/sep/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo build --release --frozen --offline --no-default-features --manifest-path hardware/apple/sep/Cargo.toml --bin rouge-machine-secret-apple --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 hardware/apple/sep/target/release/rouge-machine-secret-apple "%{install-root}%{libexecdir}/rouge/variants/apple/machine-secret"
  - install -d "%{install-root}%{indep-libdir}/rouge/variants/apple"
  - printf '%s\n' "%{libexecdir}/rouge/variants/apple/machine-secret" > "%{install-root}%{indep-libdir}/rouge/variants/apple/machine-secret.conf"
  - chmod 0644 "%{install-root}%{indep-libdir}/rouge/variants/apple/machine-secret.conf"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    bin="%{install-root}%{libexecdir}/rouge/variants/apple/machine-secret"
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
    names = []
    for i in range(e_shnum):
        sh_name, sh_type = struct.unpack_from(endian + "II", data, e_shoff + i * e_shentsize)
        name = shstr[sh_name:shstr.find(b"\0", sh_name)].decode("ascii", "replace")
        names.append(name)
        assert sh_type != 2, f"binary is not stripped: SHT_SYMTAB section {name!r} present"
        assert not name.startswith(".debug"), f"binary is not stripped: debug section {name!r} present"
    PY
    for forbidden in \
      '--mock' \
      'rouge-sep-m1-sepos13-default' \
      'machine-secret-refkey' \
      'identity-bag-secret' \
      'T6001/J375c' \
      'mock://' \
      '--json'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "machine-secret.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
