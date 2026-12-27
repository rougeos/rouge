# Our own Wayland compositor, rouge-compositor (desktop/compositor, task
# T236; this element, T240). Carried by the TEST/dev image only
# (oci/test/stack.bst, and test/session.bst depends on it); the session
# (spec 34) runs this one by default (T301), and anvil only when
# `rouge-session start USER --compositor anvil` asks for it, for that user's
# session. The lint job checks that no product image has
# /usr/libexec/rouge-compositor.
#
# The pin (e1bc2480) is the commit the desktop's elements are pinned
# to too (kit/node-host.bst, launcher, play, painter), so that the painter
# and the compositor speak the same protocol. Over the fullscreen work of
# 54089050 (T263, T120: maximize and restore, fullscreen, and one way out
# of it that no client can undo: a press with Control and the logo key
# held) it brings: a window that stops answering darkened with a spinner,
# a new window placed at once and fitted when it is too big (T120, D202);
# the outside readings' lesser findings (T303); the first click on an
# inactive window reaching its app (T275, D213); and a shadow under every
# window (T329); our cursor set under the pointer, drawn by the painter
# (T312, D83); a display scale per output, set at run time, with its
# follow-ups (T292, T352, D208); and the session reported ready only once
# the shell's processes are in, where a piece that reserves space (its
# piece file says `reserves = yes`, as the strip's does: kit/play.bst) is
# in only once its exclusive zone counts in the layout, so that the first
# windows are placed above the strip, and a window placed before that zone
# came is placed again when it does (T351, T361); a finger's scrolling
# distance taken as sent (T369); touchpad settings, a tap a click (T370); and a
# program's cursor sent as pixels of our theme drawn as our vector cursor,
# from the theme named by --cursor-theme (the session's leader names
# /usr/share/icons/rouge), its hot spot following its buffer (T106, T382). At
# start the compositor reads
# /usr/share/rouge/shell.d/ and /etc/rouge/shell.d/ (a missing folder
# starts no piece; T253). It also installs our cursors as an Xcursor
# theme, the default one, named in the session's environment
# (/usr/share/icons/rouge, icons/default/index.theme and
# /usr/lib/environment.d/60-rouge-cursor.conf; T106, D218). It draws the
# wallpaper itself, with no program for it (T810), and a window's chrome,
# tinted by the wallpaper's color (T816, D238). At Command-Space it shows the
# launcher's panel, which the desktop's program keeps ready (T972,
# kit/launcher.bst); while an app started from the shell opens, no window has
# the keyboard (T455). It offers
# every app xdg-session-management, and keeps where each named window was in
# windows.json in a folder of its own in the person's state folder, which it
# makes itself (no unit sets StateDirectory for it; T426, G19). Its
# Cargo.lock vendors the same crates as 54089050's, with Smithay seven
# commits on (ffdc374; T796, T683), and zbus with what it needs, for what the
# login service says and is told (T426, T1552). One crate of ours comes by path from
# outside its folder: the glide after a flick (desktop/touchpad/glide, T755).
#
# Sources: desktop/compositor/ lives outside os/, which is all that
# os/tools/bst sees, so the element takes our repository at a pinned commit
# of main, then the cargo-vendor source (docs/cargo-source.md), which
# vendors every crate of desktop/compositor/Cargo.lock at fetch time and
# pins the tree by a digest. Smithay is a git dependency of that lock file,
# at the commit that include/graphics-test-sources.yml pins for anvil
# (ffdc374): the two pins must move together. Moving the commit:
# `os/tools/bst source track rouge/compositor.bst`. No patch of Smithay.
#
# Licences: every vendored crate's licence files are installed under
# %{licensedir}/crates/NAME-VERSION/, with an index (crate, the licence
# field of its Cargo.toml, the files). The build fails if the vendored
# folders are not exactly the lock file's packages (all but our own), or
# if a crate has neither a licence file nor a licence field. It is a
# superset of what the binary links: cargo vendor takes every platform's
# crates and the dev-dependencies too.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 0f3579fca04604ec308af449a1cd41971a9cf639
- kind: cargo-vendor
  manifest: desktop/compositor/Cargo.toml
  ref: dd85e27a63654478a46a77ecf6780bfb9fa50cfab813066d7053a2b110d3be7a

# As test/anvil.bst, without its patch tool.
build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/pkg-config.bst
# libgbm to link against; at run time Mesa's own libgbm is found first
# (freedesktop-sdk's vm/mesa-default.bst) and loads the card's GBM backend.
- freedesktop-sdk.bst:components/dummy-gbm.bst

# What it links against. EGL (libEGL.so.1, glvnd) is loaded at run time;
# it comes with the image's Mesa (rouge/system.bst).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/libdrm.bst
- freedesktop-sdk.bst:components/libinput.bst
- freedesktop-sdk.bst:components/libseat.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/pixman.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/wayland.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-compositor'

config:
  build-commands:
  # rust-toolchain.toml names the toolchain rustup would fetch; the element
  # builds with freedesktop-sdk's Rust instead.
  - rm -f desktop/compositor/rust-toolchain.toml
  - cargo build --release --frozen --offline --manifest-path desktop/compositor/Cargo.toml --bin rouge-compositor --jobs "${MAXJOBS}"
  install-commands:
  # Run by everyone and read by root alone: it holds the lock (T1516), and a
  # program that cannot be read leaves no memory of its own in a core file.
  - install -Dm711 desktop/compositor/target/release/rouge-compositor "%{install-root}%{libexecdir}/rouge-compositor"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  # Our cursors as an Xcursor theme (T106, D218), from the same commit: for
  # programs that send their cursor as pixels (X11 programs, older
  # toolkits). The default theme names it, and the session's environment
  # (environment.d, read by the user manager's generator) gives its name
  # and size to the toolkits that read them. cp -R keeps the theme's links
  # (its older names) as links.
  - |
    set -eu
    icons="%{install-root}%{datadir}/icons"
    mkdir -p "$icons/default" "%{install-root}%{prefix}/lib/environment.d"
    cp -R desktop/cursor-theme/rouge "$icons/rouge"
    printf '[Icon Theme]\nInherits=rouge\n' > "$icons/default/index.theme"
    printf 'XCURSOR_THEME=rouge\nXCURSOR_SIZE=24\n' > "%{install-root}%{prefix}/lib/environment.d/60-rouge-cursor.conf"
    test -f "$icons/rouge/index.theme" && test -e "$icons/rouge/cursors/default"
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
    done < desktop/compositor/Cargo.lock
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
      mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done
    # The build sandbox has coreutils but no sed or grep: plain shell above.
    echo "licences: $have vendored crates, $want packages of the lock file besides ours, $n folders"
    # What is inside the compositor and brings no license text (T1738): by os/files/license-texts,
    # read from the same commit as the lock file. It stops the build when a text is missing.
    cargo tree --frozen --offline --manifest-path desktop/compositor/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash os/files/license-texts/collect . compiled.raw desktop/compositor/Cargo.lock "$v" "%{install-root}%{licensedir}"
