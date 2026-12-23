# A TEST app on the framework's extension (task T245), delivered as an app
# of ours will be: the app the framework's own command makes from its
# template (`kit-react create`, T244), unchanged, as com.rougeos.test.Sample.
# Never published, in no image (os/docs/app-delivery.md, which also says what
# a real app's element changes).
#
# Built offline as kit/play.bst and apps/files.bst are, from our repository
# at the commit kit/node-host.bst is pinned to: the refs are moved together.
# The Flatpak's metadata, start script and desktop entry are written from the
# app's own declaration by os/files/delivery/app-files.mjs, a stand-in until
# the framework's own packaging command does it.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: aaa818afd4dc4534f79e927853405bebe684be5b
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: files/delivery
  directory: os-delivery

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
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
  appid: com.rougeos.test.Sample

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "delivery/test-app.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "test app and module both at commit $h"
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  - node kit/packages/cli/node/cli.mjs create apps/sample --id %{appid} --name Sample
  - |
    set -eu
    cd apps/sample
    node ../../kit/packages/cli/node/cli.mjs build
  - node os-delivery/app-files.mjs apps/sample flatpak /delivery/framework/framework.json %{arch}
  - cat flatpak/metadata

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
