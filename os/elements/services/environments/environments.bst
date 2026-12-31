# rouge-environments (T2355, decision D457): a user service that takes the name
# org.freedesktop.Flatpak in place of Flatpak's session helper
# (rouge/flatpak.bst removes it). It gives `flatpak run` what it asks for at
# every start of an app and runs no command for anybody
# (os/services/environments/README.md). In every image: without it an app
# trusts none of the certificates added to the computer.
kind: manual

sources:
- kind: local
  path: services/environments
  directory: services/environments
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/environments/Cargo.toml
  ref: "5c7963170a24b34fb079d194ee47852435e227911c0519b5bd1fade94ba27ff1"
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/environments
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# What an environment's engine is, and what puts it into the person's network
# (rouge-env). rouge-session has glibc in it (LGPL; freedesktop-sdk ships its
# sources).
- freedesktop-sdk.bst:components/podman.bst
- rouge/person-net.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-environments
  userunitdir: '%{indep-libdir}/systemd/user'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/environments/Cargo.toml --jobs "${MAXJOBS}"
  # tests/session.rs starts real programs and watches the time: it has a machine
  # of its own (.github/workflows/environments.yml).
  - cargo test --release --frozen --offline --manifest-path services/environments/Cargo.toml --jobs "${MAXJOBS}" --bins
  # The holder of a session runs inside whatever image an environment is of, so
  # it needs nothing of it: built static, apart from the rest, and checked to
  # ask for no loader.
  - cargo rustc --release --frozen --offline --manifest-path services/environments/Cargo.toml --jobs "${MAXJOBS}" --bin rouge-session --target-dir static -- -C target-feature=+crt-static
  - |
    set -eu
    # To a file first: in a pipe, a failed readelf would pass.
    readelf --program-headers static/release/rouge-session > headers
    if grep -q INTERP headers; then echo "rouge-session is not static"; exit 1; fi
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/environments/target/release/rouge-environments services/environments/target/release/rouge-env static/release/rouge-session
  # Nothing is linked into a target: the bus starts the service, and the
  # service wants the certificate socket and its server.
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/environments/units/rouge-environments.service services/environments/units/rouge-environments-certs.socket services/environments/units/rouge-environments-certs.service services/environments/units/rouge-environments-sessions.socket services/environments/units/rouge-environments-sessions.service services/environments/units/rouge-environments-commands.socket "services/environments/units/rouge-environments-engine@.service" "services/environments/units/rouge-environments-engine@.socket" services/environments/units/rouge-environments-first.path services/environments/units/rouge-environments-first.service
  # The image of a new environment, named here alone (spec 43).
  - install -Dm644 services/environments/image "%{install-root}%{datadir}/rouge-environments/image"
  # The first environment is made at the switch of development mode: the user
  # manager watches the account's file, and looks once at each sign-in (T2867).
  - install -d "%{install-root}%{userunitdir}/graphical-session.target.wants"
  - ln -s ../rouge-environments-first.path "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-environments-first.path"
  - ln -s ../rouge-environments-first.service "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-environments-first.service"
  # The sessions' socket is there from the sign-in on: Flatpak gives the
  # Terminal only a socket that is there when it starts (T2722). Nothing runs
  # until somebody connects.
  - install -d "%{install-root}%{userunitdir}/default.target.wants"
  - ln -s ../rouge-environments-sessions.socket "%{install-root}%{userunitdir}/default.target.wants/rouge-environments-sessions.socket"
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/services" services/environments/units/org.freedesktop.Flatpak.service
  # The licence of every crate in Cargo.lock: ours and each vendored one,
  # as services/portal/portal.bst does (writes INDEX and copies every licence
  # file without creating empty folders for crates that carry only the Cargo
  # license field, such as r-efi).
  - install -Dm644 services/environments/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < services/environments/Cargo.lock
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
  # in files/license-texts/index.d/environments, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/environments/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/environments/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
