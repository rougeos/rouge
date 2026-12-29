# dasbus 1.7: a D-Bus library in Python, which Orca needs (task T2423).
# freedesktop-sdk has none. Plain Python files.
#
# LGPL-2.1-or-later.
kind: manual

sources:
- kind: git_repo
  url: github:dasbus-project/dasbus.git
  track: v*
  ref: v1.7-0-g413cf9a0b7c231468f1d28d9a29dd8dd8bda15c5

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:components/python3.bst
- freedesktop-sdk.bst:components/pygobject.bst

variables:
  strip-binaries: ''
  licensedir: '%{datadir}/licenses/rouge-screen-reader/dasbus'

config:
  install-commands:
  - |
    set -eu
    site="$(python3 -c 'import sysconfig; print(sysconfig.get_path("purelib"))')"
    install -d "%{install-root}${site}"
    cp -r dasbus "%{install-root}${site}/"
    python3 -m compileall -q -s "%{install-root}" "%{install-root}${site}/dasbus"
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
