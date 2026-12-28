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
# stores them once: include/oci-image.yml), and our framework's extension and
# apps (delivery/repo.bst).
#
# An app is in it only when its whole metadata is what its list under
# files/delivery/core/rights says: a new right, or a new app, stops the build.
# License texts: none. It builds nothing: each app and the framework carry theirs in
# their files (delivery/test-app.bst, delivery/framework.bst), and the
# Platform's pieces are the image's own files, whose texts are in it.
kind: manual

sources:
- kind: local
  path: files/delivery/core

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst
# What Flatpak's two triggers for an app's menu entry would run.
- freedesktop-sdk.bst:components/desktop-file-utils.bst
- freedesktop-sdk.bst:components/gtk3.bst
- rouge/flatpak.bst
- filename: delivery/repo.bst
  config:
    location: /delivery/repo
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
  # The files stay the image's own.
  strip-binaries: ''
  core: '%{datadir}/rouge/flatpak/core'

config:
  build-commands:
  - |
    set -eu
    export HOME=$PWD/home
    mkdir -p "$HOME"
    # The framework and the apps as delivery/repo.bst wrote them, with the
    # Platform's three pieces beside them and the list Flatpak installs from.
    cp -a /delivery/repo/repo source
    for d in platform platform-locale platform-gl; do
      flatpak build-export --disable-sandbox --no-update-summary --arch=%{arch} --files=files \
        --timestamp=2011-11-11T11:11:11Z --subject="as built" source /delivery/$d %{platform-branch}
    done
    flatpak build-update-repo source
    apps=$(ostree --repo=source refs | grep '^app/' | sort)
    framework=$(ostree --repo=source refs | grep '^runtime/%{framework-id}/')
    refs="runtime/org.freedesktop.Platform/%{arch}/%{platform-branch}
    runtime/org.freedesktop.Platform.Locale/%{arch}/%{platform-branch}
    runtime/org.freedesktop.Platform.GL.default/%{arch}/%{platform-branch}
    $framework
    $apps"
    ./make-installation "$PWD/core" "$PWD/source" %{arch} $refs
    echo "$framework" | cut -d/ -f4 > framework-branch
    python3 -I check-rights.py rights core %{arch} "$(cat framework-branch)" %{platform-branch}
    # The check refuses, too: one line more in an app's metadata stops it.
    cp -a core red
    app=$(ls red/app | head -1)
    printf '[Context]\nfilesystems=host;\n' >> "red/app/$app/current/active/metadata"
    if python3 -I check-rights.py rights red %{arch} "$(cat framework-branch)" %{platform-branch}; then
      echo "the rights check accepted a line that is on no list"; exit 1
    fi
    rm -rf red

  install-commands:
  - |
    set -eu
    install -d "%{install-root}%{core}"
    cp -a core/. "%{install-root}%{core}/"
    install -Dm644 rouge.conf "%{install-root}%{sysconfdir}/flatpak/installations.d/rouge.conf"
