# The framework's extension and the TEST app in one Flatpak repository, as
# built: not signed (signing is never part of a build), with no list of
# contents (`summary`) and no history (task T245; os/docs/app-delivery.md).
# os/tools/app-publish signs what it holds into a published repository. In
# no image; the tests DL1 to DL4 install from it (os/tests/integrity.py).
#
#   /repo        the repository (ostree, archive mode)
#   /refs.txt    each ref and its commit
#   /platform/usr/bin/flatpak-spawn    the stock Platform's own program with
#                which an app has Flatpak's portal start another; the image
#                does not have it, and the tests' stand-in for the Platform
#                needs it (T1017)
#
# Written by the image's own Flatpak. The commits' time is fixed, so that the
# same files give the same commits; publishing commits them again with the
# time of the publication.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- rouge/flatpak.bst
# The loaders with which gdk-pixbuf reads an SVG: Flatpak's export checks each
# app's icon (kit-react package writes one, an SVG). The image has them too.
- freedesktop-sdk.bst:components/glycin.bst
- freedesktop-sdk.bst:components/flatpak-xdg-utils.bst
- filename: delivery/framework.bst
  config:
    location: /delivery/framework
- filename: delivery/test-app.bst
  config:
    location: /delivery/apps/sample

variables:
  strip-binaries: ''

config:
  build-commands:
  - |
    set -eu
    export HOME=$PWD/home
    mkdir -p "$HOME"
    # A stand-in for bwrap, first in PATH for the export alone. It replaces
    # the sandbox in which gdk-pixbuf's loader (glycin) reads an SVG, for the
    # check of our own apps' icons. That sandbox cannot start inside the
    # build's, and the loader fails on bwrap's words for it here ("setting up
    # uid map: Operation not permitted"); told in words that it knows, it
    # reads the icon inside the build's sandbox. The install commands check
    # that it is in nothing that leaves this build.
    mkdir bin
    printf '#!/bin/sh\necho "bwrap: No permissions to create a new namespace" >&2\nexit 1\n' > bin/bwrap
    chmod 755 bin/bwrap
    for d in /delivery/framework /delivery/apps/*; do
      # The icon check's own sandbox cannot start inside the build's.
      # --files: a runtime's are looked for in usr/ otherwise.
      PATH="$PWD/bin:$PATH" flatpak build-export --disable-sandbox --no-update-summary --arch=%{arch} --files=files \
        --timestamp=2011-11-11T11:11:11Z --subject="as built" repo "$d" "$(cat "$d/branch")"
    done
    for r in $(ostree --repo=repo refs); do
      case "$r" in app/*|runtime/*) echo "$r $(ostree --repo=repo rev-parse "$r")" ;; esac
    done | sort | tee refs.txt
    ostree --repo=repo fsck

  install-commands:
  - |
    set -eu
    install -d "%{install-root}"
    cp -R repo "%{install-root}/repo"
    rm -rf "%{install-root}/repo/tmp" "%{install-root}/repo/.lock"
    install -d "%{install-root}/repo/tmp"
    install -Dm644 refs.txt "%{install-root}/refs.txt"
    install -Dm755 %{bindir}/flatpak-spawn "%{install-root}/platform/usr/bin/flatpak-spawn"
    # Only these three, and no bwrap in any of its commits.
    test "$(ls -A "%{install-root}" | sort | tr '\n' ' ')" = "platform refs.txt repo "
    while read -r ref commit; do
      ostree --repo=repo ls -R "$commit" > listing
      test -s listing
      if grep -E '/bwrap( |$)' listing; then echo "$ref holds a bwrap"; exit 1; fi
    done < refs.txt
