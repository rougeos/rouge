# rouge-secrets (os/services/secrets, task T1536): the backend of the Secret
# portal, which gives each sandboxed app 64 bytes of its own, to lock what it
# keeps in its folder (D196). It runs as the signed-in person and starts with
# the session (or through the bus, at a call); the portal's front end
# (rouge/xdg-desktop-portal.bst) is the only caller it answers. Which backends the front end asks is in
# rouge-portals.conf, which services/portal/portal.bst installs.
#
# TEST/dev image only (oci/test/stack.bst), where the desktop's portal backend
# is; os/files/product-absent keeps it out of every product image.
#
# No preset line: the link in graphical-session.target.wants starts it with
# the session. rouge/presets.bst holds the front end's link.
kind: manual

sources:
- kind: local
  path: services/secrets
  directory: services/secrets
- kind: cargo-vendor
  manifest: services/secrets/Cargo.toml
  ref: 3bd22ef6697d00dd0919140c5918e3fc538529370aa2d5544a62f9780bfabc23
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/secrets
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-secrets
  userunitdir: '%{indep-libdir}/systemd/user'
  portaldir: '%{datadir}/xdg-desktop-portal'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/secrets/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/secrets/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/secrets/target/release/rouge-secrets
  - install -Dm644 -t "%{install-root}%{userunitdir}" services/secrets/units/rouge-secrets.service
  - install -d "%{install-root}%{userunitdir}/graphical-session.target.wants"
  - ln -s ../rouge-secrets.service "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-secrets.service"
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/services" services/secrets/units/org.freedesktop.impl.portal.desktop.rouge-secrets.service
  - install -Dm644 -t "%{install-root}%{portaldir}/portals" services/secrets/units/rouge-secrets.portal
  - install -Dm644 services/secrets/LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < services/secrets/Cargo.lock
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
      # A crate with the field alone has its line in the index and no folder
      # (an empty one is not a service's to install, os/tools/service-check).
      [ -z "$files" ] || mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done
    # The build sandbox has coreutils but no sed or grep: plain shell above.
    echo "licences: $have vendored crates, $want packages of the lock file besides ours, $n folders"
  # A crate that is built and brings no license text is given one by its line
  # in files/license-texts/index.d/secrets, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/secrets/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/secrets/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
