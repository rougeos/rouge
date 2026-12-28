# Files (com.rougeos.Files, apps/files), the first app of ours in the image
# (D203: a plain program of the image, not a Flatpak; T519): the app, the
# three files the session starts it through, its icon, and its start at sign-in with
# no window (D225, points 1 and 2; T518). TEST and dev images only for now,
# as the framework it runs on: os/files/product-absent names this element.
# How an app of ours gets into the image, for the next one: os/docs/apps.md.
#
#   /usr/lib/rouge/apps/files/             package.json (its declaration), dist/app.mjs and app-id,
#                                          by which the launcher gives it its own folders (T756)
#   /usr/share/applications/com.rougeos.Files.desktop
#                                          its desktop entry, DBusActivatable=true, X-Rouge-OnBus=true,
#                                          MimeType=inode/directory. Files alone of ours says the first, as
#                                          it says kit.opensWithin (T1315)
#   /usr/share/dbus-1/services/com.rougeos.Files.service
#                                          the session bus starts it through the user manager
#   /usr/lib/systemd/user/app-com.rougeos.Files.service
#                                          its unit, in app.slice, started with --windowless, ordered
#                                          after graphical-session.target and stopped with it
#   /usr/share/icons/hicolor/scalable/apps/com.rougeos.Files.svg
#                                          its icon, which its entry names (T869)
#   /usr/lib/systemd/user/graphical-session.target.wants/app-com.rougeos.Files.service
#                                          started by the session's target, with no window
#
# Built offline as apps/files/README.md ("Offline build") says, from our
# repository at the commit kit/node-host.bst is pinned to (the bundle talks
# to the native module through its protocol): the workspace prepared with
# the image's resolver and the framework's build tools, then the app's own
# build command. The three session files are written by the framework's
# command (`kit-react service-files`, kit/packages/cli/node/service-files.mjs)
# from the app's declaration, with its icon, and installed unchanged; a fault in what it
# writes is the framework's to fix, not this element's. Files adds no
# outside package: its bundle holds React, the reconciler and the scheduler,
# and kit's icons, whose licences kit/launcher.bst installs.
# License texts: none. Our app; the framework's npm packages its bundle holds have their texts from kit/launcher.bst, which it needs.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: daccc53230c427165214a3260711c8feac887cc2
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

