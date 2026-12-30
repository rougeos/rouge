# The files of the portal front end (xdg-desktop-portal), for
# rouge/xdg-desktop-portal.bst, which changes one line of one of them. In no
# image itself.
#
# Patched (patches/xdg-desktop-portal, T2055, D255, D473): of what an app may
# open, web links and links of an app's own kind alone, and the desktop's
# backend is asked for each. And of several files opened at once, one that
# cannot be saved is given for reading, not left out (T2782).
#
# 1.22.2: the front end's newest release, with its project's repairs, before
# the base brings it. At the next freedesktop-sdk release, compare with what it
# brings (T1693).
#
# Adapted from freedesktop-sdk elements/components/_private/
# xdg-desktop-portal-base.bst at tag freedesktop-sdk-26.08.6 (MIT License,
# Copyright the Freedesktop-SDK Developers): the same dependencies and options,
# built as a manual element with the commands of BuildStream's meson element
# and freedesktop-sdk's project-wide meson options, as rouge/flatpak.bst is.
# Changes: the newer release; the files of its "interfaces" domain (the
# portals' D-Bus files and the .pc file) removed, which the image gets from
# freedesktop-sdk's components/xdg-portal-interfaces.bst (the same files in
# both releases); the licence files under /usr/share/licenses/rouge. No
# run-time dependencies, so that nothing but its own files is staged for the
# element that uses it.
# License texts for: rouge/xdg-desktop-portal.bst
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/flatpak-minimal.bst
- freedesktop-sdk.bst:components/fontconfig.bst
- freedesktop-sdk.bst:components/fuse3.bst
- freedesktop-sdk.bst:components/geoclue-libs.bst
- freedesktop-sdk.bst:components/git.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/libgudev.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/pipewire.bst
- freedesktop-sdk.bst:components/sed.bst

sources:
# The release's tag; libglnx and gvdb as its wrap files name them.
- kind: git_repo
  url: github:flatpak/xdg-desktop-portal.git
  track: '1.*[02468].*'
  ref: 1.22.2-0-g0340706c212713ed76c5303417dea4c6ebd8edca
- kind: git_repo
  url: gnome:libglnx.git
  ref: ff64d52116ae74f0d25e24f089db28921ea171ff
  directory: subprojects/libglnx
- kind: git_repo
  url: gnome:gvdb.git
  ref: c6f2359cc1d00f16e0a0e2527fa0bc1882b8b5ab
  directory: subprojects/gvdb
- kind: local
  path: patches/xdg-desktop-portal
  directory: .rouge-patches

environment:
  JOBS: '%{max-jobs}'
  LTOJOBS: '%{max-jobs}'

environment-nocache:
- JOBS
- LTOJOBS

variables:
  build-dir: _builddir
  license-element-name: xdg-desktop-portal
  # freedesktop-sdk's project-wide meson options (its
  # include/_private/meson-conf.yml).
  meson-global: >-
    --buildtype=plain
    -Dauto_features=enabled
    -Db_pie=true
    -Ddefault_library=shared
    -Db_lto=true
    -Db_lto_threads=${LTOJOBS}
  # freedesktop-sdk's options for its xdg-desktop-portal element.
  meson-local: >-
    -Dtests=disabled
    -Ddocumentation=disabled
    -Dman-pages=disabled

config:
  configure-commands:
  - |
    set -eu
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
    rm -r .rouge-patches
  # freedesktop-sdk's check that libglnx is the one the project asks for.
  - |
    set -eu

    WRAP_FILE="%{build-root}/subprojects/libglnx.wrap"
    test -f "$WRAP_FILE"

    LIBGLNX_REV_NEEDED=$(sed -n 's/^revision[[:space:]]*=[[:space:]]*//p' "$WRAP_FILE")
    LIBGLNX_REV_FOUND=$(git -C subprojects/libglnx rev-parse HEAD)

    if [ "$LIBGLNX_REV_NEEDED" != "$LIBGLNX_REV_FOUND" ]; then
      echo "Error: libglnx revision mismatch!"
      echo "Needed: $LIBGLNX_REV_NEEDED"
      echo "Found:  $LIBGLNX_REV_FOUND"
      exit 1
    fi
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
  install-commands:
  - env DESTDIR="%{install-root}" meson install -C %{build-dir} --no-rebuild
  # What freedesktop-sdk's "interfaces" domain names, which its filter leaves
  # out and another element of the image carries. The other interface files
  # (org.freedesktop.impl.portal.*, the host's) stay, as in its filter.
  - rm "%{install-root}%{datadir}/dbus-1/interfaces/"org.freedesktop.portal* "%{install-root}%{datadir}/pkgconfig/"*.pc
  # Its licence files, as freedesktop-sdk's elements install them (its
  # include/install-extra.yml), under
  # /usr/share/licenses/rouge/xdg-desktop-portal.
  - |
    %{install-licenses}

public:
  cpe:
    product: xdg-desktop-portal
