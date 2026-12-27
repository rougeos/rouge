# TEST IMAGE ONLY (spec 34; tasks T208, T1317): a signed-in user's graphical
# session. rouge-session@.service opens the user's logind session through
# our PAM service (rouge-signin, from rouge/accounts.bst) and runs the
# compositor in it, ours (rouge/compositor.bst) by default, or anvil
# (test/anvil.bst) when asked; rouge-session starts and ends it from a root
# shell. The unit and its two hooks are meant for the product image (T074).
# License texts: none. Only our own files (MIT): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-session

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# chvt (kbd); setpriv and mountpoint (util-linux); pgrep (procps). The
# desktop's compositor, which a session runs by default (T240, T301); anvil
# with `rouge-session start USER --compositor anvil`.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/kbd.bst
- freedesktop-sdk.bst:components/procps.bst
- freedesktop-sdk.bst:components/systemd.bst
- freedesktop-sdk.bst:components/util-linux-full.bst
- freedesktop-sdk.bst:components/python3.bst
- test/anvil.bst
- rouge/compositor.bst

variables:
  strip-binaries: ''
  sessiondir: '%{libexecdir}/rouge-test/session'

config:
  install-commands:
  - install -Dm755 rouge-session "%{install-root}%{bindir}/rouge-session"
  - install -Dm755 session-up "%{install-root}%{sessiondir}/session-up"
  - install -Dm755 session-terminal "%{install-root}%{sessiondir}/session-terminal"
  - install -Dm755 session-down "%{install-root}%{sessiondir}/session-down"
  - install -Dm755 compositor "%{install-root}%{sessiondir}/compositor"
  - install -Dm755 compositor-stopped "%{install-root}%{sessiondir}/compositor-stopped"
  - install -Dm644 graphical-session.target.conf "%{install-root}%{indep-libdir}/systemd/user/graphical-session.target.d/50-rouge-compositor.conf"
  - install -Dm644 rouge-session@.service "%{install-root}%{indep-libdir}/systemd/system/rouge-session@.service"
  # The sign-in screen and what puts it on the screen (T1306).
  - install -Dm755 rouge-screen "%{install-root}%{sessiondir}/rouge-screen"
  # The TEST image keeps the text login where no screen comes (T1540); the
  # tests' way in.
  - install -Dm644 /dev/null "%{install-root}%{sessiondir}/keeps-text-login"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge-greeter.service rouge-screen.service rouge-screen@.service rouge-screen-late.service rouge-screen.timer rouge-terminal@.service rouge-session-ended@.service rouge-screen-ended.service rouge-screen-ended.path
  - install -d "%{install-root}%{indep-libdir}/systemd/system/timers.target.wants"
  - ln -s ../rouge-screen.timer "%{install-root}%{indep-libdir}/systemd/system/timers.target.wants/rouge-screen.timer"
  - install -d "%{install-root}%{indep-libdir}/systemd/system/paths.target.wants"
  - ln -s ../rouge-screen-ended.path "%{install-root}%{indep-libdir}/systemd/system/paths.target.wants/rouge-screen-ended.path"
  - install -Dm644 50-rouge-screen.conf "%{install-root}%{indep-libdir}/systemd/system/getty@tty1.service.d/50-rouge-screen.conf"
  - install -Dm644 70-rouge-screen.rules "%{install-root}%{indep-libdir}/udev/rules.d/70-rouge-screen.rules"
  - install -Dm644 rouge-greeter.pam "%{install-root}%{sysconfdir}/pam.d/rouge-greeter"
  - install -Dm644 rouge-greeter.conf "%{install-root}%{indep-libdir}/sysusers.d/50-rouge-greeter.conf"
  - |
    for u in pipewire.socket pipewire.service pipewire-pulse.socket pipewire-pulse.service wireplumber.service filter-chain.service mpris-proxy.service; do
      install -Dm644 rouge-greeter-user.conf "%{install-root}%{indep-libdir}/systemd/user/$u.d/50-rouge-greeter.conf"
    done
  - install -Dm644 rouge-graphical.target "%{install-root}%{indep-libdir}/systemd/user/rouge-graphical.target"
  - install -Dm644 50-rouge-session.conf "%{install-root}%{indep-libdir}/systemd/logind.conf.d/50-rouge-session.conf"