# The launcher (/usr/bin/kit-react), Node and the native module it runs on.
depends:
- kit/launcher.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  appsdir: '%{prefix}/lib/rouge/apps'
  kitbuild: '%{libdir}/rouge-kit-build'
  userunits: '%{prefix}/lib/systemd/user'
  appid: com.rougeos.Files
  unit: app-com.rougeos.Files.service

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "apps/files.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "Files and module both at commit $h"
  # The npm workspace is the repository's root (T244): its package.json
  # lists the framework's packages and apps, and apps/* (Files, and the
  # Settings fixture, which needs only its package.json: apps T559).
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  # What this element is for, read from the declaration: the id, and that
  # the app runs without a window (kit.runsWithoutWindow), which gives its
  # unit --windowless and lets it stay after its last window.
  - |
    node -e '
      const d = JSON.parse(require("fs").readFileSync("apps/files/package.json", "utf8")).kit || {};
      if (d.id !== "%{appid}" || d.hasWindow !== true || d.runsWithoutWindow !== true) {
        console.error("apps/files declares", d); process.exit(1); }
      require("fs").writeFileSync("app-id", d.id + "\n");
      console.log("apps/files declares", JSON.stringify(d));'
  # The build, as the README says it.
  - |
    set -eu
    cd apps/files
    node ../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  # The three session files and the icon, by the framework's command, for where the app
  # is installed, into an empty folder. Only what they must say for the
  # session to start the app as spec 32 and spec 34 ask is checked here
  # (the names, the bus's unit, app.slice, the start with --windowless); the
  # files go in as written.
  - |
    set -eu
    out=$PWD/session-files
    rm -rf "$out"; mkdir "$out"
    cd apps/files
    node ../../kit/packages/cli/node/cli.mjs service-files --installed "%{appsdir}/files" --out "$out"
    cd "$out"
    got=$(find . -type f | sort | tr '\n' ' ')
    want="./applications/%{appid}.desktop ./dbus-1/services/%{appid}.service ./icons/hicolor/scalable/apps/%{appid}.svg ./systemd/user/%{unit} "
    [ "$got" = "$want" ] || { echo "service-files wrote '$got', not '$want'"; exit 1; }
    for f in applications/%{appid}.desktop dbus-1/services/%{appid}.service systemd/user/%{unit}; do
      echo "--- $f"; cat "$f"
    done
    has() { while IFS= read -r line; do [ "$line" = "$2" ] && return 0; done < "$1"; echo "$1: no line '$2'"; exit 1; }
    # For its kit.opensWithin: a caller that waits hears a refused folder
    # (D504). Our own launcher calls the bus by the second line.
    has applications/%{appid}.desktop "DBusActivatable=true"
    has applications/%{appid}.desktop "X-Rouge-OnBus=true"
    has applications/%{appid}.desktop "Icon=%{appid}"
    has dbus-1/services/%{appid}.service "Name=%{appid}"
    has dbus-1/services/%{appid}.service "SystemdService=%{unit}"
    has systemd/user/%{unit} "Slice=app.slice"
    # What Files opens (kit.opens, apps T557): the entry names the kind for
    # GIO and the desktop entries' cache, and a launcher that runs its Exec
    # passes the paths after --files. By parts: the kinds as a set, and one
    # Exec whose start is the launcher's and whose last two words are
    # --files %F, whatever the generator puts between.
    n=0 kinds="" exec=""
    while IFS= read -r l; do
      case "$l" in
        MimeType=*) n=$((n + 1)); kinds=${l#MimeType=} ;;
        Exec=*) exec="$exec${exec:+ | }${l#Exec=}" ;;
      esac
    done < applications/%{appid}.desktop
    [ "$n" = 1 ] || { echo "applications/%{appid}.desktop: $n MimeType lines, 1 expected"; exit 1; }
    case "$kinds" in *";") ;; *) echo "applications/%{appid}.desktop: MimeType=$kinds does not end with ';'"; exit 1 ;; esac
    rest=$kinds got=""
    while [ -n "$rest" ]; do k=${rest%%;*}; rest=${rest#*;}; [ -n "$k" ] && got="$got $k"; done
    [ "$got" = " inode/directory" ] || { echo "applications/%{appid}.desktop: MimeType=$kinds, inode/directory alone expected"; exit 1; }
    case "$exec" in *" | "*|"") echo "applications/%{appid}.desktop: Exec lines '$exec', one expected"; exit 1 ;; esac
    set -- $exec
    [ "${1-} ${2-}" = "%{bindir}/kit-react start" ] || { echo "Exec is not '%{bindir}/kit-react start ...': $exec"; exit 1; }
    app=no last2=""
    prev=""
    for w in "$@"; do
      [ "$prev $w" = "--app %{appsdir}/files" ] && app=yes
      last2="$prev $w"; prev=$w
    done
    [ "$app" = yes ] && [ "$last2" = "--files %F" ] \
      || { echo "Exec lacks --app %{appsdir}/files or does not end with --files %F: $exec"; exit 1; }
    # The unit's start: one ExecStart, the launcher's start of the installed
    # app and its bundle, with --windowless as a whole argument. Other
    # arguments, and their order after `start`, are the generator's (kit T558
    # adds --from-bus).
    n=0 line=""
    while IFS= read -r l; do case "$l" in ExecStart=*) n=$((n + 1)); line=${l#ExecStart=} ;; esac; done < systemd/user/%{unit}
    [ "$n" = 1 ] || { echo "systemd/user/%{unit}: $n ExecStart lines, 1 expected"; exit 1; }
    set -- $line
    [ "${1-} ${2-}" = "%{bindir}/kit-react start" ] || { echo "ExecStart is not '%{bindir}/kit-react start ...': $line"; exit 1; }
    app=no bundle=no windowless=no prev=""
    for w in "$@"; do
      [ "$prev $w" = "--app %{appsdir}/files" ] && app=yes
      [ "$prev $w" = "--bundle %{appsdir}/files/dist/app.mjs" ] && bundle=yes
      [ "$w" = --windowless ] && windowless=yes
      prev=$w
    done
    [ "$app $bundle $windowless" = "yes yes yes" ] \
      || { echo "ExecStart lacks --app %{appsdir}/files, --bundle %{appsdir}/files/dist/app.mjs or --windowless: $line"; exit 1; }
    # The unit's type is the generator's (exec before kit T579, dbus with
    # BusName= since): nothing here asks for one. A BusName= line, when there is
    # one, is the app's id: under Type=dbus a wrong name fails every start.
    n=0
    while IFS= read -r l; do
      case "$l" in BusName=*)
        n=$((n + 1))
        [ "${l#BusName=}" = "%{appid}" ] || { echo "systemd/user/%{unit}: $l, BusName=%{appid} expected"; exit 1; } ;;
      esac
    done < systemd/user/%{unit}
    [ "$n" -le 1 ] || { echo "systemd/user/%{unit}: $n BusName lines, at most 1 expected"; exit 1; }
    # The unit follows the session by its own lines (kit T574): the link
    # below has the session's target start it, and nothing else of ours
    # orders it after the target or stops it with it.
    for want in After PartOf; do
      found=no
      while IFS= read -r l; do [ "$l" = "$want=graphical-session.target" ] && found=yes; done < systemd/user/%{unit}
      [ "$found" = yes ] || { echo "systemd/user/%{unit}: no line $want=graphical-session.target"; exit 1; }
    done

  install-commands:
  - install -Dm644 apps/files/package.json "%{install-root}%{appsdir}/files/package.json"
  - install -Dm644 apps/files/dist/app.mjs "%{install-root}%{appsdir}/files/dist/app.mjs"
  # The app's translations, which the build writes beside its bundle (T1921): a
  # build without them fails here.
  - install -Dm644 -t "%{install-root}%{appsdir}/files/dist/app.locales" apps/files/dist/app.locales/*.json
  - install -Dm644 app-id "%{install-root}%{appsdir}/files/app-id"
  # Root's and 0644, unchanged from what the command wrote.
  - install -Dm644 session-files/applications/%{appid}.desktop "%{install-root}%{datadir}/applications/%{appid}.desktop"
  - install -Dm644 session-files/dbus-1/services/%{appid}.service "%{install-root}%{datadir}/dbus-1/services/%{appid}.service"
  - install -Dm644 session-files/systemd/user/%{unit} "%{install-root}%{userunits}/%{unit}"
  - install -Dm644 session-files/icons/hicolor/scalable/apps/%{appid}.svg "%{install-root}%{datadir}/icons/hicolor/scalable/apps/%{appid}.svg"
  # At sign-in, with no window (D225, point 1): the session's target wants
  # the unit, which itself says that it comes after the target and stops
  # with it, as the desktop's own units do (spec 34, section 3).
  - |
    set -eu
    install -d "%{install-root}%{userunits}/graphical-session.target.wants"
    ln -s "../%{unit}" "%{install-root}%{userunits}/graphical-session.target.wants/%{unit}"
