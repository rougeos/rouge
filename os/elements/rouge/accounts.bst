# The account service (spec 04 section 8.1, decision D114): the front end
# through which every call to systemd-homed is made, and its command-line
# client, in one Rust binary (os/accounts). Every crate is pinned by its
# checksum in Cargo.lock.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

# What it runs at run time (homectl, mount, btrfs, cryptsetup, losetup,
# systemctl) comes with rouge/system.bst, which lists both elements.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

sources:
- kind: local
  path: accounts
- kind: cargo2
  ref:
  - kind: registry
    name: itoa
    version: 1.0.19
    sha: 3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4
  - kind: registry
    name: libc
    version: 0.2.191
    sha: 65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a
  - kind: registry
    name: memchr
    version: 2.8.4
    sha: 4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36
  - kind: registry
    name: proc-macro2
    version: 1.0.107
    sha: 985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9
  - kind: registry
    name: quote
    version: 1.0.47
    sha: 1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001
  - kind: registry
    name: serde
    version: 1.0.230
    sha: 8437a8b4601ee770ce0c773480d21c760ee62f8fd64acfa662c4ab70a984f7a9
  - kind: registry
    name: serde_core
    version: 1.0.230
    sha: 10d1b8f4d9b0d838d1d99669695e4f1624eee663c864b8082bf19e9ee97d9d28
  - kind: registry
    name: serde_derive
    version: 1.0.230
    sha: b0ae7ca74a3d1f19b1f0505dd53c9be96d8f4b54175516764124da7422cfb85e
  - kind: registry
    name: serde_json
    version: 1.0.157
    sha: debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc
  - kind: registry
    name: syn
    version: 3.0.10
    sha: 4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79
  - kind: registry
    name: unicode-ident
    version: 1.0.27
    sha: a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563
  - kind: registry
    name: zmij
    version: 1.0.23
    sha: 29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  - cargo build --release --frozen --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-accounts "%{install-root}%{bindir}/rouge-accounts"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge-accounts.service
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../rouge-accounts.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-accounts.service"
