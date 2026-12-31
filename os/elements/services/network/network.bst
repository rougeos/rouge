# rouge-network (T898): the computer's networks, for the person at the screen.
# A system service as its own user with no capability
# (os/services/network/README.md). What the base gives it is in an element of
# its own (rouge/network-rights.bst). In the TEST/dev image only until both
# outside readings are done (os/files/product-absent).
kind: manual

sources:
- kind: local
  path: services/network
  directory: services/network
# One file of that service's, which says whose account a number is.
- kind: local
  path: services/answers/src/folder.rs
  directory: services/answers/src
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/network/Cargo.toml
  ref: "5c7963170a24b34fb079d194ee47852435e227911c0519b5bd1fade94ba27ff1"
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/network
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/network-rights.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-network
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/network/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/network/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/network/target/release/rouge-network
  - install -Dm644 -t "%{install-root}%{unitdir}" services/network/units/rouge-network.service services/network/units/rouge-network.socket
  - install -Dm644 -t "%{install-root}%{datadir}/%{name}" services/network/com.rougeos.Network.varlink
  # Its folder's size limit in the machine area (os/docs/service.md).
  - install -Dm644 services/network/area.conf "%{install-root}%{indep-libdir}/rouge/area.d/rouge-network.conf"
  # The socket is on. The service starts with NetworkManager, or at a first
  # connection before that.
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-network.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-network.socket"
  # Also each time the machine area is opened again (the unit's PartOf= stops
  # it when that is closed).
  - install -d "%{install-root}%{unitdir}/rouge-machine-area.service.wants"
  - ln -s ../rouge-network.service "%{install-root}%{unitdir}/rouge-machine-area.service.wants/rouge-network.service"
  - install -Dm644 services/network/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-network.conf"
  # The licence of every crate in Cargo.lock: ours and each vendored one,
  # as services/portal/portal.bst does (writes INDEX and copies every licence
  # file without creating empty folders for crates that carry only the Cargo
  # license field, such as r-efi).
  - install -Dm644 services/network/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < services/network/Cargo.lock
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
  # in files/license-texts/index.d/network, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/network/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/network/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
