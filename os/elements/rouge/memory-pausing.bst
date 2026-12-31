# The memory guard's pausing (spec 32 section 2.2; task T1622): the word in the
# guard's start line, its two sockets and rights, the memory the desktop keeps,
# and systemd-oomd's later limits. Apart from rouge/memory-guard.bst, which
# every image has and which only watches: apps are paused only in an image that
# has the desktop, which asks what to end. TEST and dev images for now
# (os/files/product-absent), as the desktop is.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: memory-guard/pausing

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/memory-guard.bst

variables:
  strip-binaries: ''

config:
  # Laid out as /usr/lib/systemd is. One file of each folder by name: an
  # install that comes out empty fails the build.
  install-commands:
  - |
    set -eu
    to="%{install-root}%{indep-libdir}/systemd"
    mkdir -p "$to"
    cp -R system user oomd.conf.d "$to/"
    mkdir "$to/system/sysinit.target.wants"
    ln -s ../rouge-memory-small.service "$to/system/sysinit.target.wants/"
    for f in system/rouge-memory.socket system/rouge-memory-accounts.socket system/rouge-memory.service.d/60-rouge-pausing.conf \
             user/session.slice.d/60-rouge-memory.conf oomd.conf.d/60-rouge-memory.conf \
             system/user@.service.d/60-rouge-memory.conf system/rouge-session@.service.d/60-rouge-memory.conf \
             system/sysinit.target.wants/rouge-memory-small.service; do
      test -f "$to/$f" || { echo "not installed: $f"; exit 1; }
    done
