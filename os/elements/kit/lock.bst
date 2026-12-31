# The program that draws the approved locked screen (tasks T2218, T2296;
# desktop/apps/lock): a piece of the shell with no window of its own, which the
# compositor starts and gives a line to (desktop/compositor/README.md). It
# draws over the compositor's plain cover on every display. It never has the
# password, and the lock needs nothing of it: with the program gone or not
# there, the cover is what is seen and the password opens it. TEST and dev
# images only: os/files/product-absent names this element.
#
#   /usr/lib/rouge/apps/lock/           package.json (its declaration), dist/app.mjs and its
#                                       translations, dist/app.locales/
#   /usr/share/rouge/shell.d/lock.shell the compositor starts it, after the desktop's
#                                       program and before the development strip (order 30)
#
# Built like kit/painter.bst and from the same commit (and so the module's).
# What the session offers it: its display connection and its line from the
# compositor, the session bus (the accessibility bus, light or dark, reduced
# motion), files that it only reads (the person's name, whether there is a
# network, the battery) and a Vulkan device (lavapipe is enough). At the
# sign-in screen it is the only piece that runs, as that screen's user, and
# draws the people and who is chosen (T2398).
# License texts: none. Our app; the framework's npm packages and the icons its bundle holds have their texts from kit/launcher.bst, which it needs.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: c17d4e8784ae78b9fe6b37eb1d3fc43d51c7eb59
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
      echo "kit/lock.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "lock screen and module both at commit $h"
  # The npm workspace is the repository's root (T244): its package.json
  # lists the framework's packages and apps by folder, and apps/*.
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  # `lock = yes` is what makes the piece the one that draws the locked screen:
  # without it the program is a piece like any other and is never seen there.
  - |
    set -eu
    cd desktop/apps/lock
    node ../../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
    node -e '
      const d = JSON.parse(require("fs").readFileSync("package.json", "utf8")).kit || {};
      if (d.id !== "com.rougeos.Lock" || d.hasWindow !== false || d.drawsLock !== true) {
        console.error("lock declares", d); process.exit(1); }'
    node ../../../kit/packages/cli/node/cli.mjs shell-piece --name lock --installed "%{appsdir}/lock" \
      --order 30 --out ../../../lock.shell
    cat ../../../lock.shell
    for want in "command = %{bindir}/kit-react start --app %{appsdir}/lock --bundle %{appsdir}/lock/dist/app.mjs" \
                "lock = yes"; do
      found=no
      while IFS= read -r line; do [ "$line" = "$want" ] && found=yes; done < ../../../lock.shell
      [ "$found" = yes ] || { echo "lock.shell: no line '$want'"; exit 1; }
    done

  install-commands:
  - install -Dm644 desktop/apps/lock/package.json "%{install-root}%{appsdir}/lock/package.json"
  - install -Dm644 desktop/apps/lock/dist/app.mjs "%{install-root}%{appsdir}/lock/dist/app.mjs"
  - install -Dm644 -t "%{install-root}%{appsdir}/lock/dist/app.locales" desktop/apps/lock/dist/app.locales/*.json
  # Root's and mode 0644, as the compositor requires of a piece (files in an
  # artifact are root's).
  - install -Dm644 lock.shell "%{install-root}%{datadir}/rouge/shell.d/lock.shell"
