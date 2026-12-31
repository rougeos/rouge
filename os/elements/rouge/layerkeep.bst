# layerkeep (os/layerkeep): cuts the one-layer image into layers by
# file owner, keeping the previous build's layout, and writes the sealed
# image back layer by layer (spec 29). A build tool: used by the image
# elements and by os/tools/seal-image (through rouge/seal-tools.bst); never
# part of the image. Every crate is pinned by its checksum in Cargo.lock.
# License texts: none. A tool of the sealing step (rouge/seal-tools.bst), in no image.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

sources:
- kind: local
  path: layerkeep
- kind: cargo2
  ref:
  - kind: registry
    name: block-buffer
    version: 0.12.3
    sha: 43e7eabd7bc4da18c621ff9b7b3c6709f373bc4894616cdc37a72d4cf98b5e88
  - kind: registry
    name: cfg-if
    version: 1.0.5
    sha: 4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600
  - kind: registry
    name: const-oid
    version: 0.10.3
    sha: be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a
  - kind: registry
    name: cpufeatures
    version: 0.3.2
    sha: 792875f53bfca91efff5671af88fdc4e2522c9f2252002f23045316c3aaaba4f
  - kind: registry
    name: crypto-common
    version: 0.2.2
    sha: ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453
  - kind: registry
    name: digest
    version: 0.11.3
    sha: f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2
  - kind: registry
    name: hybrid-array
    version: 0.4.16
    sha: bddab54b28b8a2c2c8b5c976a5a325b3f166910cf5b0f64f0a415e9317072a89
  - kind: registry
    name: itoa
    version: 1.0.19
    sha: 3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4
  - kind: registry
    name: libc
    version: 0.2.192
    sha: 8cccbe505377e09edd634cc071be482879f2a2c6e8503a71693da34dba924308
  - kind: registry
    name: memchr
    version: 2.8.4
    sha: 4566d79b1fa17cb1520b5ec00f8d8865b2121b8e2e27a6ebbac504f45d86eb36
  - kind: registry
    name: proc-macro2
    version: 1.0.113
    sha: 00f528c9ee4b908f08eb962dc889d0131b4f10de6eecd9e83c18fbaee1bef229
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
    name: sha2
    version: 0.11.3
    sha: 820083d430c52864bf834423fc988cbcf61685d6f9d22a765a64e3f6cfe3521c
  - kind: registry
    name: syn
    version: 3.0.12
    sha: b72eeaa69e2cd64084ba427a92c2838858189ee7942021345e2e5cedf20f3ae5
  - kind: registry
    name: typenum
    version: 1.20.1
    sha: b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20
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
  - install -Dm755 target/release/layerkeep "%{install-root}%{bindir}/layerkeep"
