# TEST IMAGE ONLY: the account service built with its test hook (spec 26
# section 6.8, cargo feature test-hook), installed beside the product's
# binary, and a drop-in that makes rouge-accounts.service run it. The
# product image (rouge/accounts.bst) is built without the hook.
kind: manual

(@):
- include/accounts-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  unitdir: '%{indep-libdir}/systemd/system'

config:
  build-commands:
  - cargo build --release --frozen --features test-hook --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-accounts "%{install-root}%{libexecdir}/rouge/rouge-accounts-test-hook"
  - install -Dm644 own/90-rouge-test-hook.conf "%{install-root}%{unitdir}/rouge-accounts.service.d/90-rouge-test-hook.conf"
  # "Is it really you?" (D475) is switched on here alone for now.
  - install -Dm644 own/91-rouge-reauth-on.conf "%{install-root}%{unitdir}/rouge-accounts.service.d/91-rouge-reauth-on.conf"
  - install -Dm644 own/50-rouge-reauth-session.conf "%{install-root}%{unitdir}/rouge-session@.service.d/50-rouge-reauth-session.conf"
  - install -Dm644 own/rouge-reauth-bus.conf "%{install-root}%{sysconfdir}/dbus-1/system.d/rouge-reauth.conf"
