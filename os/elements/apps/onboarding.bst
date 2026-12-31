# The first start's setup (com.rougeos.Onboarding, apps/onboarding), Apps'
# program at the path that rouge-setup-first.service starts (os/docs/setup.md;
# tasks T497, T2944). A piece with no window of its own, built as
# apps/task-manager.bst is, from the same commit as the framework: no session
# files and no app-id, so no folders of an app. TEST and dev images only, as
# the setup and the framework: os/files/product-absent names this element.
#
#   /usr/lib/rouge/apps/onboarding/  package.json, dist/app.mjs, its translations
#                                    (dist/app.locales/) and wallpapers/, five
#                                    pictures, each with its .webp.json
#   /usr/libexec/rouge-setup/program starts it
#
# UNTIL THE PIN MOVES (these lines go with that change): apps/onboarding is not
# in the pinned commit, so this element cannot be built and no stack names it.
# With the pin: name it in oci/test/stack.bst, delete the line of
# test/setup-standin.bst that puts the stand-in at the program's path (two
# elements cannot both have it), and in os/tools/own-elements move it from the
# elements in no image to the cache list.
#
# LATER, not here yet: the part after the first sign-in, a second program of the
# same package: dist/personal.mjs with dist/personal.locales/, and
# /usr/share/rouge/shell.d/personal-setup.shell, made by the framework's CLI
# (`shell-piece ... --bundle dist/personal.mjs`; names on T2946, T2964). A
# bundle reads translations only beside itself under its own name: without
# dist/personal.locales/ that part is in English for everybody, with no error.
# When it is added, check that both folders hold the same languages. The piece
# stays out until Apps says that the program is complete: a new person would
# otherwise see black for up to five seconds.
# License texts: none. Our app and pictures; the framework's npm packages its bundle holds have their texts from kit/launcher.bst, which it needs.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 8c1d063d72e52a0ece979e64adf07a480a46ab63
- kind: local
  path: files/kit-launcher
  directory: os-launcher
- kind: local
  path: files/setup-program
  directory: os-setup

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
# The unit that starts the program, and its user.
- services/setup/setup.bst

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
      echo "apps/onboarding.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "Setup and module both at commit $h"
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  # The declaration: the id, and no window of its own.
  - |
    node -e '
      const d = JSON.parse(require("fs").readFileSync("apps/onboarding/package.json", "utf8")).kit || {};
      if (d.id !== "com.rougeos.Onboarding" || d.hasWindow !== false) {
        console.error("apps/onboarding declares", d); process.exit(1); }
      console.log("apps/onboarding declares", JSON.stringify(d));'
  - |
    set -eu
    cd apps/onboarding
    node ../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  # A translation for each declared language but English, the source's; and the
  # five pictures, each with its .webp.json, and nothing else beside them.
  - |
    node -e '
      const fs = require("fs");
      const stop = (...why) => { console.error(...why); process.exit(1); };
      const names = dir => fs.existsSync(dir) ? fs.readdirSync(dir).sort() : [];
      const d = JSON.parse(fs.readFileSync("apps/onboarding/package.json", "utf8")).kit;
      const want = (d.languages || []).filter(l => l !== "en").map(l => l + ".json").sort().join(" ");
      const got = names("apps/onboarding/dist/app.locales").join(" ");
      if (!want || got !== want) stop("translations: built [" + got + "], declared [" + want + "]");
      const files = names("apps/onboarding/wallpapers");
      const pictures = files.filter(n => n.endsWith(".webp"));
      const paired = pictures.flatMap(n => [n, n + ".json"]).sort();
      if (pictures.length !== 5 || files.join(" ") !== paired.join(" "))
        stop("wallpapers: not five pictures with their .webp.json: [" + files.join(" ") + "]");
      console.log("translations:", got, "and", pictures.length, "pictures");'

  install-commands:
  - install -Dm644 apps/onboarding/package.json "%{install-root}%{appsdir}/onboarding/package.json"
  - install -Dm644 apps/onboarding/dist/app.mjs "%{install-root}%{appsdir}/onboarding/dist/app.mjs"
  - install -Dm644 -t "%{install-root}%{appsdir}/onboarding/dist/app.locales" apps/onboarding/dist/app.locales/*.json
  - install -Dm644 -t "%{install-root}%{appsdir}/onboarding/wallpapers" apps/onboarding/wallpapers/*
  - install -Dm755 os-setup/program "%{install-root}%{libexecdir}/rouge-setup/program"
