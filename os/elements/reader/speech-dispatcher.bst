# speech-dispatcher 0.12.1: what a program asks to have a line spoken (task
# T2423, D478). freedesktop-sdk has none. It runs as the person who speaks, by
# its socket unit in that person's manager (os/files/reader), with settings of
# ours that are in the image.
#
# Built with one voice module (eSpeak NG) and one way out, the PulseAudio
# protocol, which the image's sound server answers (pipewire-pulse). Its own
# PipeWire output is new in 0.12 and ends the process where the server fails it.
# Python's `speechd` module is built: the screen reader speaks through it.
#
# Licences: the server GPL-2.0-or-later, the C library and the Python module
# LGPL-2.1-or-later; the eSpeak NG module links eSpeak NG and is GPL-3.0-or-later
# as a whole.
# TEST/dev image only for now (os/files/product-absent).
kind: manual

sources:
- kind: git_repo
  url: github:brailcom/speechd.git
  track: '0.12.*'
  ref: 0.12.1-0-g6781ff1709eca1c3d7f748e5361a6aa157dd5f18
# A line was not ended, and none after it spoken (os/docs/upstream.md).
- kind: local
  path: patches/speech-dispatcher
  directory: .rouge-patches
- kind: local
  path: files/reader
  directory: rouge

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-autotools.bst
- freedesktop-sdk.bst:components/gettext.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/libpulse.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/sndfile.bst
- freedesktop-sdk.bst:components/systemd.bst
- reader/dotconf.bst
- reader/espeak-ng.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/libpulse.bst
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/sndfile.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- reader/dotconf.bst
- reader/espeak-ng.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-reader/speech-dispatcher'
  confdir: '%{datadir}/rouge/reader'
  userunitdir: '%{indep-libdir}/systemd/user'

config:
  # sysconfdir: where the server looks when it is given no folder, so that a
  # server that a client starts by itself reads ours too, which forbids that.
  # The user unit folder is what turns on socket activation.
  configure-commands:
  - |
    set -eu
    for p in .rouge-patches/*.patch; do patch -p1 --fuzz=0 --no-backup-if-mismatch < "$p"; done
    touch git.mk ABOUT-NLS
    autoreconf -fi
    ./configure --prefix="%{prefix}" --libdir="%{libdir}" --libexecdir="%{libexecdir}" \
      --sysconfdir="%{confdir}" --localstatedir="%{localstatedir}" \
      --disable-static --disable-doc --disable-ltdl \
      --enable-python \
      --with-espeak-ng --without-espeak --without-flite --without-ibmtts --without-voxin \
      --without-ivona --without-pico --without-baratinoo --without-kali \
      --with-pulse --without-alsa --without-libao --without-pipewire --without-oss --without-nas \
      --with-systemdsystemunitdir=no --with-systemduserunitdir="%{userunitdir}"
  build-commands:
  - make -j "${MAXJOBS}"
  install-commands:
  - make DESTDIR="%{install-root}" install
  - find "%{install-root}" -name '*.la' -delete
  # No voice but eSpeak NG's. Upstream builds these others whatever it is told:
  # a recorded error, clients of Festival and of Open JTalk, a name for MBROLA, and one that runs
  # a command of its settings.
  - |
    set -eu
    m="%{install-root}%{libexecdir}/speech-dispatcher-modules"
    rm "$m/sd_dummy" "$m/sd_generic" "$m/sd_cicero" "$m/sd_festival" "$m/sd_openjtalk" "$m/sd_espeak-ng-mbrola"
    [ -x "$m/sd_espeak-ng" ]
    [ "$(ls "$m")" = sd_espeak-ng ]
  # Upstream's settings and units, its settings tool (spd-conf) and that tool's
  # Python package: ours are below.
  - |
    set -eu
    rm -r "%{install-root}%{confdir}/speech-dispatcher"
    rm -r "%{install-root}%{userunitdir}"
    rm "%{install-root}%{bindir}/spd-conf"
    rm -r "%{install-root}%{prefix}"/lib/python3*/site-packages/speechd_config
    rm -rf "%{install-root}%{datadir}/applications" "%{install-root}%{datadir}/sounds" "%{install-root}%{datadir}/doc"
    rm -rf "%{install-root}%{infodir}" "%{install-root}%{mandir}"
  - install -Dm644 -t "%{install-root}%{userunitdir}" rouge/speech-dispatcher.socket rouge/speech-dispatcher.service
  - install -Dm644 -t "%{install-root}%{confdir}" rouge/pulse-client.conf
  - install -Dm644 -t "%{install-root}%{confdir}/speech-dispatcher" rouge/speech-dispatcher/speechd.conf
  - install -Dm644 -t "%{install-root}%{confdir}/speech-dispatcher/modules" rouge/speech-dispatcher/modules/espeak-ng.conf
  - |
    install -Dm644 -t "%{install-root}%{licensedir}" COPYING.GPL-2 COPYING.GPL-3 COPYING.LGPL
  # What says which licence our patch is under.
  - install -Dm644 .rouge-patches/NOTICE "%{install-root}%{licensedir}/NOTICE.rouge"
