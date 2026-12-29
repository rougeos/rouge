# Task Manager (com.rougeos.TaskManager, apps/task-manager), an app of ours in
# the image (D203; T853), made as apps/settings.bst is (os/docs/apps.md, "An app
# with no background life"): TEST and dev images only for now, as the framework
# it runs on; no --windowless, no start at sign-in, no line in the list of
# system apps.
#
#   /usr/lib/rouge/apps/task-manager/          package.json, dist/app.mjs, its translations and app-id
#   /usr/share/applications/com.rougeos.TaskManager.desktop
#   /usr/share/dbus-1/services/com.rougeos.TaskManager.service
#   /usr/lib/systemd/user/app-com.rougeos.TaskManager.service
#   /usr/share/icons/hicolor/scalable/apps/com.rougeos.TaskManager.svg
# License texts: none. Our app; the framework's npm packages its bundle holds have their texts from kit/launcher.bst, which it needs.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: a9c965b0422a0284e0ef98885ebad8d110f6de03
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
  appid: com.rougeos.TaskManager
  unit: app-com.rougeos.TaskManager.service

environment:
  ESBUILD_BINARY_PATH: '%{kitbuild}/bin/esbuild'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "apps/task-manager.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
    echo "Task Manager and module both at commit $h"
  - node os-launcher/node-modules.mjs . "%{kitbuild}/node_modules"
  # The declaration: the id and a window, and that the app ends with it.
  - |
    node -e '
      const d = JSON.parse(require("fs").readFileSync("apps/task-manager/package.json", "utf8")).kit || {};
      if (d.id !== "%{appid}" || d.hasWindow !== true || d.runsWithoutWindow) {
        console.error("apps/task-manager declares", d); process.exit(1); }
      require("fs").writeFileSync("app-id", d.id + "\n");
      console.log("apps/task-manager declares", JSON.stringify(d));'
  # The build, as apps/files is built.
  - |
    set -eu
    cd apps/task-manager
    node ../../kit/packages/cli/node/cli.mjs build --entry src/main.tsx --out dist/app.mjs --css src/app.css
  # The session files and the icon, by the framework's command, installed as
  # written. Checked: the four names and the lines the session depends on.
  - |
    set -eu
    out=$PWD/session-files
    rm -rf "$out"; mkdir "$out"
    cd apps/task-manager
    node ../../kit/packages/cli/node/cli.mjs service-files --installed "%{appsdir}/task-manager" --out "$out"
    cd "$out"
    got=$(find . -type f | sort | tr '\n' ' ')
    want="./applications/%{appid}.desktop ./dbus-1/services/%{appid}.service ./icons/hicolor/scalable/apps/%{appid}.svg ./systemd/user/%{unit} "
    [ "$got" = "$want" ] || { echo "service-files wrote '$got', not '$want'"; exit 1; }
    for f in applications/%{appid}.desktop dbus-1/services/%{appid}.service systemd/user/%{unit}; do
      echo "--- $f"; cat "$f"
    done
    has() { while IFS= read -r line; do [ "$line" = "$2" ] && return 0; done < "$1"; echo "$1: no line '$2'"; exit 1; }
    has applications/%{appid}.desktop "X-Rouge-OnBus=true"
    has applications/%{appid}.desktop "Icon=%{appid}"
    has dbus-1/services/%{appid}.service "Name=%{appid}"
    has dbus-1/services/%{appid}.service "SystemdService=%{unit}"
    has systemd/user/%{unit} "Slice=app.slice"
    # One ExecStart: the installed app, and never --windowless.
    n=0 line=""
    while IFS= read -r l; do case "$l" in ExecStart=*) n=$((n + 1)); line=${l#ExecStart=} ;; esac; done < systemd/user/%{unit}
    [ "$n" = 1 ] || { echo "systemd/user/%{unit}: $n ExecStart lines, 1 expected"; exit 1; }
    case " $line " in
      *" --windowless "*) echo "ExecStart has --windowless: $line"; exit 1 ;;
      " %{bindir}/kit-react start --app %{appsdir}/task-manager --bundle %{appsdir}/task-manager/dist/app.mjs "*) ;;
      *) echo "ExecStart does not start the installed Task Manager: $line"; exit 1 ;;
    esac

  install-commands:
  - install -Dm644 apps/task-manager/package.json "%{install-root}%{appsdir}/task-manager/package.json"
  - install -Dm644 apps/task-manager/dist/app.mjs "%{install-root}%{appsdir}/task-manager/dist/app.mjs"
  # A build without its translations fails here (T1921).
  - install -Dm644 -t "%{install-root}%{appsdir}/task-manager/dist/app.locales" apps/task-manager/dist/app.locales/*.json
  - install -Dm644 app-id "%{install-root}%{appsdir}/task-manager/app-id"
  - install -Dm644 session-files/applications/%{appid}.desktop "%{install-root}%{datadir}/applications/%{appid}.desktop"
  - install -Dm644 session-files/dbus-1/services/%{appid}.service "%{install-root}%{datadir}/dbus-1/services/%{appid}.service"
  - install -Dm644 session-files/systemd/user/%{unit} "%{install-root}%{userunits}/%{unit}"
  - install -Dm644 session-files/icons/hicolor/scalable/apps/%{appid}.svg "%{install-root}%{datadir}/icons/hicolor/scalable/apps/%{appid}.svg"
