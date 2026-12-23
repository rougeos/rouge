# Inter and Fira Code, the desktop's interface and code fonts, where every
# program looks for fonts (tasks T341, T381). The portal service names them as
# the system's fonts (D223), and a sandboxed app is shown the image's
# /usr/share/fonts and no other folder of ours. With Inter there,
# `system-ui` gives it (os/docs/fonts.md).
#
# The repository's one copy of the files is kit/fonts/files, outside os/, which
# is all that os/tools/bst sees: so they come from our repository at a pinned
# commit, the one kit/node-host.bst takes its copy from, and are checked here
# against kit/fonts/README.md's list. The framework keeps its own copy in its
# folder: it passes them to its apps by path.
#
# Both under the SIL Open Font License 1.1, whose texts are installed. TEST/dev
# image only for now (oci/test/stack.bst), with the Noto fonts.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 96c357391872812f7f0b0e98b432d77d0bd8a704

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''
  fontdir: '%{datadir}/fonts/rouge'
  licensedir: '%{datadir}/licenses/rouge-desktop-fonts'

config:
  install-commands:
  - |
    set -eu
    cd kit/fonts/files
    sha256sum -c - <<'SUMS'
    4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf  InterVariable.ttf
    d6f1f6a172d9e588438db9f986fd5cfad7b30f644374080a8a9d4d91e344586f  InterVariable-Italic.ttf
    04149681350f161aca538858b88d17443c586cacca83c165939a13423fe91a26  FiraCode-VF.ttf
    262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a  Inter-LICENSE.txt
    1d41e10031ab125302780a05ec4c91d218e47db0c7e37cf315cce5e608cdc25c  FiraCode-LICENSE.txt
    SUMS
    install -Dm644 -t "%{install-root}%{fontdir}" InterVariable.ttf InterVariable-Italic.ttf FiraCode-VF.ttf
    install -Dm644 -t "%{install-root}%{licensedir}" Inter-LICENSE.txt FiraCode-LICENSE.txt
