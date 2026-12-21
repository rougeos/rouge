# The framework's JavaScript side on the image (task T257, stage 3; kit's
# docs/proposals/framework-on-the-image.md, sections 2 to 4): the launcher
# that starts an app of ours, and the background as the first installed app.
# TEST and dev images only: os/files/product-absent names this element.
#
# Built from our repository at a pinned commit of main with no network: the
# bundles are made by the build tools built from source (kit/tools/*.bst:
# esbuild, the style compiler's parser, the npm packages as text), with
# kit's own packages linked from the tree. Nothing from npm is installed: the
# launcher uses only Node's own modules, and each app's bundle holds React,
# the reconciler and the scheduler.
#
#   /usr/bin/kit-react                    starts an installed app (os/files/kit-launcher/kit-react)
#   /usr/lib/rouge/kit/kit-react.mjs      kit's command line, bundled into one file
#   /usr/lib/rouge/apps/background/       the background app: package.json (its declaration) and dist/app.mjs
#   /usr/share/licenses/rouge-kit/        the licences of what the bundles hold
#
# The native module and the fonts it uses are kit/node-host.bst's, under
# /usr/lib/rouge/kit beside the launcher. The background's declaration for
# the compositor (shell.d) is stage 4's.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: a1566b221d687ea17b1e34f3cb54d1ffb9ac0810
- kind: local
  path: files/kit-launcher
  directory: os-launcher

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
# For its source-commit: the bundles and the module must come from one commit.
- kit/node-host.bst
- kit/tools/esbuild.bst
- kit/tools/oxc-parser.bst
- kit/tools/npm-packages.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- rouge/nodejs.bst
- kit/node-host.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  appsdir: '%{prefix}/lib/rouge/apps'
  kitbuild: '%{libdir}/rouge-kit-build'
  licensedir: '%{datadir}/licenses/rouge-kit'

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  # The bundles talk to the native module through its protocol: both must be
  # built from the same commit of our repository. This element's commit (its
  # git_repo source, staged as .git) against the one kit/node-host.bst
  # recorded; the two refs are moved together.
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "kit/launcher.bst is at commit $h, kit/node-host.bst at $m: move both refs to the same commit"
      exit 1
    fi
    echo "launcher and module both at commit $h"
  - node os-launcher/node-modules.mjs kit "%{kitbuild}/node_modules"
  # The launcher: kit's command line in one file. The build and dev commands
  # (build.mjs, and dev-worker.mjs, which launch.mjs names only by path) stay
  # out; on the image /usr/bin/kit-react runs `start` alone.
  - |
    cd kit
    "%{kitbuild}/bin/esbuild" packages/cli/node/cli.mjs --bundle --platform=node --format=esm \
      --target=es2023 --external:./build.mjs --log-level=warning \
      --metafile=../kit-react.meta.json --outfile=../kit-react.mjs
  # What the launcher holds: kit's own files only, and imports of Node's
  # modules and of the build command left out; anything else fails here.
  - |
    node -e '
      const m = JSON.parse(require("fs").readFileSync("kit-react.meta.json", "utf8"));
      const bad = Object.keys(m.inputs).filter(f => !f.startsWith("packages/"));
      const out = Object.values(m.outputs)[0];
      const ext = out.imports.filter(i => i.external && !i.path.startsWith("node:") && i.path !== "./build.mjs");
      if (bad.length || ext.length) { console.error("launcher holds", bad, ext); process.exit(1); }
      console.log(`kit-react.mjs: ${Object.keys(m.inputs).length} files of kit, ${out.bytes} bytes`);'
  - |
    cd kit/apps/shell-background
    node ../../packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css

  install-commands:
  - install -Dm755 os-launcher/kit-react "%{install-root}%{bindir}/kit-react"
  - install -Dm644 kit-react.mjs "%{install-root}%{kitdir}/kit-react.mjs"
  - install -Dm644 kit/apps/shell-background/package.json "%{install-root}%{appsdir}/background/package.json"
  - install -Dm644 kit/apps/shell-background/dist/app.mjs "%{install-root}%{appsdir}/background/dist/app.mjs"
  # React, the reconciler and the scheduler are inside every bundle, and the
  # vendored tiwi inside every app's styles (read from esbuild's metafile of
  # the background's bundle: nothing else from outside our tree is there).
  # Our own LICENSE is kit/node-host.bst's, in the same folder.
  - |
    set -eu
    install -Dm644 kit/packages/style/vendor/tiwi/LICENSE "%{install-root}%{licensedir}/tiwi/LICENSE"
    for p in react react-reconciler scheduler; do
      install -Dm644 "%{kitbuild}/node_modules/$p/LICENSE" "%{install-root}%{licensedir}/npm/$p/LICENSE"
    done
