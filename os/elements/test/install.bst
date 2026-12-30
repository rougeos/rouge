# TEST/dev IMAGE ONLY (task T214, os/docs/install.md): rouge-install, the
# command that installs this image onto a disk, wiping it whole, from the
# image started from a USB stick. It asks for the disk's name typed back and
# refuses the disk the system runs from. And the stick's mode (task T1561):
# started with rouge.installer=1, only what installer/may-run names runs, and
# the installer's service answers the screens. The product image does not
# carry any of it yet; the lint job checks.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-install

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

depends:
# The user and the screens that rouge-stick.target wants.
- services/setup/setup.bst
# The voice on the stick (task T2650): the voice's server and its settings, and the settings of the screen's
# session manager.
- reader/speech-dispatcher.bst
- rouge/session.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 rouge-install "%{install-root}%{bindir}/rouge-install"
  # The computer's start-up keys (task T2361); the engine does not call it yet.
  - install -Dm755 rouge-enroll "%{install-root}%{bindir}/rouge-enroll"
  - install -Dm755 installer/rouge-installer "%{install-root}%{libexecdir}/rouge/installer/rouge-installer"
  - install -Dm755 installer/rouge-setup-screen-failed "%{install-root}%{libexecdir}/rouge/installer/rouge-setup-screen-failed"
  - install -Dm644 installer/com.rougeos.Installer.varlink "%{install-root}%{datadir}/rouge/installer/com.rougeos.Installer.varlink"
  - install -Dm755 installer/rouge-stick-generator "%{install-root}%{indep-libdir}/systemd/system-generators/rouge-stick-generator"
  - install -Dm755 installer/rouge-stick-mask "%{install-root}%{libexecdir}/rouge/installer/rouge-stick-mask"
  - install -Dm644 installer/may-run "%{install-root}%{indep-libdir}/rouge/installer/may-run"
  - install -Dm644 installer/follow "%{install-root}%{indep-libdir}/rouge/installer/follow"
  - install -Dm644 installer/smallest-disk "%{install-root}%{indep-libdir}/rouge/installer/smallest-disk"
  - install -Dm644 -t "%{install-root}%{unitdir}" installer/rouge-stick.target installer/rouge-installer.socket installer/rouge-installer.service installer/rouge-installer-test.service installer/rouge-setup-screen-failed.service
  # Sound and voice on the stick (task T2650).
  - install -Dm644 -t "%{install-root}%{unitdir}" installer/rouge-voice.socket installer/rouge-voice.service installer/rouge-voice-pipewire.socket installer/rouge-voice-pipewire.service installer/rouge-voice-pulse.socket installer/rouge-voice-pulse.service installer/rouge-voice-wireplumber.service installer/rouge-voice.slice
  # The screen reader on the stick (task T2711): system units, and a message bus of the screen's session.
  - install -Dm644 -t "%{install-root}%{unitdir}" installer/rouge-reader.slice installer/rouge-reader.socket installer/rouge-reader@.service installer/rouge-screen-reader.service installer/rouge-reader-bus.socket installer/rouge-reader-bus.service
  - install -Dm644 installer/reader-bus.conf "%{install-root}%{datadir}/rouge/reader-stick/bus.conf"
  - install -Dm644 installer/org.a11y.Bus.service "%{install-root}%{datadir}/rouge/reader-stick/services/org.a11y.Bus.service"
  # HOME of the voice's four services: empty, and root's.
  - install -d "%{install-root}%{datadir}/rouge/voice/empty"
