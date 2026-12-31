# rouge-now-playing (os/services/now-playing/README.md, task T882): the
# socket and the unit by which the menu bar gets the picture of the song that
# plays. It runs as the signed-in person, in their own service manager, so it
# has no user and no system unit.
#
#   /usr/lib/systemd/user/rouge-now-playing-artwork.socket     listens from the person's
#                                                              sign-in (default.target.wants)
#   /usr/lib/systemd/user/rouge-now-playing-artwork@.service   one run for one picture
#
# The program is the framework's, and kit/system.bst builds it: one build for
# it and the helper that asks it. It has the pictures decoded by
# rouge/picture-helper.bst.
#
# TEST and dev images only, with the framework: os/files/product-absent names
# this element. The image test is G14.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: services/now-playing/units

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- kit/system.bst
- rouge/picture-helper.bst

variables:
  unit: rouge-now-playing-artwork
  userunitdir: '%{indep-libdir}/systemd/user'
  strip-binaries: ''

config:
  install-commands:
  - install -Dm644 -t "%{install-root}%{userunitdir}" "%{unit}.socket" "%{unit}@.service"
  # The socket is on from the start; a run starts at each connection.
  - install -d "%{install-root}%{userunitdir}/default.target.wants"
  - ln -s "../%{unit}.socket" "%{install-root}%{userunitdir}/default.target.wants/%{unit}.socket"
  # What the unit starts, and what that starts, are where they are named.
  - |
    for p in /usr/lib/rouge/kit/kit-artwork /usr/libexec/rouge/picture-helper; do
      [ -x "$p" ] || { echo "no $p in the image"; exit 1; }
    done
