# When an idle computer may sleep (D166, D430; spec 22 section 12):
# rouge-idle-guard, a program of ours that runs as root (os/services/idle-guard),
# with its units, udev rule, logind's idle settings and the two times
# (files/idle-guard). In rouge/ and not services/: a udev rule and logind
# settings are outside what a service may install.
kind: manual

sources:
- kind: local
  path: services/idle-guard
  directory: services/idle-guard
- kind: local
  path: peer
  directory: peer
- kind: local
  path: files/idle-guard
  directory: files
- kind: cargo-vendor
  manifest: services/idle-guard/Cargo.toml
  ref: 3e573498626039b047837f459d5c97a6882da39f8f004bc00dbb2bbbd898d4da
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/idle-guard
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/machine-area.bst
# Makes /run/rouge/sleep.
- rouge/sleep.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  # Cargo's release profile strips (Cargo.toml).
  strip-binaries: ''
  name: rouge-idle-guard
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/idle-guard/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/idle-guard/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/idle-guard/target/release/rouge-idle-guard
  - install -Dm755 files/rouge-woke-by "%{install-root}%{libexecdir}/%{name}/woke-by"
  - install -Dm644 -t "%{install-root}%{unitdir}/systemd-suspend.service.d" files/50-rouge-woke-by.conf
  - install -Dm644 -t "%{install-root}%{unitdir}" files/rouge-idle-guard.service files/rouge-idle-guard.socket files/rouge-start-choice.socket
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants" "%{install-root}%{unitdir}/rouge-machine-area.service.wants"
  - ln -s ../rouge-idle-guard.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-idle-guard.service"
  - ln -s ../rouge-idle-guard.service "%{install-root}%{unitdir}/rouge-machine-area.service.wants/rouge-idle-guard.service"
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-idle-guard.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-idle-guard.socket"
  - ln -s ../rouge-start-choice.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-start-choice.socket"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/udev/rules.d" files/82-rouge-idle-guard.rules
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/logind.conf.d" files/50-rouge-idle-sleep.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/rouge/idle-times.d" files/50-rouge.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/tmpfiles.d" files/rouge-idle-guard.conf
  # The licence of every crate in Cargo.lock, as rouge/power-modes.bst does.
  - install -Dm644 services/idle-guard/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < services/idle-guard/Cargo.lock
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
  # in files/license-texts/index.d/idle-guard, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/idle-guard/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/idle-guard/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
