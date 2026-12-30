# rouge-online (T751): asks the network once whether it wants a sign-in page,
# and a server of ours whether the internet is there, for rouge-network, which
# has no network of its own. As its own user with no right, for one round of
# questions at a time (os/services/online/README.md). No crate; HTTPS is the
# system's OpenSSL.
# In the TEST/dev image only until both outside readings are done
# (os/files/product-absent).
kind: manual

sources:
- kind: local
  path: services/online
  directory: services/online

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/openssl.bst
# The socket is given to that service's user.
- services/network/network.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  name: rouge-online
  unitdir: '%{indep-libdir}/systemd/system'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/online/Cargo.toml --jobs "${MAXJOBS}"
  - cargo test --release --frozen --offline --manifest-path services/online/Cargo.toml --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 -t "%{install-root}%{libexecdir}/%{name}" services/online/target/release/rouge-online
  - install -Dm644 -t "%{install-root}%{unitdir}" services/online/units/rouge-online-ask.socket services/online/units/rouge-online-ask@.service services/online/units/rouge-online-router.socket services/online/units/rouge-online-router@.service
  - install -d "%{install-root}%{unitdir}/sockets.target.wants"
  - ln -s ../rouge-online-ask.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-online-ask.socket"
  - ln -s ../rouge-online-router.socket "%{install-root}%{unitdir}/sockets.target.wants/rouge-online-router.socket"
  - install -Dm644 services/online/sysusers.conf "%{install-root}%{indep-libdir}/sysusers.d/rouge-online.conf"
  - install -Dm644 services/online/LICENSE "%{install-root}%{datadir}/licenses/%{name}/LICENSE"
