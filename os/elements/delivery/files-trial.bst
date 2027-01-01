# Files as a trial package in a person's account (task T1240, for T1238): the
# app of apps/files at the framework's commit, unchanged, under an id of its
# own, org.example.FilesTrial. Test DL5 installs it beside the image's Files
# and sees that each keeps its own data. Never published, in no image: it is
# only in the repository that delivery/repo.bst keeps for the tests.
#
# The framework's packaging command writes everything, the id included, as it
# does for a developer who tries a build of an app the image has (`--id`,
# kit/packages/cli/node/package.mjs): an id of ours is refused there. Built
# as delivery/test-app.bst is, from the commit kit/node-host.bst is pinned to:
# the refs are moved together.
# License texts: none. It enters no image (a test of the delivery).
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 7c06c93ecd6bab60b03da529def68f8024837909
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: tools/app-catalogue
  directory: os-catalogue

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
# The catalogue's entry and icons (os/tools/app-catalogue).
- freedesktop-sdk.bst:components/librsvg.bst
- freedesktop-sdk.bst:components/python3.bst
# For its source-commit: the bundle and the module must come from one commit.
- kit/node-host.bst
- kit/tools/esbuild.bst
- kit/tools/oxc-parser.bst
- kit/tools/npm-packages.bst
# The extension the app declares, by the name and branch it was made with.
- filename: delivery/framework.bst
  config:
    location: /delivery/framework

variables:
  strip-binaries: ''
  kitdir: '%{prefix}/lib/rouge/kit'
  kitbuild: '%{libdir}/rouge-kit-build'
  appid: org.example.FilesTrial

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "delivery/files-trial.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "Files' trial and module both at commit $h"
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  - |
    set -eu
    cd apps/files
    node ../../kit/packages/cli/node/cli.mjs package --framework /delivery/framework/framework.json \
      --arch %{arch} --id %{appid} --out ../../flatpak
  - python3 -I os-catalogue/app-catalogue pack flatpak %{appid}
  - cat flatpak/metadata

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
