# The framework's helper for system values, kit-system (desktop/system, kit
# T570, D228; this element, T571): the battery and power from the power
# service on the system bus, and the sound output through the sound
# server's own tools. With it, from the same workspace and the same build,
# kit-artwork (kit T677, T882): the picture of the song that plays, and
# rouge-menus (kit T741; T2454): the desktop's reader of the apps' menus. TEST
# and dev images only, with the framework: os/files/product-absent names this
# element.
#
#   /usr/lib/rouge/kit/kit-system          beside the native module, in the folder the
#                                          launcher's KIT_ADDON names, where the package
#                                          @rouge-kit/system looks for it; root's, 0755
#   /usr/lib/rouge/kit/kit-artwork         beside it; root's, 0755
#   /usr/lib/rouge/kit/rouge-menus         beside it; root's, 0755
#   /usr/share/licenses/rouge-kit-system/  our LICENSE, and each compiled crate's licence
#                                          files with an index
#
# What kit-system is at run time (desktop/system/README.md): a child of an app on a
# pipe, started at the app's first watch of a value and ended when the app
# closes its input. It holds no privilege (no setuid, no file
# capabilities), listens on no socket and takes no bus name: it reads the
# system bus as the app's user (UPower, rouge/system.bst), and for sound
# starts /usr/bin/pw-dump --monitor and /usr/bin/wpctl, both in the image
# with PipeWire and WirePlumber, by their path and never through a shell; and
# /usr/bin/pw-record, on what the default output plays, only while a piece
# asks for the sound's levels (T1614). So
# it is not a service under agents/outside-reviews.md, unless it one day
# gains a socket or a bus name.
#
# All three programs link glibc and the compiler's runtime (libgcc_s, as the
# native module does) and no other library: no libdbus, nothing of
# PipeWire's, nothing of curl's. G9 holds kit-system to that and G14
# kit-artwork. kit-artwork alone loads one more, by its name and only for a
# picture at a web address (T677): libcurl.so.4, in a child of itself that it
# confines. Nothing in the build shows that, so this element names what
# provides it as a runtime dependency: curl.bst, and ca-certificates.bst,
# whose bundle the child reads before it is confined (it takes the first of
# /etc/ssl/certs/ca-certificates.crt, /etc/pki/tls/certs/ca-bundle.crt and
# /etc/ssl/cert.pem, so an authority added to the computer counts). Without
# either there is no web picture, and nothing says why. That is also why
# kit-artwork reaches the network: DNS through systemd-resolved on the system
# bus, the kernel's routes over netlink, and port 443.
#
# kit-artwork is one: a socket of the person's service manager starts it, and
# what it reads is chosen by the players. This element only builds it. Its
# socket, its unit and its threat list are the service rouge-now-playing's
# (services/now-playing/now-playing.bst, os/services/now-playing/README.md),
# a change to it goes to both outside readers, and G14 checks it.
#
# rouge-menus takes the name com.rougeos.Menus on the person's own bus, so a
# change to it goes to both outside readers too (desktop/system/README.md, "The menus
# program"). It has no unit, no socket and no file for the bus: the desktop's
# program starts it as its child, for the first window that has menus.
#
# Built from our repository at the commit kit/node-host.bst is pinned to
# (a build step refuses another: the package that starts it and the helper
# speak one protocol), then the cargo-vendor source (docs/cargo-source.md),
# which vendors every crate of desktop/system/Cargo.lock at fetch time and pins
# the tree by a digest. desktop/system is a Cargo workspace of its own, with its
# own lock: none of its crates enters kit's workspace, the renderer's build
# or the compositor's. The helper is four packages of ours: kit-system, and
# three that it links, the library half of kit-artwork (what a song is, and
# what a request for its picture says), rouge-who (os/who: who uses a disk) and
# rouge-bus (os/bus: what is read from the session's bus is measured first).
# The programs kit-artwork and rouge-menus are
# compiled from no crate that the helper is not; the licence step reads all three. The lock names 81 crates besides ours; Cargo
# resolves a lock for every platform, so all 81 are vendored, and 58 are
# compiled on Linux, the same on x86_64 and aarch64. Moving the commit: with the others built
# from our repository, `os/tools/bst source track kit/system.bst`, then the git_repo
# ref set back to the pin (os/docs/apps.md, "Moving the pin").
#
# Licences: the list of record is desktop/system/README.md's table of the 58
# compiled crates, which the framework's coordinator keeps with the lock.
# The build fails if the crates compiled here (cargo tree, for the three programs
# and this platform) are not exactly that table's, if the packages of our own
# among them are not kit-system, kit-artwork, rouge-bus, rouge-menus and rouge-who alone, if the vendored
# folders are not exactly the lock's packages, if a compiled crate has neither
# a licence file nor a licence field, or if its licence is MPL or GPL-family with no
# permissive choice. Of the 23 crates vendored but never compiled, r-efi
# offers LGPL-2.1-or-later beside MIT and Apache-2.0; nothing of it is built
# or installed.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 466f14c7602ce0f1650c0a789d99143ee561f29c
- kind: cargo-vendor
  manifest: desktop/system/Cargo.toml
  ref: 8cf70dee7f7dd69cccc4c13f8f14c8a45a88b33bc8b18797496f7e105ae29b7b

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
# For its source-commit: the helper and the package that starts it must come
# from one commit.
- kit/node-host.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

