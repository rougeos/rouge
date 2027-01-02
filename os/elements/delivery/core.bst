# The image's own app installation (tasks T515, T527; decision D191;
# os/docs/app-delivery.md, "The image's own installation"): the apps that come
# with the system, sandboxed, in /usr/share/rouge/flatpak/core, which
# /etc/flatpak/installations.d names "rouge". Read-only with the rest of /usr,
# and replaced by an update of the OS. In the TEST/dev image only, as long as
# the framework is (os/files/product-absent).
#
# What it holds, all from our own build, nothing downloaded: freedesktop-sdk's
# Platform, its translations and its graphics drivers at our pin (its own
# flatpak-images elements, so their files are the image's, and the image step
# stores them once: include/oci-image.yml), our framework's extension and
# apps (delivery/repo.bst: Software and the TEST app), Notes
# (delivery/notes.bst), Terminal (delivery/terminal.bst), Preview
# (delivery/preview.bst), and Cosmos
# (delivery/cosmos.bst) with the web engine's extension (delivery/web-engine.bst).
# Those two are not in delivery/repo.bst: the engine is not our build of
# Chromium yet. It is on the TEST/dev image only (D570), never on a product
# image. Its pages are shut in by the engine's own protection through a helper
# (delivery/zypak.bst, T2783).
#
# An app is in it only when its whole metadata is what its list under
# files/delivery/core/rights says: a new right, or a new app, stops the build.
# License texts: it builds nothing. Each app and the framework carry theirs in
# their files (delivery/test-app.bst, delivery/framework.bst), and the
# Platform's pieces are the image's own files, whose texts are in it. The web
# engine's two, its licence and Chromium's credits, are also put in the image's
# own list, /usr/share/licenses/rouge-web-engine (D570).
#
# A script element, for one reason: its root can be written. Our Flatpak puts an
# app under one of our ids in the image's installation and nowhere else (patch
# 0007: the path is compiled in), so the installation is made at its own path,
# /usr/share/rouge/flatpak/core, in the sandbox, and then copied out.
kind: script

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst
# What Flatpak's two triggers for an app's menu entry would run.
- freedesktop-sdk.bst:components/desktop-file-utils.bst
- freedesktop-sdk.bst:components/gtk3.bst
- rouge/flatpak.bst
# It checks what each app says of its settings (D578), by the reader that the
# computer has (os/docs/apps-service.md, "Settings of our own apps").
- services/apps/apps.bst
# The loaders with which gdk-pixbuf reads an SVG: Flatpak's export checks
# Cosmos's icon.
- freedesktop-sdk.bst:components/glycin.bst
# The ids that only the image's apps may use, which our Flatpak reads: without
# the list it refuses everything, the Platform too.
- rouge/flatpak-config.bst
# The ceiling of the image this installation goes into, which is the TEST/dev
# image's: our Flatpak applies it when it writes what an app exports, and with
# none it drops every D-Bus service file an app carries, the app's own id's
# too. A product image that takes this element names its own ceiling here.
- test/flatpak-ceiling.bst
- filename: delivery/core-files.bst
  config:
    location: /delivery/core-files
- filename: delivery/repo.bst
  config:
    location: /delivery/repo
- filename: delivery/notes.bst
  config:
    location: /delivery/notes
- filename: delivery/terminal.bst
  config:
    location: /delivery/terminal
- filename: delivery/preview.bst
  config:
    location: /delivery/preview
- filename: delivery/cosmos.bst
  config:
    location: /delivery/cosmos
- filename: delivery/web-engine.bst
  config:
    location: /delivery/web-engine
- filename: freedesktop-sdk.bst:flatpak-images/platform.bst
  config:
    location: /delivery/platform
- filename: freedesktop-sdk.bst:flatpak-images/platform-locale.bst
  config:
    location: /delivery/platform-locale
- filename: freedesktop-sdk.bst:flatpak-images/mesa.bst
  config:
    location: /delivery/platform-gl

(@):
- include/delivery.yml

variables:
  core: '%{datadir}/rouge/flatpak/core'

