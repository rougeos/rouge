# Orca 51.2, the screen reader (task T2423, D478), and the unit that runs it,
# rouge-screen-reader.service, which nothing starts yet. What it may do and
# what it speaks through: os/docs/screen-reader.md.
#
# Our patches (os/patches/orca, with its NOTICE): no remote control over the
# bus and no code from the person's folder; a table's size asked again before
# it is said; a slider's own value text said once; it starts though another
# process is called orca; modifier and action keys are not echoed by default;
# a list's items are called available only when all of them are its children.
#
# Left out of what it installs: its own unit and its two desktop entries (one
# starts it at every sign-in), so that the unit of ours is the only way in;
# the manual, the help pages and MathCAT (mathematics).
#
# It speaks through speech-dispatcher's Python module, `speechd`, which it
# loads when it runs and does without when it is not there: then it says
# nothing, so the voice comes with it.
#
# LGPL-2.1-or-later.
kind: manual

sources:
- kind: git_repo
  url: gnome:orca.git
  track: '5*.*'
  ref: 51.2-0-g41ae4a5434841b5495bb695e2472029c8c2d19a5
- kind: local
  path: patches/orca
  directory: .rouge-patches
- kind: local
  path: files/reader
  directory: rouge

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:components/gettext.bst
- freedesktop-sdk.bst:components/gobject-introspection.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/sed.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/gtk3.bst
- freedesktop-sdk.bst:components/pygobject.bst
- freedesktop-sdk.bst:components/python3.bst
# pgrep, with which it looks for another of itself at its start.
- freedesktop-sdk.bst:components/procps.bst
- reader/at-spi2-core.bst
- reader/dasbus.bst
# The voice, and the Python module it speaks through.
- reader/speech-dispatcher.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-screen-reader/orca'

config:
  configure-commands:
  - |
    set -eu
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
    cp .rouge-patches/NOTICE NOTICE.rouge
    rm -r .rouge-patches
    # The help pages need a tool that the build does not have.
    sed -i -e "/^subdir('help')$/d" -e "/^subdir('docs')$/d" meson.build
    meson setup _build --buildtype=plain --prefix="%{prefix}" --libdir="%{libdir}" \
      --libexecdir="%{libexecdir}" --sysconfdir="%{sysconfdir}" -Dmathcat=false -Dspiel=false
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" meson install -C _build
  - |
    set -eu
    rm "%{install-root}%{indep-libdir}/systemd/user/orca.service"
    rm "%{install-root}%{datadir}/applications/orca.desktop"
    rm "%{install-root}%{sysconfdir}/xdg/autostart/orca-autostart.desktop"
    install -Dm644 rouge/rouge-screen-reader.service \
        "%{install-root}%{indep-libdir}/systemd/user/rouge-screen-reader.service"
    install -Dm644 COPYING "%{install-root}%{licensedir}/COPYING"
    install -Dm644 NOTICE.rouge "%{install-root}%{licensedir}/NOTICE"
