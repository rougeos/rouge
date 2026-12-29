# The proxy that stands between a sandboxed app and the message buses
# (xdg-dbus-proxy), with our patch (patches/xdg-dbus-proxy, T2619): a limit
# for each app on its connections, match rules, bus names and calls waiting
# for a reply (os/docs/apps.md, "What an app may have on the message bus").
# The project's own tests, ours among them, run in the build.
#
# Flatpak (rouge/flatpak.bst) takes this one. freedesktop-sdk's
# components/xdg-dbus-proxy.bst is then not in the image: only its Flatpak
# elements depend on it, of which the image has neither (two of them would
# be one file, which stops the build).
#
# Adapted from freedesktop-sdk elements/components/xdg-dbus-proxy.bst at tag
# freedesktop-sdk-26.08.6 (MIT License, Copyright the Freedesktop-SDK
# Developers): the same source, dependencies and option, built as a manual
# element with the commands of BuildStream's meson element and
# freedesktop-sdk's project-wide meson options, as rouge/flatpak.bst is. At
# each freedesktop-sdk update, compare with its element and carry the patch to
# the new version.
kind: manual

build-depends:
# The tests start a bus, which looks up its own user in /etc/passwd.
- freedesktop-sdk.bst:integration/extra-fs.bst
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:components/dbus.bst
- freedesktop-sdk.bst:components/patch.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/glib.bst

sources:
# freedesktop-sdk's own pin.
- kind: git_repo
  url: github:flatpak/xdg-dbus-proxy.git
  track: '*.*.*'
  ref: 0.1.9-0-g72b40c8f6d9d585cfbdb249690724f740d207087
- kind: local
  path: patches/xdg-dbus-proxy
  directory: .rouge-patches

environment:
  JOBS: '%{max-jobs}'
  LTOJOBS: '%{max-jobs}'

environment-nocache:
- JOBS
- LTOJOBS

variables:
  build-dir: _builddir
  # freedesktop-sdk's project-wide meson options (its
  # include/_private/meson-conf.yml).
  meson-global: >-
    --buildtype=plain
    -Dauto_features=enabled
    -Db_pie=true
    -Ddefault_library=shared
    -Db_lto=true
    -Db_lto_threads=${LTOJOBS}
  # freedesktop-sdk's option for its element.
  meson-local: >-
    -Dman=disabled

config:
  configure-commands:
  - |
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
    rm -r .rouge-patches
  - |
    meson setup %{conf-root} %{build-dir} \
      --prefix=%{prefix} \
      --bindir=%{bindir} \
      --sbindir=%{sbindir} \
      --sysconfdir=%{sysconfdir} \
      --datadir=%{datadir} \
      --includedir=%{includedir} \
      --libdir=%{libdir} \
      --libexecdir=%{libexecdir} \
      --localstatedir=%{localstatedir} \
      --sharedstatedir=%{sharedstatedir} \
      --mandir=%{mandir} \
      --infodir=%{infodir} %{meson-global} %{meson-local}
  build-commands:
  - ninja -v -j ${JOBS} -C %{build-dir}
  - meson test -C %{build-dir} --no-rebuild --print-errorlogs
  install-commands:
  - env DESTDIR="%{install-root}" meson install -C %{build-dir} --no-rebuild
  # Its licence file, as freedesktop-sdk's elements install it, under
  # /usr/share/licenses/rouge/xdg-dbus-proxy.
  - |
    %{install-licenses}

public:
  cpe:
    product: xdg-dbus-proxy
