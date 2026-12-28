# The license texts of the Apple Silicon variant's kernel (T1730): COPYING and the LICENSES folder of
# the very source variants/apple/kernel.bst builds, in
# /usr/share/licenses/rouge/linux/. An element of its own, so that bringing
# them leaves the kernel's cache key as it is; only the texts are installed,
# and none of them enters this repository. The pin moves with the kernel's
# (os/tools/own-elements check).
#
# License texts for: variants/apple/kernel.bst
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/linux-apple.git
  track: rouge-apple-7.4-rev7
  ref: rouge-apple-7.4.0-rev7-0-g005b00ff71d2d7164ca659a59a543c6911d17971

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
