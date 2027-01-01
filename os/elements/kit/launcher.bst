# The framework's JavaScript side on the image (task T257, stage 3; kit's
# docs/proposals/framework-on-the-image.md, sections 2 to 4): the launcher
# that starts an app of ours (kit-react), and the desktop's one program
# (T809), whose parts are the menu bar (T430) and the launcher's panel, where
# a person looks for an app (T972). The wallpaper has no program: the
# compositor draws it (T810, desktop/compositor/README.md).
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
#   /usr/lib/rouge/apps/shell/            the desktop's program: package.json (its declaration), dist/app.mjs
#                                         and its translations, dist/app.locales/
#   /usr/share/rouge/shell.d/shell.shell  the program as a piece of the shell, its bar at the top: the
#                                         compositor starts it (desktop/compositor/README.md,
#                                         "The shell's pieces from folders"), it reserves its
#                                         space, reads the focused window's feed, and names the
#                                         surface that the compositor shows at the launcher's key
#   /usr/share/licenses/rouge-kit/        the licences of what the bundles hold
#
# The native module and the fonts it uses are kit/node-host.bst's, under
# /usr/lib/rouge/kit beside the launcher.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 7c06c93ecd6bab60b03da529def68f8024837909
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
  # The npm workspace is the repository's root (T244): its package.json
  # lists the framework's packages and apps by folder, and apps/* (none yet).
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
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
  # The desktop's program (desktop/apps/shell, T809, order 20): its parts in one
  # process, the menu bar, the launcher's panel and the Control Center (T1732).
  # Its piece is made from its own declaration
  # by kit's command, for where it is installed; the compositor runs the
  # piece's command with no shell, and kit-react takes a bundle named in full
  # when it is inside the app's folder. The declaration
  # (package.json: kit.hasWindow false, kit.readsShellFeed true,
  # kit.takesSystemKeys true, kit.restoresApps true, kit.launcherSurface
  # launcher, kit.areaSurface column) gives the piece
  # its `feed = yes`, its `keys = system` (T555: the compositor tells it of
  # the system keys and Caps Lock, which no app then gets) and its
  # `launcher = ` (T972: which of its surfaces the compositor itself shows at
  # Command-Space; without the line the key opens nothing), its `area = `
  # (T1731: the surface of the Control Center, without which the clock opens
  # nothing), its `menu = ` (T2200: kit.menuSurface menu-bar, the bar's own
  # surface, which the compositor gives the keyboard at Control-Escape), its `switcher = ` (T2208:
  # kit.switcherSurface switcher, the row of the open apps while Command-Tab is held; without the
  # line the key switches unseen), its `dock = ` (T2390: kit.dockSurface dock, the surface that shows
  # the person's windows; without the line the dock knows none), its `words = ` (T1922: kit.wordsSurface words, the
  # surface of the words that a typing method offers; without the line a typing method shows none), its `questions = ` (T1734: kit.questionSurface question, what an app
  # may do, asked at its first start; without the line a question cannot be answered), its `memory = ` (T2487: kit.memorySurface memory, what to end when memory runs out;
  # without the line nobody is asked), its `banners = ` (T2431: kit.bannerSurface banners, where
  # Control-Command-N goes when no question stands; without the line that key does nothing), its `restores = yes` (T1806: the compositor tells it which apps
  # of the last session to start again); `--reserves` its `reserves = yes`, the
  # bar and the dock keeping their bands from windows, and `zones = ` (T780:
  # kit.reservingSurfaces menu-bar and dock, both of which the session's start
  # waits for); `awake = yes` (T868:
  # kit.showsAwakeApps, what keeps the screen on, for the Control Center;
  # without it no app can); `apps = yes` (T662: kit.readsAppStates, how each app
  # is, for the dock); `app_menus = yes` (T741: kit.showsAppMenus, where the menus of the app in front
  # are, for the launcher; without it the launcher finds apps alone); `may_lock = yes` (kit.locksScreen, Lock Screen in the
  # system menu); and `ends = yes` (T2200: kit.ordersSessionEnd, windows are
  # asked to close before Restart, Shut Down and Sign Out). The lines are checked.
  - |
    cd desktop/apps/shell
    node ../../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  - |
    set -eu
    cd desktop/apps/shell
    node ../../../kit/packages/cli/node/cli.mjs shell-piece --name shell --installed "%{appsdir}/shell" \
      --order 20 --reserves --out ../../../shell.shell
    cat ../../../shell.shell
    for want in "command = %{bindir}/kit-react start --app %{appsdir}/shell --bundle %{appsdir}/shell/dist/app.mjs" \
                "reserves = yes" "feed = yes" "keys = system" "restores = yes" "launcher = com.rougeos.Shell.launcher" \
                "area = com.rougeos.Shell.column" "menu = com.rougeos.Shell.menu-bar" "switcher = com.rougeos.Shell.switcher" \
                "dock = com.rougeos.Shell.dock" "words = com.rougeos.Shell.words" \
                "questions = com.rougeos.Shell.question" "memory = com.rougeos.Shell.memory" "banners = com.rougeos.Shell.banners" "awake = yes" "apps = yes" "app_menus = yes" "may_lock = yes" "ends = yes" \
                "zones = com.rougeos.Shell.menu-bar com.rougeos.Shell.dock"; do
      found=no
      while IFS= read -r line; do [ "$line" = "$want" ] && found=yes; done < ../../../shell.shell
      [ "$found" = yes ] || { echo "shell.shell: no line '$want'"; exit 1; }
    done

  install-commands:
  - install -Dm755 os-launcher/kit-react "%{install-root}%{bindir}/kit-react"
  - install -Dm644 kit-react.mjs "%{install-root}%{kitdir}/kit-react.mjs"
  - install -Dm644 desktop/apps/shell/package.json "%{install-root}%{appsdir}/shell/package.json"
  - install -Dm644 desktop/apps/shell/dist/app.mjs "%{install-root}%{appsdir}/shell/dist/app.mjs"
  - install -Dm644 -t "%{install-root}%{appsdir}/shell/dist/app.locales" desktop/apps/shell/dist/app.locales/*.json
  # Root's and mode 0644, as the compositor requires of a piece (files in an
  # artifact are root's).
  - install -Dm644 shell.shell "%{install-root}%{datadir}/rouge/shell.d/shell.shell"
  # React, the reconciler and the scheduler are inside every bundle, and the
  # vendored tiwi inside every app's styles (read from esbuild's metafile of
  # a bundle of ours: nothing else from outside our tree is there), and the
  # desktop program's bundle holds Lucide's icons (kit/packages/icons; also
  # the play set's, kit/play.bst, which installs no copy of its own).
  # Our own LICENSE files are kit/node-host.bst's, in the same folder.
  - |
    set -eu
    install -Dm644 kit/packages/style/vendor/tiwi/LICENSE "%{install-root}%{licensedir}/tiwi/LICENSE"
    install -Dm644 kit/packages/icons/LICENSE-lucide "%{install-root}%{licensedir}/lucide/LICENSE"
    for p in react react-reconciler scheduler; do
      install -Dm644 "%{kitbuild}/node_modules/$p/LICENSE" "%{install-root}%{licensedir}/npm/$p/LICENSE"
    done
