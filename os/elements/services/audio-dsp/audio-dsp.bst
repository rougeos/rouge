# rouge-audio-dsp: hardware-agnostic speaker protection lease and continuous-safe
# ceiling service (T316, T324 stage C1a; os/docs/service.md).
#
# Zero external crate dependencies (pure Rust std), so no cargo-vendor source
# is required. No maker profiles are embedded or installed by this element;
# hardware variants provide their own profiles under
# /usr/share/rouge/variants/<variant>/audio-dsp/.
#
# Cargo's [profile.release] strips the binary itself (strip = true), so
# BuildStream's debug-split step is disabled (strip-binaries: '') and the
# install guard verifies the shipped binary is a stripped ELF64 with no
# .symtab/.debug_* sections and no test/mock code compiled in.
#
# Kept in oci/test/stack.bst only (os/files/product-absent keeps it out of
# every product image until reviewed and binary size is weighed).
kind: manual

sources:
- kind: local
  path: services/audio-dsp
  directory: services/audio-dsp

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  MAXJOBS: '%{max-jobs}'
  RUSTFLAGS: '-D warnings'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  name: rouge-audio-dsp
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - |
    set -eu
    cc -O2 -Wall -Werror services/audio-dsp/tests/abi_check.c -o abi_check
    ./abi_check
    rm -f abi_check
  # Element stages only services/audio-dsp (hardware-agnostic); repo-level cargo test runs the shipped j313.json test directly.
  - cargo test --frozen --offline --manifest-path services/audio-dsp/Cargo.toml --all-targets --jobs "${MAXJOBS}" -- --skip shipped_j313_profile_enables_phase2_dsp_and_enforces_minus_30_db_ceiling
  - cargo test --release --frozen --offline --manifest-path services/audio-dsp/Cargo.toml --all-targets --jobs "${MAXJOBS}" -- --skip shipped_j313_profile_enables_phase2_dsp_and_enforces_minus_30_db_ceiling
  - cargo build --release --frozen --offline --manifest-path services/audio-dsp/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 services/audio-dsp/target/release/rouge-audio-dsp "%{install-root}%{libexecdir}/%{name}/rouge-audio-dsp"
  - install -Dm644 services/audio-dsp/units/rouge-audio-dsp.service "%{install-root}%{unitdir}/rouge-audio-dsp.service"
  - install -Dm644 services/audio-dsp/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-audio-dsp.conf"
  - install -Dm644 services/audio-dsp/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    bin="%{install-root}%{libexecdir}/%{name}/rouge-audio-dsp"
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
      'MockBackend' \
      '--mock'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "audio-dsp.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
