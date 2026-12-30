# The dev/TEST image's play set (task T299): apps of ours to open windows
# with, and a strip to open them from, which is not started (T2744). TEST and dev images only:
# os/files/product-absent names this element.
#
#   /usr/lib/rouge/apps/<name>/              each app: package.json (its declaration), dist/app.mjs and
#                                            its translations, dist/app.locales/ (tasks, demo, messages,
#                                            dev-strip), and app-id for the three that are apps: the launcher gives each its own folders (T756)
#   /usr/lib/rouge/dev/apps.list             the set, one app a line (os/files/kit-play/apps.list)
#   /usr/libexec/rouge-dev/rouge-dev-app     opens one window of an app of the set, as
#                                            app-<id>@<random>.service in app.slice
#   /usr/libexec/rouge-test/store.mjs        the App Store's own controller as one script, for F14 (T1335,
#                                            T1349: apps/app-store/test/installed.mjs). Here and not in an
#                                            element of its own: the same sources, packages and tools, and
#                                            already a TEST element
#   /usr/share/rouge/dev/tasks-sample/       the task files Tasks shows (tools/tasks/fixture)
#   /usr/share/rouge/dev/dev-strip.shell     the development strip's piece file, which reserves space
#                                            (reserves = yes; T351). Not in shell.d, so no session
#                                            starts it (T2744): a copy in /etc/rouge/shell.d/ brings
#                                            it back on one computer, as G7 does
#   /usr/lib/systemd/user/rouge-dev-apps.service
#                                            Tasks and the demo at the start of a graphical session
#
# The set's Files is the real one (com.rougeos.Files), apps/files.bst's, which
# the image starts at sign-in with no window: the opener's start hands it
# its launch, and its window opens in that process (T519). The Files
# prototype is no longer built.
#
# Built from our repository at a pinned commit of main with no network, the
# same way and from the same commit as kit/launcher.bst (and so the module):
# the bundles talk to the native module through its protocol. The GTK
# dialog of the set is zenity's, from freedesktop-sdk, framed by the
# compositor (GTK_CSD=0).
# License texts: none. Our apps; the framework's npm packages their bundles hold have their texts from kit/launcher.bst, which it needs.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 8fd874e7066407dc83e96b66730515c4ab7bdf12
- kind: local
  path: files/kit-play
  directory: os-play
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
- kit/launcher.bst
# The set's Files.
- apps/files.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  appsdir: '%{prefix}/lib/rouge/apps'
  devdir: '%{prefix}/lib/rouge/dev'
  kitbuild: '%{libdir}/rouge-kit-build'

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  # The same commit as kit/node-host.bst's (and so kit/launcher.bst's, which
  # checks the same): the refs of the three are moved together.
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "kit/play.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "play set and module both at commit $h"
  # The npm workspace is the repository's root (T244): its package.json
  # lists the framework's packages and apps by folder, and apps/* (none yet).
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  # The Store's script for F14, as the Apps area gives the command (T1349).
  - |
    "$ESBUILD_BINARY_PATH" apps/app-store/test/installed.mjs --bundle --platform=node --format=esm --minify --legal-comments=inline '--external:bun:*' '--define:process.env.NODE_ENV="production"' --banner:js="import{createRequire as __kitRequire}from'node:module';const require=__kitRequire(import.meta.url);" --outfile=store.mjs
  # Each app as its own package.json's build script says: an app's folder,
  # its entry and its styles.
  - |
    set -eu
    cli=$PWD/kit/packages/cli/node/cli.mjs
    build() { (cd "$1" && node "$cli" build --entry "$2" --out dist/app.mjs --css "$3"); }
    build tools/tasks src/main.tsx src/app.css
    build kit/apps/demo src/main.tsx src/app.css
    build kit/apps/dev-strip src/main.tsx src/app.css
    build kit/apps/prototypes/messages main.tsx ../app.css
  # Every app of the list is installed (Files by apps/files.bst), and every
  # app installed here is in the list; each declares the id the opener reads.
  - |
    set -eu
    for d in tools/tasks kit/apps/demo kit/apps/dev-strip kit/apps/prototypes/messages; do
      node -e '
        const d = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).kit || {};
        if (!/^com\.rougeos(\.[A-Za-z][A-Za-z0-9_-]*)+$/.test(d.id || "")) { console.error(process.argv[1] + ": no kit.id com.rougeos.*"); process.exit(1); }
        require("fs").writeFileSync(process.argv[2], d.id + "\n");
        console.log(process.argv[1] + ": " + d.id);' "$d/package.json" "$d/app-id"
    done
    names=$(grep -v '^#' os-play/apps.list | grep -v '^$' | cut -f1 | grep -vx gtk | sort | tr '\n' ' ')
    [ "$names" = "demo files messages tasks " ] || { echo "apps.list names '$names'"; exit 1; }
    grep -q '"id": "com.rougeos.Files"' "%{appsdir}/files/package.json" \
      || { echo "%{appsdir}/files is not Files (apps/files.bst)"; exit 1; }
  - |
    set -eu
    cd kit/apps/dev-strip
    node ../../packages/cli/node/cli.mjs shell-piece --name dev-strip --installed "%{appsdir}/dev-strip" \
      --order 90 --reserves --out ../../../dev-strip.shell
    cat ../../../dev-strip.shell
    # Where the strip is brought back, it keeps its space from windows, and
    # says so: the compositor holds the session's READY=1 until that space
    # counts, so that Tasks and the demo, opened at READY, are placed above
    # the strip (T351).
    grep -qx 'reserves = yes' ../../../dev-strip.shell

  install-commands:
  - |
    set -eu
    inst() { install -Dm644 "$1/package.json" "%{install-root}%{appsdir}/$2/package.json"
             install -Dm644 "$1/dist/app.mjs" "%{install-root}%{appsdir}/$2/dist/app.mjs"
             # The translations the build writes beside the bundle (T1921): none fails here.
             install -Dm644 -t "%{install-root}%{appsdir}/$2/dist/app.locales" "$1/dist/app.locales/"*.json; }
    inst tools/tasks tasks
    inst kit/apps/demo demo
    inst kit/apps/dev-strip dev-strip
    inst kit/apps/prototypes/messages messages
    # Not the strip, a piece of the desktop.
    for a in tools/tasks kit/apps/demo kit/apps/prototypes/messages; do
      install -Dm644 "$a/app-id" "%{install-root}%{appsdir}/${a##*/}/app-id"
    done
  - install -Dm644 os-play/apps.list "%{install-root}%{devdir}/apps.list"
  - install -Dm644 store.mjs "%{install-root}%{prefix}/libexec/rouge-test/store.mjs"
  - install -Dm755 os-play/rouge-dev-app "%{install-root}%{prefix}/libexec/rouge-dev/rouge-dev-app"
  - |
    set -eu
    install -d "%{install-root}%{datadir}/rouge/dev/tasks-sample"
    for f in tools/tasks/fixture/*; do
      [ -f "$f" ] && install -m644 "$f" "%{install-root}%{datadir}/rouge/dev/tasks-sample/"
    done
  - install -Dm644 dev-strip.shell "%{install-root}%{datadir}/rouge/dev/dev-strip.shell"
  - |
    set -eu
    u="%{install-root}%{prefix}/lib/systemd/user"
    install -Dm644 os-play/rouge-dev-apps.service "$u/rouge-dev-apps.service"
    install -d "$u/graphical-session.target.wants"
    ln -s ../rouge-dev-apps.service "$u/graphical-session.target.wants/rouge-dev-apps.service"
  # The apps' bundles hold Lucide's icons (kit/packages/icons) beside what the
  # background's does. kit/launcher.bst installs those licences, Lucide's
  # among them since the desktop program's bundle holds its icons too (T430, T809).
