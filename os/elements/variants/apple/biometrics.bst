# Apple Silicon Touch ID Varlink service (com.rougeos.Biometrics, T477).
#
# Built strictly offline with --no-default-features (never --features mock,
# never --all-features) against os/peer and vendored crates (futures-lite,
# libc, serde, serde_json, tokio, zbus). During build, both the
# --no-default-features suite and the --features mock integration suite
# (varlink_e2e, using a separate target directory) run in debug and --release
# modes. Cargo's [profile.release] strips the binary (strip = true), so
# BuildStream's debug-split step is disabled (strip-binaries: ''); the install
# guard verifies the installed ELF is stripped of .symtab/.debug_* and contains
# no mock flags or legacy D-Bus interface strings.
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
  ref: 5fe5a2e2bc232a247cc309049d5c09f27fe06ded
- kind: cargo-vendor
  manifest: hardware/apple/biometrics/Cargo.toml
  ref: 5c7963170a24b34fb079d194ee47852435e227911c0519b5bd1fade94ba27ff1
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/biometrics
  directory: license-texts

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
  # The licence of every crate in Cargo.lock: ours and each vendored one,
  # matching services/power/power.bst (writes INDEX and copies every licence
  # file without creating empty folders for crates that carry only the Cargo
  # license field, such as r-efi).
  - install -Dm644 hardware/apple/biometrics/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    v=.cargo-home/vendor
    out="%{install-root}%{licensedir}/crates"
    want=0; name=""; ver=""
    while IFS= read -r line; do
      case "$line" in
        '[[package]]') name=""; ver="" ;;
        'name = "'*) name=${line#name = \"}; name=${name%\"} ;;
        'version = "'*) ver=${line#version = \"}; ver=${ver%\"} ;;
        'source = '*)
          want=$((want + 1))
          [ -d "$v/$name-$ver" ] || { echo "licences: $name $ver is in the lock file but not vendored"; exit 1; } ;;
      esac
    done < hardware/apple/biometrics/Cargo.lock
    have=$(( $(ls "$v" | wc -l) ))
    [ "$have" -eq "$want" ] || { echo "licences: $have vendored folders, $want packages in the lock file"; exit 1; }
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0
    for d in "$v"/*/; do
      d=${d%/}; c=${d##*/}
      lic=""; lf=""; files=""
      while IFS= read -r l; do
        case "$l" in
          'license = "'*) [ -n "$lic" ] || { lic=${l#license = \"}; lic=${lic%\"}; } ;;
          'license-file = "'*) [ -n "$lf" ] || { lf=${l#license-file = \"}; lf=${lf%\"}; } ;;
        esac
      done < "$d/Cargo.toml"
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      case " $files " in *" ${lf##*/} "*) ;; *) [ -z "$lf" ] || [ ! -e "$d/$lf" ] || files="$files $lf" ;; esac
      [ -n "$lic$files" ] || { echo "licences: $c has neither a licence file nor a licence field"; exit 1; }
      [ -z "$files" ] || mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done
    echo "licences: $have vendored crates, $want packages of the lock file besides ours, $n folders"
  # A crate that is built and brings no license text is given one by its line
  # in files/license-texts/index.d/biometrics, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --no-default-features --manifest-path hardware/apple/biometrics/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw hardware/apple/biometrics/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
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
