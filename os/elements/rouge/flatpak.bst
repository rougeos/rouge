# Flatpak, with our patches (decision D108, specs/03-app-model.md section
# 4.4), applied in order: 0001, each app's data where FLATPAK_APP_DATA_DIR
# says (the session sets it to the user's apps/<id>), and the system's
# overrides applied to apps of the user's own installation; 0002, the
# host's GNUPGHOME and history-file variables not passed into the sandbox;
# 0003, a ceiling on what any app may be granted, read from the image
# (os/docs/flatpak-ceiling.md, task T277); 0004, no start of an app that
# got no scope of its own (os/docs/service.md, task T686); 0005, an app sees
# only its own folders of apps/<id>, with cache, tmp and reserved as
# subvolumes that a snapshot leaves out (os/docs/apps.md, tasks T756 and
# T2062); 0006, what an app would get here, told before it is installed
# (os/docs/flatpak-ceiling.md, task T782); 0007, the ids kept for the image's
# own apps, and which D-Bus service files an app exports (os/docs/apps.md,
# task T527); 0008, the folder around a single file of the config directory
# made in the app's own, so that the two GTK style files reach a new app
# (os/docs/flatpak-ceiling.md, task T1188); 0009, an app is not shown the
# person's own font cache and makes its own (task T1176); 0010, the sound
# permission gives the server's socket and no device (task T1740); 0011, a
# running app's build can be set aside a second time (task T1916); 0012, an
# app that is given ~/files is told where the standard folders are (task
# T1958); 0013, an app that may use the graphics card is given the video
# decoder's files too (task T1737, decision D442); 0014, a start waits for the
# person's answer about what the app may do, where the image's ceiling asks for
# one (os/docs/flatpak-ceiling.md, task T1733); 0015, the app's bus proxy
# ignores SIGTERM, so that a stop of the scope does not end it before the app
# (task T2292); 0016, an app's Home is a folder of its own on the disk
# (os/docs/apps.md, task T2297, decision D448); 0017, the apps that share the
# network started through a program that a file names (os/person-net); 0018,
# an app may ask whether it is the person, after their yes, and do nothing
# else with polkit (os/docs/flatpak-ceiling.md, task T2530, D475); 0019, an
# app's /tmp is its tmp folder (task T2546, decision D474); 0020, an app that
# may use X11 gets an X server of its own at each start (os/docs/x11-apps.md,
# task T919, decision D196); 0021, on an account with dev mode an app may ask
# for host commands, and a linked one is given its environments' folders
# (os/services/environments/README.md, task T2356); 0022, before an app's first
# copy starts, lock files that an ended one left in its /tmp are removed (task
# T2802); 0023, an app that names folders of the person's is asked about each
# and given those alone (task T2882); 0024, a linked app is given a SHELL that
# is the environment's at a terminal (task T2970); 0025, an app whose package
# says that it only shows files is forwarded a document for reading alone
# (task T3003, decision D239); 0026, an app with single folders is told where
# each of them is, and not the person's user-dirs.dirs (task T3102). Replaces
# freedesktop-sdk's components/flatpak.bst in the image; nothing of ours or
# of the image's other freedesktop-sdk elements depends on that one (its
# portal frontend comes from rouge/xdg-desktop-portal.bst).
#
# Adapted from freedesktop-sdk elements/components/flatpak.bst at tag
# freedesktop-sdk-26.08.6 (MIT License, Copyright the Freedesktop-SDK
# Developers): the same source, dependencies and options, built as a manual
# element with the commands of BuildStream's meson element and
# freedesktop-sdk's project-wide meson options, so that our project declares
# no new plugin. Changes: the patches, applied before configuring; and no
# system helper (with its bus name, unit, polkit files and user), so polkit
# is no dependency: nothing is installed for the whole machine
# (os/docs/apps.md; os/tools/flatpak-ceiling-lint no-helper checks each
# image). At each freedesktop-sdk update, compare with its element and carry
# the patch to the new version.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:components/bison.bst
- freedesktop-sdk.bst:components/docbook-xsl.bst
- freedesktop-sdk.bst:components/gettext.bst
- freedesktop-sdk.bst:components/gobject-introspection.bst
- freedesktop-sdk.bst:components/libxslt.bst
- freedesktop-sdk.bst:components/patch.bst
- freedesktop-sdk.bst:components/python3-pyparsing.bst
- freedesktop-sdk.bst:components/wayland-protocols.bst
- freedesktop-sdk.bst:components/xmlto.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/appstream.bst
- freedesktop-sdk.bst:components/bubblewrap.bst
- freedesktop-sdk.bst:components/curl.bst
- freedesktop-sdk.bst:components/fuse3.bst
- freedesktop-sdk.bst:components/gpgme.bst
- freedesktop-sdk.bst:components/json-glib.bst
- freedesktop-sdk.bst:components/libarchive.bst
- freedesktop-sdk.bst:components/libseccomp.bst
- freedesktop-sdk.bst:components/libxml2.bst
- freedesktop-sdk.bst:components/ostree.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/xorg-lib-xau.bst
# Ours in place of freedesktop-sdk's (T2619).
- rouge/xdg-dbus-proxy.bst

sources:
# freedesktop-sdk's own pin (its elements/include/flatpak.yml).
- kind: git_repo
  url: github:flatpak/flatpak.git
  track: 1.1[02468]*
  ref: 1.18.6-0-g7a986ba376d9e2fd8857b0afcdf5d171ef733b1f
- kind: local
  path: patches/flatpak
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
  # freedesktop-sdk's options for its flatpak element, and the last one ours.
  meson-local: >-
    -Dgtkdoc=disabled
    -Dsystem_bubblewrap=bwrap
    -Ddconf=disabled
    -Dmalcontent=disabled
    -Dselinux_module=disabled
    -Dtests=false
    -Dsystem_dbus_proxy=xdg-dbus-proxy
    -Dsystem_helper=disabled

config:
  configure-commands:
  - |
    for p in .rouge-patches/*.patch; do
      patch -p1 --no-backup-if-mismatch -i "$p"
    done
    rm -r .rouge-patches
  # A sandbox without the person's network gets `--unshare-net` ahead of
  # Flatpak's own arguments (os/person-net): none of them may take it back.
  - |
    if grep -rn -- '--share-net' common app portal; then exit 1; fi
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
  # Flatpak's session helper owns org.freedesktop.Flatpak and runs a caller's
  # command on the computer. services/environments/environments.bst takes the
  # name (T2355). Without -f: a file that moved stops the build.
  - |
    rm "%{install-root}%{libexecdir}/flatpak-session-helper" \
      "%{install-root}%{indep-libdir}/systemd/user/flatpak-session-helper.service" \
      "%{install-root}%{datadir}/dbus-1/services/org.freedesktop.Flatpak.service"
  # Flatpak's licence files, as freedesktop-sdk's elements install them
  # (its include/install-extra.yml), under /usr/share/licenses/rouge/flatpak.
  - |
    %{install-licenses}

public:
  cpe:
    product: flatpak
