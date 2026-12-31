# The framework's extension, the TEST app and Software in one Flatpak repository, as
# built: not signed (signing is never part of a build), with no list of
# contents (`summary`) and no history (task T245; os/docs/app-delivery.md).
# os/tools/app-publish signs what it holds into a published repository. In
# no image; the tests DL1 to DL5 install from it (os/tests/integrity.py).
#
#   /repo        the repository (ostree, archive mode)
#   /refs.txt    each ref and its commit
#   /tests       a repository of its own for what only a test installs: Files
#                under a trial's id (DL5). app-publish is never given it but by
#                the test
#   /platform/usr/bin/flatpak-spawn    the stock Platform's own program with
#                which an app has Flatpak's portal start another; the image
#                does not have it, and the tests' stand-in for the Platform
#                needs it (T1017)
#
# Written by the image's own Flatpak. The commits' time is `app-date`
# (include/delivery.yml), so that the same files give the same commits and the
# step at sign-in can tell which of two copies is newer; publishing commits
# them again with the time of the publication.
# License texts: none. It enters no image (a test of the delivery).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/grep.bst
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
- filename: delivery/app-store.bst
  config:
    location: /delivery/apps/store
- filename: delivery/files-trial.bst
  config:
    location: /delivery/tests/files-trial

(@):
- include/delivery.yml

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
    export_to() { # export_to REPOSITORY FOLDER
      # The icon check's own sandbox cannot start inside the build's.
      # --files: a runtime's are looked for in usr/ otherwise.
      PATH="$PWD/bin:$PATH" flatpak build-export --disable-sandbox --no-update-summary --arch=%{arch} --files=files \
        --timestamp=%{app-date} --subject="as built" "$1" "$2" "$(cat "$2/branch")"
    }
    for d in /delivery/framework /delivery/apps/*; do export_to repo "$d"; done
    for d in /delivery/tests/*; do export_to tests "$d"; done
    for r in $(ostree --repo=repo refs); do
      case "$r" in app/*|runtime/*) echo "$r $(ostree --repo=repo rev-parse "$r")" ;; esac
    done | sort | tee refs.txt
    ostree --repo=repo fsck
    ostree --repo=tests fsck

  install-commands:
  - |
    set -eu
    install -d "%{install-root}"
    for r in repo tests; do
      cp -R $r "%{install-root}/$r"
      rm -rf "%{install-root}/$r/tmp" "%{install-root}/$r/.lock"
      install -d "%{install-root}/$r/tmp"
    done
    install -Dm644 refs.txt "%{install-root}/refs.txt"
    install -Dm755 %{bindir}/flatpak-spawn "%{install-root}/platform/usr/bin/flatpak-spawn"
    # Only these four, the trial in its own repository alone, and no bwrap in
    # any commit.
    test "$(ls -A "%{install-root}" | sort | tr '\n' ' ')" = "platform refs.txt repo tests "
    command -v grep > /dev/null || { echo "no grep: the checks below would pass by themselves"; exit 1; }
    if grep -F org.example. refs.txt; then echo "a trial is in what would be published"; exit 1; fi
    # Nor the web engine while it is a ready-made Chromium, nor its TEST app
    # (T1662: delivery/web-test-repo.bst is theirs).
    if grep -F -e com.rougeos.Platform.Web -e com.rougeos.TestWeb refs.txt; then
      echo "the web engine for tests is in what would be published"; exit 1
    fi
    for r in repo tests; do
      for ref in $(ostree --repo=$r refs); do
        ostree --repo=$r ls -R "$ref" > listing
        test -s listing
        if grep -E '/bwrap( |$)' listing; then echo "$ref holds a bwrap"; exit 1; fi
      done
    done
