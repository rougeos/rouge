# The power modes of the battery menu: power-profiles-daemon, which
# freedesktop-sdk does not have (task T899; os/docs/power-modes.md). Its
# program, its bus and polkit files; the unit is ours (files/power-modes).
# Beside it rouge-lean, our own small program for "balanced" on mains.
# Built with meson, by hand as rouge/flatpak.bst is, so that our project
# declares no new plugin.
kind: manual

sources:
- kind: git_repo
  url: freedesktop:upower/power-profiles-daemon.git
  track: '*.*'
  ref: 0.30-0-g5b4994c8a91290481bef87a5bae95391d0ec677f
- kind: local
  path: files/power-modes
  directory: rouge

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-meson.bst
- freedesktop-sdk.bst:components/systemd.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/glib.bst
- freedesktop-sdk.bst:components/libgudev.bst
- freedesktop-sdk.bst:components/polkit.bst
- freedesktop-sdk.bst:components/upower.bst

config:
  build-commands:
  - |
    meson setup _build --prefix="%{prefix}" --libexecdir="%{libexecdir}" --sysconfdir="%{sysconfdir}" \
      --localstatedir="%{localstatedir}" --buildtype=plain -Db_pie=true --wrap-mode=nodownload \
      -Dsystemdsystemunitdir="%{indep-libdir}/systemd/system" \
      -Dtests=false -Dgtk_doc=false -Dpylint=disabled -Dmanpage=disabled -Dbashcomp=disabled
  - meson compile -C _build
  - gcc ${CPPFLAGS} ${CFLAGS} ${LDFLAGS} -Wall -Werror -o rouge-lean rouge/rouge-lean.c $(pkg-config --cflags --libs libsystemd)

  install-commands:
  - env DESTDIR="%{install-root}" meson install -C _build --no-rebuild
  # The unit is ours, in place of its own.
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge/power-profiles-daemon.service
  - install -Dm644 -t "%{install-root}%{datadir}/dbus-1/system.d" rouge/rouge-power-modes.conf
  - install -Dm644 -t "%{install-root}%{datadir}/polkit-1/rules.d" rouge/10-rouge-power-modes.rules
  - install -Dm644 -t "%{install-root}%{indep-libdir}/udev/rules.d" rouge/60-rouge-power-modes.rules
  - install -d "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants"
  - ln -s ../power-profiles-daemon.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/power-profiles-daemon.service"
  - install -Dm755 rouge-lean "%{install-root}%{libexecdir}/rouge/lean"
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/system" rouge/rouge-lean.service
  - ln -s ../rouge-lean.service "%{install-root}%{indep-libdir}/systemd/system/multi-user.target.wants/rouge-lean.service"
  # The bus does not start it (the unit says why).
  - rm -r "%{install-root}%{datadir}/dbus-1/system-services"
  # Its command, a script on Python's GLib, which the image does not carry.
  - rm "%{install-root}%{bindir}/powerprofilesctl"
  # Its licence (GPL, version 3 or later), as freedesktop-sdk's elements do.
  - |
    %{install-licenses}

public:
  cpe:
    product: power-profiles-daemon
