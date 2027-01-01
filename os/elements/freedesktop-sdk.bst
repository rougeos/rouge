# freedesktop-sdk, junctioned and never patched: a patch changes the cache key
# of everything above it and loses the public cache.
#
# Normally at a release tag. Today at a commit of the base's current release
# branch, ahead of its next tag (T1693), whose results the public cache holds on
# both architectures: check that before another commit is taken. At the next
# tag, take the tag and track 'freedesktop-sdk-26.08*' again.
kind: junction

sources:
- kind: git_repo
  url: gitlab:freedesktop-sdk/freedesktop-sdk.git
  track: release/26.08
  ref: freedesktop-sdk-26.08.6-240-g54059bef8f1ade4a78e8a87fdcf46b1cfbc405e8

config:
  options:
    target_arch: '%{arch}'
    x86_64_v3: false
    (?):
    - arch == 'x86_64':
        bootstrap_build_arch: 'x86_64'
    - arch == 'aarch64':
        bootstrap_build_arch: 'aarch64'
