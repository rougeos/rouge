# Apple Silicon Secure Enclave (apple-sep) keeper of the machine's secret
# (T260, T305, T324; os/docs/hardware-variant.md, "Your keeper of the
# machine's secret").
#
# Built strictly offline with --no-default-features (never --features mock,
# never --all-features), with zero external crate dependencies. The crate's
# test suite runs in both debug and --release modes on the builder's
# architecture alongside the independent Python reference check
# (tests/second-implementation.py), and the installed binary is checked with
# grep (exit 1 is the only pass) to ensure no mock flag or mock seed strings
# are present.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: base/variant-apple
  ref: 97127a1cd3b7b9897b6d5d1d94b124c95495f4b0

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/python3.bst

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
  - python3 -I hardware/apple/sep/tests/second-implementation.py hardware/apple/sep/src/crypto.rs hardware/apple/sep/src/machine_secret.rs
  - cargo test --frozen --offline --no-default-features --manifest-path hardware/apple/sep/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo test --frozen --offline --no-default-features --release --manifest-path hardware/apple/sep/Cargo.toml --all-targets --jobs "${MAXJOBS}"
  - cargo build --release --frozen --offline --no-default-features --manifest-path hardware/apple/sep/Cargo.toml --bin rouge-machine-secret-apple --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 hardware/apple/sep/target/release/rouge-machine-secret-apple "%{install-root}%{libexecdir}/rouge/variants/apple/machine-secret"
  - install -d "%{install-root}%{indep-libdir}/rouge/variants/apple"
  - printf '%s\n' "%{libexecdir}/rouge/variants/apple/machine-secret" > "%{install-root}%{indep-libdir}/rouge/variants/apple/machine-secret.conf"
  - chmod 0644 "%{install-root}%{indep-libdir}/rouge/variants/apple/machine-secret.conf"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    bin="%{install-root}%{libexecdir}/rouge/variants/apple/machine-secret"
    [ -f "$bin" ]
    [ ! -L "$bin" ]
    for forbidden in \
      '--mock' \
      'rouge-sep-m1-sepos13-default' \
      'machine-secret-refkey' \
      'identity-bag-secret' \
      'T6001/J375c' \
      'mock://' \
      '--json'
    do
      rc=0
      grep -aFq -- "$forbidden" "$bin" || rc=$?
      if [ "$rc" -ne 1 ]; then
        echo "machine-secret.bst: guard check failed for '$forbidden' (grep rc=$rc)" >&2
        exit 1
      fi
    done
