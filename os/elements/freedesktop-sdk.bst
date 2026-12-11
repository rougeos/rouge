# freedesktop-sdk, junctioned at a release tag and never patched: a patch
# changes the cache key of everything above it and loses the public cache.
kind: junction

sources:
- kind: git_repo
  url: gitlab:freedesktop-sdk/freedesktop-sdk.git
  track: freedesktop-sdk-26.08*
  ref: freedesktop-sdk-26.08.6-0-gc5c56bafc5ffd18a979e91622533d0b6bc1b9406

config:
  options:
    target_arch: '%{arch}'
    x86_64_v3: false
    (?):
    - arch == 'x86_64':
        bootstrap_build_arch: 'x86_64'
    - arch == 'aarch64':
        bootstrap_build_arch: 'aarch64'

  overrides:
    (?):
    - kernel == 'rouge':
        components/linux-module-cert.bst: kernel/module-cert.bst
