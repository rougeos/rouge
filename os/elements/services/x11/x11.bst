# rouge-x11 (os/docs/x11-apps.md; task T919, D196): the socket and the service
# that give one start of one app an X server of its own, and the check that
# refuses to start it without the app's security context. A template of the
# person's service manager: no system unit, no user, nothing enabled. With no
# app asking there is no process and no socket.
#
# TEST and dev images only until both outside readings are done:
# os/files/product-absent names this element. The programs it starts
# (rouge/xwayland-satellite.bst and freedesktop-sdk's Xwayland) are in the
# product image already.
kind: manual

sources:
- kind: local
  path: services/x11

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/xwayland.bst
- rouge/xwayland-satellite.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-x11
  userunitdir: '%{indep-libdir}/systemd/user'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" target/release/context-check
  - install -Dm644 -t "%{install-root}%{userunitdir}" units/rouge-x11@.socket units/rouge-x11@.service
  # The same server for an app that is not given the graphics card: the same
  # units, the server's without the devices.
  - install -Dm644 units/rouge-x11@.socket "%{install-root}%{userunitdir}/rouge-x11-nocard@.socket"
  - |
    # The shell alone: there is no grep here.
    while IFS= read -r line; do
      case "${line}" in BindPaths=*) ;; *) printf '%s\n' "${line}" ;; esac
    done < units/rouge-x11@.service > "%{install-root}%{userunitdir}/rouge-x11-nocard@.service"
    # With no device of a card, another maker's EGL library ends Xwayland at its
    # start (a segmentation fault in libEGL_nvidia, seen): only Mesa's is read.
    printf 'Environment=__EGL_VENDOR_LIBRARY_FILENAMES=%s\n' '%{libdir}/GL/default/share/glvnd/egl_vendor.d/50_mesa.json' \
      >> "%{install-root}%{userunitdir}/rouge-x11-nocard@.service"
  - chmod 644 "%{install-root}%{userunitdir}/rouge-x11-nocard@.service"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
