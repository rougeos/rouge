# A TEST app with a web view (T1662), com.rougeos.TestWeb: what the
# framework's `create` command makes from its template, with one file of ours
# in the place of its main (files/web-engine/web-app.tsx). Never published, in
# no image; the tests from DL6 on install it. delivery/test-app.bst is the app
# without a web view, and says what a real app's element changes.
#
# Built from the commit kit/node-host.bst is pinned to, the refs moved
# together, with one patch to the packaging command until that commit has it.
# License texts: none. It enters no image (a test of the delivery).
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 1df86d3c08c873a0e3988f008cd67ac7fa64cc4a
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: tools/app-catalogue
  directory: os-catalogue
- kind: local
  path: files/web-engine
  directory: os-web

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- freedesktop-sdk.bst:components/patch.bst
- rouge/nodejs.bst
# The catalogue's icons (os/tools/app-catalogue).
- freedesktop-sdk.bst:components/librsvg.bst
- freedesktop-sdk.bst:components/python3.bst
# For its source-commit: the bundle and the module must come from one commit.
- kit/node-host.bst
- kit/tools/esbuild.bst
- kit/tools/oxc-parser.bst
- kit/tools/npm-packages.bst
- filename: delivery/framework.bst
  config:
    location: /delivery/framework

variables:
  strip-binaries: ''
  kitdir: '%{prefix}/lib/rouge/kit'
  kitbuild: '%{libdir}/rouge-kit-build'
  appid: com.rougeos.TestWeb

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "delivery/web-test-app.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
  - patch -p1 --fuzz=0 < os-web/package.patch
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  - node kit/packages/cli/node/cli.mjs create apps/web --id %{appid} --name Web
  - |
    set -eu
    node -e '
      const fs = require("fs"), f = "apps/web/package.json", d = JSON.parse(fs.readFileSync(f, "utf8"));
      d.dependencies["@rouge-kit/system"] = "*";
      d.dependencies["@rouge-kit/web"] = "*";
      fs.writeFileSync(f, JSON.stringify(d, null, 2) + "\n");'
    cp os-web/web-app.tsx apps/web/src/main.tsx
  - |
    set -eu
    cd apps/web
    node ../../kit/packages/cli/node/cli.mjs package --framework /delivery/framework/framework.json \
      --arch %{arch} --out ../../flatpak
  - python3 -I os-catalogue/app-catalogue icons flatpak %{appid}
  - cat flatpak/metadata

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
