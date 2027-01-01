# TEST IMAGE ONLY (spec 34; tasks T208, T1317, T1994): what a test session has
# beside a person's (rouge/session.bst): the compositor has the control
# socket; rouge-session starts and ends one, unlocked, from a root shell, with ours
# (rouge/compositor.bst) by default or anvil (test/anvil.bst) when asked; the
# sign-in screen comes only when asked for, and a start without a screen ends at
# the text login. The account service makes changes between two people here
# (T1940), which the product image does not yet.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-session

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# procps: pgrep (rouge-session).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/procps.bst
- freedesktop-sdk.bst:components/util-linux-full.bst
- freedesktop-sdk.bst:components/python3.bst
- rouge/session.bst
- test/anvil.bst

variables:
  strip-binaries: ''
  sessiondir: '%{libexecdir}/rouge-test/session'

config:
  install-commands:
  - install -Dm755 rouge-session "%{install-root}%{bindir}/rouge-session"
  - install -Dm755 compositor "%{install-root}%{sessiondir}/compositor"
  - install -Dm644 61-rouge-test-status.conf "%{install-root}%{indep-libdir}/systemd/system.conf.d/61-rouge-test-status.conf"
  - install -Dm644 40-rouge-test-control.conf "%{install-root}%{indep-libdir}/systemd/system/rouge-session@.service.d/40-rouge-test-control.conf"
  - install -Dm644 51-rouge-test-screen.conf "%{install-root}%{indep-libdir}/systemd/system/getty@tty1.service.d/51-rouge-test-screen.conf"
  # Changes between two people, switched on here and not yet in the product image.
  - install -Dm644 41-rouge-test-between.conf "%{install-root}%{indep-libdir}/systemd/system/rouge-accounts.service.d/41-rouge-test-between.conf"
  # Two marks rouge-screen reads: the text login in the sign-in screen's
  # place where asked for, and kept where no screen comes (T1540), the tests' way in.
  - install -Dm644 /dev/null "%{install-root}%{libexecdir}/rouge/session/text-login-when-asked"
  - install -Dm644 /dev/null "%{install-root}%{libexecdir}/rouge/session/keeps-text-login"
