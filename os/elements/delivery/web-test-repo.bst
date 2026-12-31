# The web engine's extension and the TEST app with a web view in a Flatpak
# repository of their own, not signed (T1662). Apart from delivery/repo.bst, so
# that the repository that would be published never holds them, and so that an
# ordinary base run neither builds nor carries them
# (.github/workflows/web-engine.yml). In no image.
#
#   /web             the repository (ostree, archive mode)
#   /web-refs.txt    each ref and its commit
#   /platform/usr/   the Platform's libraries that the engine links, for the
#                    tests' stand-in for the Platform, which is made from the
#                    image's own libraries and lacks some
# The TEST app also has the framework's check that pages are shut in, at
# /app/bin/walls (DL7).
# License texts: none. It enters no image (a test of the delivery).
kind: manual

build-depends:
- freedesktop-sdk.bst:platform.bst
- rouge/flatpak.bst
- freedesktop-sdk.bst:components/glycin.bst
- filename: delivery/web-engine.bst
  config:
    location: /delivery/web-engine
- filename: delivery/web-test-app.bst
  config:
    location: /delivery/web-app

variables:
  strip-binaries: ''

config:
  build-commands:
  - |
    set -eu
    export HOME=$PWD/home
    mkdir -p "$HOME"
    # As delivery/repo.bst, which says why: a stand-in for bwrap, for the
    # export's check of the icon alone.
    mkdir bin
    printf '#!/bin/sh\necho "bwrap: No permissions to create a new namespace" >&2\nexit 1\n' > bin/bwrap
    chmod 755 bin/bwrap
    # The framework's check of shut-in pages goes with the TEST app's files:
    # nothing in an app's data can be run.
    cp -a /delivery/web-app web-app
    install -Dm755 /delivery/web-engine/checks/walls web-app/files/bin/walls
    for d in /delivery/web-engine "$PWD/web-app"; do
      PATH="$PWD/bin:$PATH" flatpak build-export --disable-sandbox --no-update-summary --arch=%{arch} --files=files \
        --timestamp=2011-11-11T11:11:11Z --subject="as built" web "$d" "$(cat "$d/branch")"
    done
    for r in $(ostree --repo=web refs); do
      case "$r" in app/*|runtime/*) echo "$r $(ostree --repo=web rev-parse "$r")" ;; esac
    done | sort | tee web-refs.txt
    ostree --repo=web fsck

  install-commands:
  - |
    set -eu
    install -d "%{install-root}"
    cp -R web "%{install-root}/web"
    rm -rf "%{install-root}/web/tmp" "%{install-root}/web/.lock"
    install -d "%{install-root}/web/tmp"
    install -Dm644 web-refs.txt "%{install-root}/web-refs.txt"
  - |
    set -eu
    for ld in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do [ -e "$ld" ] && break; done
    e=/delivery/web-engine/files
    # At the path below /usr, whichever of its names the loader said.
    take() {
      to="%{install-root}/platform$(readlink -f "$(dirname "$1")")/$(basename "$1")"
      [ -e "$to" ] || install -Dm755 "$(readlink -f "$1")" "$to"
    }
    # The engine's folder has its build's name; the helper's programs and
    # libraries are in it.
    for b in "$e"/*/kit-web-engine "$e"/*/libcef.so "$e"/*/zypak/* /delivery/web-engine/checks/walls; do
      "$ld" --list "$b" > linked
      while read -r n _ at _; do
        # The loader stays the image's. Everything else is here, libc's own
        # parts too (libdl.so.2): the stand-in Platform holds only what the
        # programs it was made for load, and what it has stays.
        # A line that is an address alone is the kernel's vdso too, listed
        # without a name (seen on the arm64 runner).
        case "$n" in *ld-linux*|linux-vdso*|"("0x*) continue ;; esac
        case "$at" in "$e"/*) continue ;; /*) take "$at" ;; *) echo "$b needs $n: $at"; exit 1 ;; esac
      done < linked
    done
    # NSS loads its modules by name.
    for f in %{libdir}/libsoftokn3.so %{libdir}/libfreebl3.so %{libdir}/libfreeblpriv3.so %{libdir}/libnssckbi.so; do
      [ ! -e "$f" ] || take "$f"
    done
    du -sb "%{install-root}/platform"
