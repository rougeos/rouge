# TEST IMAGE ONLY (spec 34; task T208): a signed-in user's graphical
# session. rouge-session@.service opens the user's logind session through
# our PAM service (rouge-signin, from rouge/accounts.bst) and starts the
# user unit rouge-compositor.service, which runs ours (rouge/compositor.bst)
# as the user by default, or anvil (test/anvil.bst) when asked; rouge-session
# starts and ends it from a root shell. The
# system unit and the leader are meant for the product image once the
# desktop's own compositor fills rouge-compositor.service (kit, T074).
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
- test/anvil.bst
- rouge/compositor.bst

variables:
  strip-binaries: ''
  sessiondir: '%{libexecdir}/rouge-test/session'

config:
  install-commands:
  - install -Dm755 rouge-session "%{install-root}%{bindir}/rouge-session"
  - install -Dm755 leader "%{install-root}%{sessiondir}/leader"
  - install -Dm755 compositor "%{install-root}%{sessiondir}/compositor"
  - install -Dm755 compositor-stopped "%{install-root}%{sessiondir}/compositor-stopped"
  - install -Dm644 graphical-session.target.conf "%{install-root}%{indep-libdir}/systemd/user/graphical-session.target.d/50-rouge-compositor.conf"
  - install -Dm644 rouge-session@.service "%{install-root}%{indep-libdir}/systemd/system/rouge-session@.service"
  - install -Dm644 rouge-compositor.service "%{install-root}%{indep-libdir}/systemd/user/rouge-compositor.service"
