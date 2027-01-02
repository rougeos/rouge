# rouge-portal, the desktop's portal backend (desktop/portal, tasks T340 and
# T341): one program that runs as the signed-in person and answers, through
# the portal front end (rouge/xdg-desktop-portal.bst), what an app asks of
# the desktop. Today that is the settings portal (light or dark, the accent,
# the contrast, reduced motion, and the fonts and window buttons other
# toolkits take, D223) and the screen kept on while an app asks for it (D241,
# T1119), which it passes to the compositor by a protocol of ours: the two
# come from one commit. It reads ~/config/desktop/appearance.json, whose
# folder every account is given at sign-in (rouge/presets.bst).
#
# And rouge-portal-notices (T1832, desktop/portal/docs/notifications.md): the
# notifications of apps, which the desktop fetches at its socket. No .portal file
# lists it, so no app can reach it yet.
#
# And web links alone (T2055, D255): a sandboxed app's link opens the person's
# browser right after a press in that app, which the compositor is asked about.
#
# With it, rouge-gtk-style (T761, desktop/portal/docs/gtk-style.md): at the
# session's start it raises the text of GTK apps in the account's two style
# files, and leaves the compositor the switch by which it scales them. It runs
# again when the person changes how the system looks, for our colors in the
# apps built on libadwaita, which are off until they ask for them (T482). It
# writes the file of colors and fonts that Qt's and KDE's apps read (T2534).
# The folders it may write are made for each account by rouge/presets.bst.
# On as shipped; `off` in its unit's ExecStart= turns it off.
#
# TEST/dev image only (oci/test/stack.bst); os/files/product-absent keeps it
# out of every product image.
#
# What it installs, from desktop/portal/units/ at the same commit:
# - rouge-portal.service, a user unit, with the link that starts it with the
#   graphical session (os/docs/service.md, "The per-user unit"; no preset
#   line, as for every service's unit).
# - rouge-portal-gtk-style.service, the same way, and the .path that starts it
#   again.
# - rouge-portal-notices.service and .socket: the link starts the socket alone
#   with the session; the bus or the socket starts the service.
# - the session bus's files for the two names, each of which starts its unit
#   when it is called and not running.
# - rouge.portal, what the front end may ask of it: the pinned file, with the
#   line for web links added here (AppChooser). Only with the front end's patch
#   (rouge/xdg-desktop-portal-files.bst), which asks it for every link and takes
#   web links alone, may the interface be named.
#   And the line for file dialogs (FileChooser, T2950), only with a Files that
#   serves them: without one an app's Open shows nothing for 30 s. A product
#   image names it once T1701 is closed (os/tools/product-absent holds that).
#
# And, from os/files/services/portal/, the image's rouge-portals.conf, read
# because the session's XDG_CURRENT_DESKTOP is Rouge (spec 34): each portal is
# answered by this service or by rouge-secrets, whichever's .portal file lists
# it, and every other one by nobody, so an app that asks for one is told so at
# once (T1536).
#
# Sources: desktop/portal/ lives outside os/, which is all that os/tools/bst
# sees, so the element takes our repository at a pinned commit, then the
# cargo-vendor source (docs/cargo-source.md), which vendors every crate of
# desktop/portal/Cargo.lock and pins the tree by a digest. The crate's path
# dependencies outside it (os/peer, os/bus, kit/crates/core) come with the
# repository. The commit is the desktop's, moved with the others (os/docs/apps.md, "Moving the pin");
# os/tools/own-elements check holds them together.
#
# Licences: as rouge/compositor.bst's, every vendored crate's files under
# %{licensedir}/crates/NAME-VERSION/, with an index.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 042263a54c8894e7da759de6c8e6312349429cc7
- kind: cargo-vendor
  manifest: desktop/portal/Cargo.toml
  ref: c6319eb03690e1a034d7f97659631172d0ee482f242fe8afa27e86a3331d85a0
- kind: local
  path: files/services/portal/rouge-portals.conf
  directory: image
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/portal
  directory: license-texts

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
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" desktop/portal/target/release/rouge-portal desktop/portal/target/release/rouge-gtk-style desktop/portal/target/release/rouge-portal-notices
  - install -Dm644 -t "%{install-root}%{userunitdir}" desktop/portal/units/rouge-portal.service desktop/portal/units/rouge-portal-gtk-style.service desktop/portal/units/rouge-portal-gtk-style.path desktop/portal/units/rouge-portal-notices.service desktop/portal/units/rouge-portal-notices.socket
  - install -d "%{install-root}%{userunitdir}/graphical-session.target.wants"
  - ln -s ../rouge-portal.service "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-portal.service"
  - ln -s ../rouge-portal-gtk-style.service "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-portal-gtk-style.service"
  - ln -s ../rouge-portal-gtk-style.path "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-portal-gtk-style.path"
  - ln -s ../rouge-portal-notices.socket "%{install-root}%{userunitdir}/graphical-session.target.wants/rouge-portal-notices.socket"
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/services" desktop/portal/units/org.freedesktop.impl.portal.desktop.rouge.service desktop/portal/units/org.freedesktop.impl.portal.desktop.rouge-notices.service
  # The front end's patch is in this image, so the backend for web links is
  # named (T2055), and Files serves the file dialogs (T2950). The shell alone: no sed. The build fails when the pinned
  # line is another, so that this is read again.
  - |
    set -eu
    was='Interfaces=org.freedesktop.impl.portal.Settings;org.freedesktop.impl.portal.Inhibit;'
    n=0
    while IFS= read -r l || [ -n "$l" ]; do
      case "$l" in
        "$was") n=$((n + 1)); printf '%sorg.freedesktop.impl.portal.AppChooser;org.freedesktop.impl.portal.FileChooser;\n' "$l" ;;
        *) printf '%s\n' "$l" ;;
      esac
    done < desktop/portal/units/rouge.portal > rouge.portal
    [ "$n" = 1 ] || { echo "rouge.portal: the line of interfaces is not the one this element adds to"; exit 1; }
    install -Dm644 -t "%{install-root}%{portaldir}/portals" rouge.portal
  - install -Dm644 -t "%{install-root}%{portaldir}" image/rouge-portals.conf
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
  # A crate that is built and brings no license text is given one by its line
  # in files/license-texts/index.d/portal, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path desktop/portal/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw desktop/portal/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