# Loaded and read by name at run time (above). Both are in the image through
# rouge/flatpak.bst too, which is not to be relied on.
runtime-depends:
- freedesktop-sdk.bst:components/ca-certificates.bst
- freedesktop-sdk.bst:components/curl.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  licensedir: '%{datadir}/licenses/rouge-kit-system'

environment:
  MAXJOBS: '%{max-jobs}'
  CARGO_HOME: '%{build-root}/.cargo-home'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "kit/system.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "helper and module both at commit $h"
  # rust-toolchain.toml names the toolchain rustup would fetch; the element
  # builds with freedesktop-sdk's Rust. The stand-ins (fake-*) are for kit's
  # checks only and are not built.
  - |
    cd desktop/system
    rm -f rust-toolchain.toml
    echo "$(rustc --version); $(cargo --version)"
    cargo build --release --frozen --offline -p kit-system -p kit-artwork -p rouge-menus --jobs "${MAXJOBS}"

  install-commands:
  - install -Dm755 -t "%{install-root}%{kitdir}" desktop/system/target/release/kit-system desktop/system/target/release/kit-artwork desktop/system/target/release/rouge-menus
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  # Licences (as kit/node-host.bst's step, on the crates compiled), held to
  # the README's list of record. The build sandbox has no sed or grep: plain
  # shell.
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
    done < desktop/system/Cargo.lock
    have=$(( $(ls "$v" | wc -l) ))
    [ "$have" -eq "$want" ] || { echo "licences: $have vendored folders, $want packages in the lock file"; exit 1; }
    # The list of record: the README's table after "These 58 are built",
    # up to the next paragraph ("These 23 are in the lock ...").
    listed=" "; nl=0; inside=no
    while IFS= read -r line; do
      case "$line" in
        'These 58 are built'*) inside=yes; continue ;;
        'These 23 are'*) inside=no ;;
      esac
      [ "$inside" = yes ] || continue
      case "$line" in
        '| `'*)
          rest=${line#| \`}; n=${rest%%\`*}
          rest=${rest#*| }; ver=${rest%% |*}
          listed="$listed$n-$ver "; nl=$((nl + 1)) ;;
      esac
    done < desktop/system/README.md
    [ "$nl" -eq 58 ] || { echo "licences: desktop/system/README.md lists $nl compiled crates, 58 expected"; exit 1; }
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    (cd desktop/system && cargo tree --frozen --offline -p kit-system -p kit-artwork -p rouge-menus -e normal,build \
       --prefix none --format '{p}|{l}') > compiled.raw
    sort -u compiled.raw > compiled.txt
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0; ours=" "
    while IFS='|' read -r p lic; do
      # The line between two programs' trees.
      [ -n "$p" ] || continue
      lic=${lic% (\*)}
      set -- $p
      c="$1-${2#v}"
      [ ! -e "$out/$c" ] || continue
      d="$v/$c"
      if [ ! -d "$d" ]; then
        # Ours, a path package: the repository's LICENSE. cargo tree can
        # print one twice, the second time with (*).
        case "$p" in *"(/"*) case "$ours" in *" $1 "*) ;; *) ours="$ours$1 " ;; esac; continue ;; esac
        echo "licences: $c is compiled but not vendored"; exit 1
      fi
      case "$listed" in *" $c "*) ;; *) echo "licences: $c is compiled but not in desktop/system/README.md's list"; exit 1 ;; esac
      case "$lic" in
        *MPL*|*GPL*|*EUPL*|*EPL-*|*CDDL*|*OSL-*)
          case "$lic" in
            *MIT*|*Apache-2.0*) ;;
            *) echo "licences: $c is compiled in and its licence is $lic, with no permissive alternative"; exit 1 ;;
          esac ;;
      esac
      files=""
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      [ -n "$lic$files" ] || { echo "licences: $c has neither a licence file nor a licence field"; exit 1; }
      mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done < compiled.txt
    # In compiled.txt's order, by name.
    [ "$ours" = " kit-artwork kit-system rouge-bus rouge-menus rouge-who " ] || { echo "licences: packages of our own compiled:$ours, kit-artwork, kit-system, rouge-bus, rouge-menus and rouge-who expected"; exit 1; }
    [ "$n" -eq "$nl" ] || { echo "licences: $n crates compiled, $nl in desktop/system/README.md's list"; exit 1; }
    echo "licences: $have vendored crates ($want in the lock file); $n compiled crates, as the README lists, with their licence files"
