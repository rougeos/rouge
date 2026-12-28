# rouge-bluetooth (T2252): the computer's Bluetooth, for the person at the
# screen. A system service as its own user with no capability
# (os/docs/bluetooth-service.md). What the base gives it is in an element of
# its own (rouge/bluetooth-rights.bst). In the TEST/dev image only until both
# outside readings are done (os/files/product-absent).
kind: manual

sources:
- kind: local
  path: services/bluetooth
  directory: services/bluetooth
# Which folder an account has now: one file of the answers service's, as
# rouge-network takes it (services/network/network.bst).
- kind: local
  path: services/answers/src/folder.rs
  directory: services/answers/src
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/bluetooth/Cargo.toml
  ref: "3e573498626039b047837f459d5c97a6882da39f8f004bc00dbb2bbbd898d4da"
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/bluetooth
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/bluetooth-rights.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-bluetooth
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/bluetooth/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/bluetooth/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/bluetooth/target/release/rouge-bluetooth
  - install -Dm644 -t "%{install-root}%{unitdir}" services/bluetooth/units/rouge-bluetooth.service services/bluetooth/units/rouge-bluetooth.socket
  - install -Dm644 -t "%{install-root}%{datadir}/%{name}" services/bluetooth/com.rougeos.Bluetooth.varlink
  # The socket is on. The base starts the service with the computer.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-bluetooth.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-bluetooth.socket"
  # The size limit of its folder in the machine area (os/docs/service.md).
  - install -Dm644 services/bluetooth/area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-bluetooth.conf"
  - install -Dm644 services/bluetooth/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-bluetooth.conf"
  # The licence of every crate in Cargo.lock: ours and each vendored one,
  # as services/portal/portal.bst does (writes INDEX and copies every licence
  # file without creating empty folders for crates that carry only the Cargo
  # license field, such as r-efi).
  - install -Dm644 services/bluetooth/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < services/bluetooth/Cargo.lock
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
  # in files/license-texts/index.d/bluetooth, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/bluetooth/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/bluetooth/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
