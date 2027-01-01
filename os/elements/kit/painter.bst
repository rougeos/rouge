# The desktop's painter (task T258; T299 puts it on the dev/TEST image): a
# piece of the shell with no window and no surface of its own, which paints
# the pieces of every window's frame for the compositor (the bar, its
# controls, the title, the corners). TEST and dev images only:
# os/files/product-absent names this element.
#
#   /usr/lib/rouge/apps/painter/           package.json (its declaration), dist/app.mjs and its
#                                          translations, dist/app.locales/
#   /usr/share/rouge/shell.d/painter.shell the compositor starts it, first (order 5)
#
# Built like kit/launcher.bst and from the same commit (and so the module's):
# the painter talks to the native module through its protocol. At run time it
# needs a Vulkan device (lavapipe in a VM is enough) and the design fonts,
# which kit/node-host.bst installs. If it ends, the compositor draws its own
# stand-in frame; three ends in 60 seconds stop it.
# License texts: none. Our app; the framework's npm packages its bundle holds have their texts from kit/launcher.bst, which it needs.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 0936f9214215a9c32856943f2e0da462347b648d
- kind: local
  path: files/kit-launcher
  directory: os-launcher

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-make.bst
- rouge/nodejs.bst
# For its source-commit: the bundle and the module must come from one commit.
- kit/node-host.bst
- kit/tools/esbuild.bst
- kit/tools/oxc-parser.bst
- kit/tools/npm-packages.bst

depends:
- kit/launcher.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  appsdir: '%{prefix}/lib/rouge/apps'
  kitbuild: '%{libdir}/rouge-kit-build'

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "kit/painter.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "painter and module both at commit $h"
  # The npm workspace is the repository's root (T244): its package.json
  # lists the framework's packages and apps by folder, and apps/* (none yet).
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  - |
    set -eu
    cd desktop/apps/shell-painter
    node ../../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
    node -e '
      const d = JSON.parse(require("fs").readFileSync("package.json", "utf8")).kit || {};
      if (d.id !== "com.rougeos.Painter" || d.hasWindow !== false || d.hasSurfaces !== false) {
        console.error("shell-painter declares", d); process.exit(1); }'
    node ../../../kit/packages/cli/node/cli.mjs shell-piece --name painter --installed "%{appsdir}/painter" \
      --order 5 --out ../../../painter.shell
    cat ../../../painter.shell
    want="command = %{bindir}/kit-react start --app %{appsdir}/painter --bundle %{appsdir}/painter/dist/app.mjs"
    while IFS= read -r line; do [ "$line" = "$want" ] && exit 0; done < ../../../painter.shell
    echo "painter.shell: no line '$want'"; exit 1

  install-commands:
  - install -Dm644 desktop/apps/shell-painter/package.json "%{install-root}%{appsdir}/painter/package.json"
  - install -Dm644 desktop/apps/shell-painter/dist/app.mjs "%{install-root}%{appsdir}/painter/dist/app.mjs"
  - install -Dm644 -t "%{install-root}%{appsdir}/painter/dist/app.locales" desktop/apps/shell-painter/dist/app.locales/*.json
  - install -Dm644 painter.shell "%{install-root}%{datadir}/rouge/shell.d/painter.shell"
