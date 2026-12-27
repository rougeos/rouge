# The license texts of our Linux kernel (T1730): COPYING and the LICENSES folder of
# the very source kernel/linux.bst builds, in
# /usr/share/licenses/rouge/linux/. An element of its own, so that bringing
# them leaves the kernel's cache key as it is; only the texts are installed,
# and none of them enters this repository. The pin moves with the kernel's
# (os/tools/own-elements check).
#
# License texts for: kernel/linux.bst
# License texts for: variants/pages16k/kernel.bst
kind: manual

sources:
- kind: git_repo
  url: kernel:linux/kernel/git/stable/linux.git
  track: v*
  exclude:
  - '*-rc*'
  ref: v7.4-0-g87b69755cfd30f028f8f8822a7f1ea88036f7d88

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - |
    set -eu
    install -Dm644 COPYING "%{install-root}%{project_licensedir}/linux/COPYING"
    for f in LICENSES/*/*; do
      [ -f "$f" ] || { echo "$f is not a file: LICENSES has another shape" >&2; exit 1; }
      install -Dm644 "$f" "%{install-root}%{project_licensedir}/linux/$f"
    done
    [ -f "%{install-root}%{project_licensedir}/linux/LICENSES/preferred/GPL-2.0" ]
