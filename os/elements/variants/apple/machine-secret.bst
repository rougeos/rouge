# Apple Silicon Secure Enclave (apple-sep) keeper of the machine's secret
# (T260, T305, T324; os/docs/hardware-variant.md, "Your keeper of the
# machine's secret").
#
# Built strictly offline with default features only (never --features mock,
# never --all-features), with zero external crate dependencies. The crate's
# default test suite (including published NIST/RFC 4231/RFC 5869/RFC 9380
# vectors and golden derive test) runs on the builder's architecture during
# the build, and the installed binary is checked to ensure no mock flag or
# mock seed strings are present.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: base/variant-apple
  ref: 5037be2ecc7320224651f07cb15205ba891fa134

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'
  RUSTFLAGS: '-D warnings'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-machine-secret-apple'

config:
  build-commands:
  - cargo test --frozen --offline --manifest-path hardware/apple/sep/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo build --release --frozen --offline --manifest-path hardware/apple/sep/Cargo.toml --bin rouge-machine-secret-apple --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 hardware/apple/sep/target/release/rouge-machine-secret-apple "%{install-root}%{libexecdir}/rouge/variants/apple/machine-secret"
  - install -d "%{install-root}%{indep-libdir}/rouge/variants/apple"
  - printf '/usr/libexec/rouge/variants/apple/machine-secret\n' > "%{install-root}%{indep-libdir}/rouge/variants/apple/machine-secret.conf"
  - chmod 0644 "%{install-root}%{indep-libdir}/rouge/variants/apple/machine-secret.conf"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    bin="%{install-root}%{libexecdir}/rouge/variants/apple/machine-secret"
    [ -f "$bin" ] && [ ! -L "$bin" ]
    for forbidden in \
      '--mock' \
      'MockSepTransport' \
      'rouge-sep-m1-sepos13-default' \
      'machine-secret-refkey' \
      'identity-bag-secret' \
      'T6001/J375c' \
      'mock://' \
      '--json'
    do
      if grep -aFq -- "$forbidden" "$bin"; then
        echo "machine-secret.bst: forbidden string present in installed binary: $forbidden" >&2
        exit 1
      fi
    done
