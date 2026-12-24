# rouge-portal, the desktop's portal backend (desktop/portal, tasks T340 and
# T341): one program that runs as the signed-in person and answers, through
# the portal front end (rouge/xdg-desktop-portal.bst), what an app asks of
# the desktop. Today that is the settings portal: light or dark, the accent,
# the contrast, reduced motion, and the fonts and window buttons other
# toolkits take (D223). It reads ~/config/desktop/appearance.json, whose
# folder every account is given at sign-in (rouge/presets.bst).
#
# TEST/dev image only (oci/test/stack.bst); os/files/product-absent keeps it
# out of every product image.
#
# What it installs, from desktop/portal/units/ at the same commit:
# - rouge-portal.service, a user unit, with the link that starts it with the
#   graphical session (os/docs/service.md, "The per-user unit"; no preset
#   line, as for every service's unit).
# - the session bus's file for its name, which starts that unit when it is
#   called and not running.
# - rouge.portal, what the front end may ask of it, and rouge-portals.conf,
#   read because the session's XDG_CURRENT_DESKTOP is Rouge (spec 34): the
#   settings portal is answered by this service and every other one by
#   nobody, so an app that asks for one is told so at once.
#
# Sources: desktop/portal/ lives outside os/, which is all that os/tools/bst
# sees, so the element takes our repository at a pinned commit, then the
# cargo-vendor source (docs/cargo-source.md), which vendors every crate of
# desktop/portal/Cargo.lock and pins the tree by a digest. Moving the commit:
# `os/tools/bst source track services/portal/portal.bst`.
#
# Licences: as rouge/compositor.bst's, every vendored crate's files under
# %{licensedir}/crates/NAME-VERSION/, with an index.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: kit/t340-portal
  ref: f377f97fb10b9074afd9fb9c1e55a404e3782a29
- kind: cargo-vendor
  manifest: desktop/portal/Cargo.toml
  ref: 5f501f5b9201bc9f3d6c5c0afedcbe93aa55f01d41761f6c3f213f5e2f9f796f

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

# The front end that calls it comes with the image (rouge/system.bst).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-portal
  userunitdir: '%{indep-libdir}/systemd/user'
  portaldir: '%{datadir}/xdg-desktop-portal'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  # rust-toolchain.toml names the toolchain rustup would fetch; the element
  # builds with freedesktop-sdk's Rust instead.
  - rm -f desktop/portal/rust-toolchain.toml
  - cargo build --release --frozen --offline --manifest-path desktop/portal/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path desktop/portal/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" desktop/portal/target/release/rouge-portal
  - install -Dm644 -t "%{install-root}%{userunitdir}" desktop/portal/units/rouge-portal.service
  - install -d "%{install-root}%{userunitdir}/graphical-session.target.wants"
  - ln -s ../rouge-portal.service "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-portal.service"
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/services" desktop/portal/units/org.freedesktop.impl.portal.desktop.rouge.service
  - install -Dm644 -t "%{install-root}%{portaldir}/portals" desktop/portal/units/rouge.portal
  - install -Dm644 -t "%{install-root}%{portaldir}" desktop/portal/units/rouge-portals.conf
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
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
    done < desktop/portal/Cargo.lock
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
