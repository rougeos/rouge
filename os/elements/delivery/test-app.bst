# A TEST app on the framework's extension (task T245), delivered as an app
# of ours will be: the app the framework's own command makes from its
# template (`kit-react create`, T244), unchanged, as com.rougeos.TestSample.
# Never published, in no image (os/docs/app-delivery.md, which also says what
# a real app's element changes). One line is added to its declaration: it
# opens text files, so that a test can give it one through its exported entry
# (T701). And it declares a helper (kit T2067), for which it carries
# Software's catalog reader (delivery/app-store-catalog-reader.bst, T2068):
# the one way a compiled program of an app's own gets into a package.
#
# Built offline as kit/play.bst and apps/files.bst are, from our repository
# at the commit kit/node-host.bst is pinned to: the refs are moved together.
# The framework's packaging command (`kit-react package`, T656) builds the
# bundle and writes everything the Flatpak is made from, out of the app's own
# declaration and the extension's framework.json; nothing is added here.
# License texts: none. It enters no image (a test of the delivery).
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 67e6c03100f8f9e2ef1cc52eb25c047b76920005
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: tools/app-catalogue
  directory: os-catalogue

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
# The catalogue's icons (os/tools/app-catalogue).
- freedesktop-sdk.bst:components/librsvg.bst
- freedesktop-sdk.bst:components/python3.bst
# For its source-commit: the bundle and the module must come from one commit.
- kit/node-host.bst
- kit/tools/esbuild.bst
- kit/tools/oxc-parser.bst
- kit/tools/npm-packages.bst
- filename: delivery/app-store-catalog-reader.bst
  config:
    location: /delivery/catalog-reader
# The extension the app declares, by the name and branch it was made with.
- filename: delivery/framework.bst
  config:
    location: /delivery/framework

variables:
  strip-binaries: ''
  kitdir: '%{prefix}/lib/rouge/kit'
  kitbuild: '%{libdir}/rouge-kit-build'
  appid: com.rougeos.TestSample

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
    node -e '
      const fs = require("fs"), f = "apps/sample/package.json", d = JSON.parse(fs.readFileSync(f, "utf8"));
      d.kit.opens = ["text/plain"];
      d.kit.helper = { name: "catalog-reader", purpose: "Reads the catalog of apps" };
      fs.writeFileSync(f, JSON.stringify(d, null, 2) + "\n");'
  - |
    set -eu
    cd apps/sample
    node ../../kit/packages/cli/node/cli.mjs package --framework /delivery/framework/framework.json \
      --arch %{arch} --out ../../flatpak \
      --helper /delivery/catalog-reader/catalog-reader --helper-licenses /delivery/catalog-reader/licenses
  - python3 -I os-catalogue/app-catalogue icons flatpak %{appid}
  - cat flatpak/metadata

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
