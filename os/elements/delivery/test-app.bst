# A TEST app on the framework's extension (task T245), delivered as an app
# of ours will be: the app the framework's own command makes from its
# template (`kit-react create`, T244), as com.rougeos.TestSample.
# Never published, in no image (os/docs/app-delivery.md, which also says what
# a real app's element changes). Two things are added. It opens text files,
# so that a test can give it one through its exported entry (T701). And it
# declares a helper (kit T2067), for which it carries Software's catalog
# reader (delivery/app-store-catalog-reader.bst, T2068), with a few lines of
# its own that call appHelper() and say what the reader made of a catalogue
# (files/delivery/helper-check.ts), for test DL1. For that test too it can show
# the framework's terminal control over a real program in place of its own
# window (files/delivery/terminal-check.tsx, T2811).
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
  ref: 3674a48aaea75f1dc356ee71e2d730432e979653
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: tools/app-catalogue
  directory: os-catalogue
- kind: local
  path: files/delivery
  directory: os-delivery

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
      d.dependencies["@rouge-kit/system"] = "*";
      fs.writeFileSync(f, JSON.stringify(d, null, 2) + "\n");'
  - |
    set -eu
    cp os-delivery/helper-check.ts apps/sample/src/helperCheck.ts
    printf 'import "./helperCheck.ts";\n' >> apps/sample/src/main.tsx
  - |
    set -eu
    cp os-delivery/terminal-check.tsx apps/sample/src/terminalCheck.tsx
    node -e '
      const fs = require("fs"), f = "apps/sample/src/main.tsx", old = "render(<AppWindow />);";
      const s = fs.readFileSync(f, "utf8");
      if (s.split(old).length !== 2) throw new Error("main.tsx no longer reads " + old);
      fs.writeFileSync(f, "import { isTerminalCheck, TerminalCheck } from \"./terminalCheck.tsx\";\n" +
        s.replace(old, "render(isTerminalCheck ? <TerminalCheck /> : <AppWindow />);"));'
  - |
    set -eu
    cd apps/sample
    node ../../kit/packages/cli/node/cli.mjs package --framework /delivery/framework/framework.json \
      --arch %{arch} --out ../../flatpak \
      --helper /delivery/catalog-reader/catalog-reader --helper-licenses /delivery/catalog-reader/licenses
  - python3 -I os-catalogue/app-catalogue pack flatpak %{appid}
  - cat flatpak/metadata

  install-commands:
  - install -d "%{install-root}"
  - cp -R flatpak/. "%{install-root}/"
