# TEST IMAGE ONLY: the TEST image's Flatpak ceiling (os/docs/flatpak-ceiling.md,
# task T277), read by our Flatpak's patch 0003 at
# /usr/share/rouge/flatpak/ceiling: the owner's rulings (D190, D196,
# D451), and the two questions that a person is asked at an app's first
# start (D443). The product image carries no ceiling yet: there, no app is
# granted anything. Its list is os/files/flatpak-ceiling/ceiling.
# And the list of the tests' own apps whose publisher this image confirms
# (task T1733; os/docs/apps-service.md, "About(id)"), read by rouge-apps: an
# app that nobody confirmed is a question at its first start. No product image
# may have it (os/files/product-absent).
# And the video player's grant: the socket of the system's decoder (T2628),
# which is in the TEST image only, so the grant is too. As Software's
# (rouge/flatpak-config.bst), but the override takes nothing away: the player
# opens the person's files. With the decoder, this moves there.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-flatpak

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
# What the checks below run.
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/sed.bst
# It writes the override, as it reads it.
- rouge/flatpak.bst

variables:
  strip-binaries: ''

config:
  build-commands:
  - |
    set -eu
    id=com.rougeos.Videos
    socket="$(sed -n 's/^filesystem //p' media-grant)"
    test "$socket" = xdg-run/rouge-media/decode:ro
    t="$(mktemp -d)"
    HOME="$t" FLATPAK_USER_DIR="$t/user" FLATPAK_SYSTEM_DIR="$t/system" FLATPAK_CONFIG_DIR="$t/etc" \
      flatpak override --user --filesystem="$socket" "$id"
    cp "$t/user/overrides/$id" override
    rm -rf "$t"
    # The socket and nothing else, given or taken.
    test "$(grep -c . override)" = 2
    grep -qx '\[Context\]' override
    test "$(sed -n 's/^filesystems=//p' override | tr ';' '\n' | grep .)" = "$socket"
    # The grants' folder is made at each boot (rouge-flatpak.conf), so the
    # grant is copied into it then, and the image's file wins at each start.
    printf '%s\n' "# The video player's grant and override (T2628)." \
      "r! /var/lib/rouge/flatpak/grants/$id" \
      "C /var/lib/rouge/flatpak/grants/$id 0644 root root - %{datadir}/rouge/flatpak/grants/$id" \
      "L+ /var/lib/flatpak/overrides/$id - - - - %{datadir}/rouge/flatpak/overrides/$id" > tmpfiles.conf

  install-commands:
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/flatpak" ceiling confirmed
  - install -Dm644 media-grant "%{install-root}%{datadir}/rouge/flatpak/grants/com.rougeos.Videos"
  - install -Dm644 override "%{install-root}%{datadir}/rouge/flatpak/overrides/com.rougeos.Videos"
  - install -Dm644 tmpfiles.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-flatpak-media.conf"
