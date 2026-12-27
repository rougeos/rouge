# The power modes of the battery menu (tasks T899, T1620;
# os/docs/power-modes.md): rouge-power-modes, a program of ours that runs as
# root (os/services/power-modes), with its unit, bus rules, polkit action and
# udev rule (files/power-modes). In rouge/ and not services/: a D-Bus policy,
# a polkit action and a udev rule are outside what a service may install.
kind: manual

sources:
- kind: local
  path: services/power-modes
  directory: services/power-modes
- kind: local
  path: files/power-modes
  directory: files
- kind: cargo-vendor
  manifest: services/power-modes/Cargo.toml
  ref: f3a5ce75ace8e00206e55516ba75b7d9eba31760ce369043239ef061a5d522db
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/power-modes
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# Asked about every change of the mode.
- freedesktop-sdk.bst:components/polkit.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  # Cargo's release profile strips (Cargo.toml).
  strip-binaries: ''
  name: rouge-power-modes
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/power-modes/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/power-modes/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/power-modes/target/release/rouge-power-modes
  - install -Dm644 -t "%{install-root}%{unitdir}" files/rouge-power-modes.service
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" files/rouge-power-modes.conf
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/actions" files/org.freedesktop.UPower.PowerProfiles.policy
  - install -Dm644 -t "%{install-root}%{indep-libdir}/udev/rules.d" files/60-rouge-power-modes.rules
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-power-modes.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-power-modes.service"
  # The licence of every crate in Cargo.lock, as services/power/power.bst does.
  - install -Dm644 services/power-modes/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < services/power-modes/Cargo.lock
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
  # in files/license-texts/index.d/power-modes, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/power-modes/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/power-modes/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
