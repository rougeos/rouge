# A person's session and the sign-in screen (spec 34; tasks T208, T1306, T1317,
# T1980, T1994): rouge-session@.service opens the user's logind session through
# our PAM service (rouge-signin, from rouge/accounts.bst) and runs the
# compositor in it, locked but for the sign-in's permission; rouge-screen keeps
# a screen in front while nobody's session is. The image's stack names the
# compositor beside it (the build for people, or test/compositor-hooks.bst). In no
# product image yet (os/files/product-absent); what only a test has is
# test/session.bst.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/session

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# chvt, setfont and its letters (kbd); setpriv and mountpoint (util-linux); python3 (rouge-screen).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/kbd.bst
- freedesktop-sdk.bst:components/systemd.bst
- freedesktop-sdk.bst:components/util-linux-full.bst
- freedesktop-sdk.bst:components/python3.bst

variables:
  strip-binaries: ''
  sessiondir: '%{libexecdir}/rouge/session'

config:
  install-commands:
  - install -Dm755 session-up "%{install-root}%{sessiondir}/session-up"
  - install -Dm755 session-terminal "%{install-root}%{sessiondir}/session-terminal"
  - install -Dm755 session-down "%{install-root}%{sessiondir}/session-down"
  - install -Dm755 compositor-stopped "%{install-root}%{sessiondir}/compositor-stopped"
  - install -Dm644 graphical-session.target.conf "%{install-root}%{indep-libdir}/systemd/user/graphical-session.target.d/50-rouge-compositor.conf"
  - install -Dm644 rouge-session@.service "%{install-root}%{indep-libdir}/systemd/system/rouge-session@.service"
  # The sign-in screen and what puts it on the screen (T1306).
  - install -Dm755 rouge-screen "%{install-root}%{sessiondir}/rouge-screen"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge-greeter.service rouge-screen.service rouge-screen@.service rouge-screen-late.service rouge-screen.timer rouge-screen-word.service rouge-screen-word.timer rouge-terminal@.service rouge-session-ended@.service rouge-screen-ended.service rouge-screen-ended.path rouge-voice-over@.service
  - install -d "%{install-root}%{indep-libdir}/systemd/system/timers.target.wants"
  - ln -s ../rouge-screen.timer "%{install-root}%{indep-libdir}/systemd/system/timers.target.wants/rouge-screen.timer"
  - ln -s ../rouge-screen-word.timer "%{install-root}%{indep-libdir}/systemd/system/timers.target.wants/rouge-screen-word.timer"
  - install -Dm644 60-rouge-no-status.conf "%{install-root}%{indep-libdir}/systemd/system.conf.d/60-rouge-no-status.conf"
  - install -d "%{install-root}%{indep-libdir}/systemd/system/paths.target.wants"
  - ln -s ../rouge-screen-ended.path "%{install-root}%{indep-libdir}/systemd/system/paths.target.wants/rouge-screen-ended.path"
  - install -Dm644 50-rouge-screen.conf "%{install-root}%{indep-libdir}/systemd/system/getty@tty1.service.d/50-rouge-screen.conf"
  - install -Dm644 70-rouge-screen.rules "%{install-root}%{indep-libdir}/udev/rules.d/70-rouge-screen.rules"
  - install -Dm644 rouge-greeter.pam "%{install-root}%{sysconfdir}/pam.d/rouge-greeter"
  - install -Dm644 rouge-greeter.conf "%{install-root}%{indep-libdir}/sysusers.d/50-rouge-greeter.conf"
  # Sound at those two screens (T2650): never filter-chain and mpris-proxy; the sound server, its session
  # manager and the voice only while rouge-voice.target is up. A user with a file in screen-users is one of the two.
  - |
    for u in filter-chain.service mpris-proxy.service; do
      install -Dm644 rouge-greeter-user.conf "%{install-root}%{indep-libdir}/systemd/user/$u.d/50-rouge-greeter.conf"
    done
  - |
    for u in pipewire.socket pipewire.service pipewire-pulse.socket pipewire-pulse.service wireplumber.service speech-dispatcher.socket speech-dispatcher.service; do
      install -Dm644 50-rouge-voice.conf "%{install-root}%{indep-libdir}/systemd/user/$u.d/50-rouge-voice.conf"
    done
  - install -Dm644 60-rouge-voice.conf "%{install-root}%{indep-libdir}/systemd/user/wireplumber.service.d/60-rouge-voice.conf"
  - install -Dm644 70-rouge-voice.conf "%{install-root}%{indep-libdir}/systemd/user/speech-dispatcher.service.d/70-rouge-voice.conf"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/user" rouge-voice.target rouge-voice-asked.service
  - install -Dm644 50-rouge-setup-user.conf "%{install-root}%{indep-libdir}/systemd/system/user@855.service.d/50-rouge-setup-user.conf"
  - |
    for u in rouge-greeter rouge-setup; do
      install -Dm644 voice/screen-user "%{install-root}%{datadir}/rouge/voice/screen-users/$u"
    done
  - install -Dm644 voice/90-rouge-voice.conf "%{install-root}%{datadir}/rouge/voice/wireplumber/wireplumber.conf.d/90-rouge-voice.conf"
  - install -Dm644 rouge-graphical.target "%{install-root}%{indep-libdir}/systemd/user/rouge-graphical.target"
  - install -Dm644 50-rouge-session.conf "%{install-root}%{indep-libdir}/systemd/logind.conf.d/50-rouge-session.conf"