config:
  commands:
  - |
    set -euo pipefail
    mkdir -p /tmp /var/tmp
    cd "$(mktemp -d)"
    export HOME=$PWD/home
    mkdir -p "$HOME"
    cp -a /delivery/core-files/. .
    test ! -e "%{core}"
    test -s /usr/share/rouge/flatpak/ceiling || { echo "no ceiling in this build: every app's service file would be dropped"; exit 1; }
    # The framework and the apps as delivery/repo.bst wrote them, with the
    # Platform's three pieces beside them and the list Flatpak installs from.
    cp -a /delivery/repo/repo source
    for d in platform platform-locale platform-gl; do
      flatpak build-export --disable-sandbox --no-update-summary --arch=%{arch} --files=files \
        --timestamp=2011-11-11T11:11:11Z --subject="as built" source /delivery/$d %{platform-branch}
    done
    # Notes, Terminal, Preview, Cosmos and the web engine, each under the branch its element says. As in
    # delivery/repo.bst, which says why: a stand-in for bwrap, for the export's
    # check of the icon alone.
    mkdir bin
    printf '#!/bin/sh\necho "bwrap: No permissions to create a new namespace" >&2\nexit 1\n' > bin/bwrap
    chmod 755 bin/bwrap
    for d in notes terminal preview cosmos web-engine; do
      PATH="$PWD/bin:$PATH" flatpak build-export --disable-sandbox --no-update-summary --arch=%{arch} --files=files \
        --timestamp=%{app-date} --subject="as built" source /delivery/$d "$(cat /delivery/$d/branch)"
    done
    flatpak build-update-repo source
    # No grep in this sandbox: the shell picks them.
    all=$(ostree --repo=source refs | sort)
    apps= framework= engine=
    for r in $all; do
      case "$r" in
        app/*) apps="$apps $r" ;;
        runtime/%{framework-id}/*) framework=$r ;;
        runtime/%{web-engine-id}/*) engine=$r ;;
      esac
    done
    [ -n "$apps" ] && [ -n "$framework" ] && [ -n "$engine" ] || { echo "no app, no framework or no web engine in the repository:"; echo "$all"; exit 1; }
    refs="runtime/org.freedesktop.Platform/%{arch}/%{platform-branch}
    runtime/org.freedesktop.Platform.Locale/%{arch}/%{platform-branch}
    runtime/org.freedesktop.Platform.GL.default/%{arch}/%{platform-branch}
    $framework
    $engine
    $apps"
    ./make-installation "%{core}" "$PWD/source" %{arch} $refs
    # Every service file an app carries is exported: it is what starts the app by
    # its name. (Our packaged apps carry none today.)
    for r in $apps; do
      ostree --repo=source ls -R "$r" > listing
      while read -r _ _ _ _ path; do
        case "$path" in
          /export/share/dbus-1/services/*.service)
            test -f "%{core}/exports/${path#/export/}" || { echo "$r: ${path##*/} is not exported"; exit 1; }
            echo "exported: ${path##*/}" ;;
        esac
      done < listing
    done
    echo "$framework" | cut -d/ -f4 > framework-branch
    python3 -I check-rights.py rights "%{core}" %{arch} "$(cat framework-branch)" %{platform-branch}
    # The check refuses, too: one line more in an app's metadata stops it.
    mkdir red
    cp -a "%{core}/app" red/
    app=$(ls red/app | head -1)
    printf '[Context]\nfilesystems=host;\n' >> "red/app/$app/current/active/metadata"
    # It has to stop, and for this line: a check that could not run fails too.
    status=0
    said=$(python3 -I check-rights.py rights red %{arch} "$(cat framework-branch)" %{platform-branch}) || status=$?
    case "$status $said" in
      "1 $app asks for what its list does not have: [Context] filesystems=host;") echo "refused, as it must: $said" ;;
      *) echo "the rights check did not refuse the added line (status $status): $said"; exit 1 ;;
    esac
    # And an app with no name (T2851): the same, with the key of its name gone
    # from what Flatpak wrote of it.
    rm -r red
    mkdir red
    cp -a "%{core}/app" red/
    python3 -I -c 'import sys; p = sys.argv[1]; d = open(p, "rb").read(); open(p, "wb").write(d.replace(b"appdata-name\0", b"appdata-nom?\0"))' \
      "red/app/$app/current/active/deploy"
    status=0
    said=$(python3 -I check-rights.py rights red %{arch} "$(cat framework-branch)" %{platform-branch}) || status=$?
    case "$status $said" in
      "1 $app has no name: no catalogue entry in its files") echo "refused, as it must: $said" ;;
      *) echo "the check did not refuse the app with no name (status $status): $said"; exit 1 ;;
    esac
    # What each app says of its settings (D578), read strictly: a key or a kind
    # of row that this build does not know stops it.
    check=%{libexecdir}/rouge-apps/rouge-apps
    "$check" --check-settings "%{core}"/app/*/current/active
    mkdir -p red-settings/files/share/rouge
    printf '{"version":1,"groups":[],"command":"/app/bin/other"}' > red-settings/files/share/rouge/settings.json
    status=0
    said=$("$check" --check-settings red-settings 2>&1) || status=$?
    case "$status $said" in
      "1 red-settings: broken: "*command*) echo "refused, as it must: $said" ;;
      *) echo "the check of settings did not refuse the bad description (status $status): $said"; exit 1 ;;
    esac
    install -d "%{install-root}%{core}"
    cp -a "%{core}/." "%{install-root}%{core}/"
    install -Dm644 rouge.conf "%{install-root}%{sysconfdir}/flatpak/installations.d/rouge.conf"
    for f in LICENSE.txt CREDITS.html; do
      to="%{install-root}%{datadir}/licenses/rouge-web-engine/$f"
      install -Dm644 "/delivery/web-engine/files/share/licenses/cef/$f" "$to"
      [ -s "$to" ] || { echo "the web engine's $f is empty"; exit 1; }
    done
