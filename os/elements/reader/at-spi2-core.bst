# at-spi2-core 2.62.2: the library over which programs tell what they show,
# and over which the screen reader takes its keys (task T2423).
#
# freedesktop-sdk 26.08.6 has 2.54.0, which is too old twice: its library
# cannot ask a Wayland compositor for keys (org.freedesktop.a11y.
# KeyboardMonitor came with 2.55.90), and Orca 51.2 asks for 2.58.6. So this
# one is laid over theirs, file for file, in every image that has the reader:
# it depends on theirs, to be staged after it, and may write over its files.
# Theirs is not patched, and what was built against it stays built.
#
# Built as theirs is (elements/components/at-spi2-core.bst, MIT License,
# Copyright the Freedesktop-SDK Developers): no X11. The bus daemon is named,
# so that the newer default (dbus-broker) does not change who runs the bus.
#
# What differs for a program of the image, besides the version
# (os/docs/screen-reader.md): org.a11y.Status says IsEnabled when a program
# listens for events or somebody sets it, no longer from a GSettings key; it
# has no ScreenReaderEnabled; and the launcher has no --a11y option.
#
# LGPL-2.1-or-later.
kind: manual

sources:
- kind: git_repo
  url: gnome:at-spi2-core.git
  track: '*.*[02468].*'
  ref: 2.62.2-0-g8306f40025ca7e766ce4a11fd5b281fbedc826ed

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:components/dbus.bst
- freedesktop-sdk.bst:components/gobject-introspection.bst
# For gi/overrides/Atspi.py, which Orca asks for.
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/libdbus.bst
- freedesktop-sdk.bst:components/libxml2.bst

runtime-depends:
- freedesktop-sdk.bst:components/at-spi2-core.bst

environment:
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  licensedir: '%{datadir}/licenses/rouge-screen-reader/at-spi2-core'

config:
  configure-commands:
  - |
    meson setup _build --buildtype=plain --prefix="%{prefix}" --libdir="%{libdir}" \
      --libexecdir="%{libexecdir}" --sysconfdir="%{sysconfdir}" \
      -Dx11=disabled -Ddefault_bus=dbus-daemon
  build-commands:
  - ninja -C _build -j "${MAXJOBS}"
  install-commands:
  - env DESTDIR="%{install-root}" meson install -C _build
  - install -Dm644 COPYING "%{install-root}%{licensedir}/COPYING"

public:
  bst:
    split-rules:
      devel:
        (>):
        - '%{libdir}/libatk-1.0.so'
        - '%{libdir}/libatk-bridge-2.0.so'
        - '%{libdir}/libatspi.so'
    overlap-whitelist:
    - '/etc/xdg/autostart/at-spi-dbus-bus.desktop'
    - '/usr/include/at-spi-2.0/**'
    - '/usr/include/at-spi2-atk/**'
    - '/usr/include/atk-1.0/**'
    - '/usr/lib/*/girepository-1.0/Atk-1.0.typelib'
    - '/usr/lib/*/girepository-1.0/Atspi-2.0.typelib'
    - '/usr/lib/*/gnome-settings-daemon-3.0/gtk-modules/at-spi2-atk.desktop'
    - '/usr/lib/*/gtk-2.0/modules/libatk-bridge.so'
    - '/usr/lib/*/libatk-1.0.so*'
    - '/usr/lib/*/libatk-bridge-2.0.so*'
    - '/usr/lib/*/libatspi.so*'
    - '/usr/lib/*/pkgconfig/atk-bridge-2.0.pc'
    - '/usr/lib/*/pkgconfig/atk.pc'
    - '/usr/lib/*/pkgconfig/atspi-2.pc'
    - '/usr/lib/debug/**'
    - '/usr/lib/systemd/user/at-spi-dbus-bus.service'
    - '/usr/libexec/at-spi-bus-launcher'
    - '/usr/libexec/at-spi2-registryd'
    - '/usr/share/dbus-1/accessibility-services/org.a11y.atspi.Registry.service'
    - '/usr/share/dbus-1/services/org.a11y.Bus.service'
    - '/usr/share/defaults/at-spi2/accessibility.conf'
    - '/usr/share/gir-1.0/Atk-1.0.gir'
    - '/usr/share/gir-1.0/Atspi-2.0.gir'
    - '/usr/share/locale/*/LC_MESSAGES/at-spi2-core.mo'
