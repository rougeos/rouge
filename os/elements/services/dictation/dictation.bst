# rouge-dictation: confined on-device speech-to-text service (T2621;
# os/services/dictation/README.md).
#
# Uses rouge-peer (os/peer/) for caller verification, OpenSSL libcrypto FFI for
# ML-DSA-65/SHA-256 verification, and pure-Rust std for log-mel extraction,
# maker-agnostic accelerator backend dispatch, and FP16 NEON decoding. Only
# `libc` (via rouge-peer) is vendored, enforced by the install-time crate
# allowlist below.
#
# BuildStream's debug-split step is disabled (strip-binaries: ''). Instead, we
# first compile unstripped (CARGO_PROFILE_RELEASE_STRIP=none) so the build guard
# inspects the real ELF `.symtab` for forbidden signing/mock symbols, then strip
# the binary and verify ELF64 PIE (`ET_DYN`), Full RELRO (`PT_GNU_RELRO` +
# `BIND_NOW`), non-executable stack (`PT_GNU_STACK` without `PF_X`), zero
# `.symtab`/`.debug*` sections, and zero forbidden literals.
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
# libsystemd.so.0 is dlopen'd at runtime (matching services/network/network.bst;
# provided by systemd in rouge/system.bst).
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/openssl.bst
- rouge/dictation-rights.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'
  RUSTFLAGS: '-D warnings -C relocation-model=pic -C link-arg=-Wl,-z,relro,-z,now -C link-arg=-Wl,-z,noexecstack'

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
  - CARGO_PROFILE_RELEASE_STRIP=none cargo build --release --frozen --offline --manifest-path services/dictation/Cargo.toml --jobs "${MAXJOBS}"
  - |
    set -eu
    unstripped="services/dictation/target/release/rouge-dictation"
    python3 -I - "$unstripped" <<'PY'
    import struct, sys
    data = open(sys.argv[1], "rb").read()
    assert data[:4] == b"\x7fELF" and data[4] == 2, "not ELF64"
    endian = "<" if data[5] == 1 else ">"
    e_shoff = struct.unpack_from(endian + "Q", data, 40)[0]
    e_shentsize, e_shnum, e_shstrndx = struct.unpack_from(endian + "HHH", data, 58)
    shs = []
    for i in range(e_shnum):
        sh_name, sh_type, _flags, _addr, sh_off, sh_sz, sh_link, _info, _align, sh_entsize = (
            struct.unpack_from(endian + "IIQQQQIIQQ", data, e_shoff + i * e_shentsize)
        )
        shs.append((sh_name, sh_type, sh_off, sh_sz, sh_link, sh_entsize))
    symtabs = [s for s in shs if s[1] == 2]
    dynsyms = [s for s in shs if s[1] == 11]
    assert symtabs, "expected SHT_SYMTAB in unstripped binary before symbol audit"
    assert dynsyms, "expected SHT_DYNSYM in unstripped binary before symbol audit"
    forbidden = (
        "test_signing",
        "sign_manifest",
        "sign-manifest",
        "ROUGE_DICTATION_TEST_MOCK",
        "EVP_DigestSign",
        "EVP_PKEY_new_raw_private_key",
        "EVP_PKEY_Q_keygen",
        "EVP_PKEY_sign",
    )
    for _, sh_type, sh_off, sh_sz, sh_link, sh_entsize in symtabs + dynsyms:
        assert sh_entsize >= 24 and sh_link < len(shs)
        str_off, str_sz = shs[sh_link][2], shs[sh_link][3]
        strtab = data[str_off:str_off + str_sz]
        sec_kind = ".symtab" if sh_type == 2 else ".dynsym"
        for off in range(sh_off, sh_off + sh_sz, sh_entsize):
            st_name = struct.unpack_from(endian + "I", data, off)[0]
            end = strtab.find(b"\0", st_name)
            sym = strtab[st_name:end].decode("ascii", "replace")
            for bad in forbidden:
                assert bad not in sym, f"forbidden symbol {bad!r} found in unstripped {sec_kind}: {sym!r}"
    # What the binary takes from OpenSSL is what is listed here, and nothing else.
    used = {"EVP_" + n for n in (
        "MD_CTX_new MD_CTX_free sha256 DigestInit_ex DigestUpdate DigestFinal_ex "
        "PKEY_new_raw_public_key_ex PKEY_free DigestVerifyInit_ex DigestVerify"
    ).split()}
    taken = set()
    for _, sh_type, sh_off, sh_sz, sh_link, sh_entsize in dynsyms:
        str_off, str_sz = shs[sh_link][2], shs[sh_link][3]
        strtab = data[str_off:str_off + str_sz]
        for off in range(sh_off, sh_off + sh_sz, sh_entsize):
            st_name, _info, _other, st_shndx = struct.unpack_from(endian + "IBBH", data, off)
            sym = strtab[st_name:strtab.find(b"\0", st_name)].decode("ascii", "replace")
            if st_shndx == 0 and sym.startswith(("EVP_", "OSSL_", "PEM_", "d2i_")):
                taken.add(sym)
    assert "EVP_DigestVerify" in taken, "the OpenSSL symbol audit saw no verify call"
    assert taken <= used, f"OpenSSL symbols that the service is not listed to use: {sorted(taken - used)}"
    PY
    strip --strip-all "$unstripped"
  install-commands:
  - install -Dm755 services/dictation/target/release/rouge-dictation "%{install-root}%{libexecdir}/%{name}/rouge-dictation"
  - install -Dm644 -t "%{install-root}%{unitdir}" services/dictation/units/rouge-dictation.service services/dictation/units/rouge-dictation.socket
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-dictation.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-dictation.socket"
  # os/tools/service-check requires usr/lib/sysusers.d/{name}.conf; ASCII order
  # runs 50-rouge-accel.conf (from rouge/dictation-rights.bst) before rouge-dictation.conf.
  - install -Dm644 services/dictation/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-dictation.conf"
  - install -Dm644 services/dictation/com.rougeos.Dictation.varlink "%{install-root}%{sharedir}/com.rougeos.Dictation.varlink"
  - install -Dm644 services/dictation/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    for d in .cargo-home/vendor/*/; do
      c=$(basename "$d")
      case "$c" in
        libc|libc-*) ;;
        *)
          echo "dictation.bst: unexpected vendored crate '$c' (only libc is allowed)" >&2
          exit 1
          ;;
      esac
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
    e_type = struct.unpack_from(endian + "H", data, 16)[0]
    assert e_type == 3, f"binary is not PIE (ET_DYN=3): e_type={e_type}"
    e_phoff = struct.unpack_from(endian + "Q", data, 32)[0]
    e_shoff = struct.unpack_from(endian + "Q", data, 40)[0]
    e_phentsize, e_phnum, e_shentsize, e_shnum, e_shstrndx = struct.unpack_from(endian + "HHHHH", data, 54)

    has_relro = False
    has_nx_stack = False
    dyn_off = dyn_sz = None
    for i in range(e_phnum):
        p_type, p_flags, p_off, _vaddr, _paddr, p_filesz, _memsz, _align = (
            struct.unpack_from(endian + "IIQQQQQQ", data, e_phoff + i * e_phentsize)
        )
        if p_type == 0x6474e552:  # PT_GNU_RELRO
            has_relro = True
        elif p_type == 0x6474e551:  # PT_GNU_STACK
            assert (p_flags & 1) == 0, f"executable stack detected: p_flags={p_flags:#x}"
            has_nx_stack = True
        elif p_type == 2:  # PT_DYNAMIC
            dyn_off, dyn_sz = p_off, p_filesz

    assert has_relro, "missing PT_GNU_RELRO"
    assert has_nx_stack, "missing non-executable PT_GNU_STACK"
    assert dyn_off is not None, "missing PT_DYNAMIC"

    has_bind_now = False
    for off in range(dyn_off, dyn_off + dyn_sz, 16):
        d_tag, d_val = struct.unpack_from(endian + "qQ", data, off)
        if d_tag == 0:
            break
        if d_tag == 24:  # DT_BIND_NOW
            has_bind_now = True
        elif d_tag == 30 and (d_val & 0x8):  # DT_FLAGS & DF_BIND_NOW
            has_bind_now = True
        elif d_tag == 0x6ffffffb and (d_val & 0x1):  # DT_FLAGS_1 & DF_1_NOW
            has_bind_now = True
    assert has_bind_now, "Full RELRO missing BIND_NOW / DF_1_NOW"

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
      'sign_manifest' \
      'test_signing' \
      'ROUGE_DICTATION_TEST_MOCK' \
      'EVP_DigestSign' \
      'EVP_PKEY_new_raw_private_key' \
      'EVP_PKEY_Q_keygen' \
      'EVP_PKEY_sign'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "dictation.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
