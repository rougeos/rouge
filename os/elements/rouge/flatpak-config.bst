# How the image's Flatpak (rouge/flatpak.bst) is set up for per-user
# installations in the users' folders (specs/03-app-model.md sections 4.1
# and 5; decisions D34 and D108). The session's variables, which put each
# user's installation and app data in their folder, are the account
# service's (rouge/accounts.bst, 50-rouge-session).
#
# - The global override every app gets (~/user, and not the rest of the
#   home folder), linked at every boot from the system installation's
#   overrides, which our Flatpak applies to the users' installations.
# - The remotes the image names, with their keys: Flathub's file, as
#   freedesktop-sdk pins it (vm/config/flathub.bst), copied under /usr so
#   that its key is verified with the rest of /usr (/etc is writable by
#   root at run time). freedesktop-sdk's copy in /etc/flatpak/remotes.d
#   only reaches the default system installation, where nothing is ever
#   installed.
# - A user service that adds any of those remotes the user's installation
#   lacks, when their session starts (enabled by rouge/presets.bst).
kind: manual

sources:
- kind: local
  path: files/flatpak

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- filename: freedesktop-sdk.bst:vm/config/flathub.bst
  config:
    location: /flathub

depends:
- rouge/flatpak.bst

variables:
  strip-binaries: ''
  userunitdir: '%{indep-libdir}/systemd/user'

config:
  install-commands:
  - install -Dm644 global-override "%{install-root}%{datadir}/rouge/flatpak/overrides/global"
  - install -Dm644 rouge-flatpak.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-flatpak.conf"
  - install -Dm644 /flathub%{sysconfdir}/flatpak/remotes.d/flathub.flatpakrepo "%{install-root}%{datadir}/rouge/flatpak/remotes/flathub.flatpakrepo"
  - install -Dm755 rouge-flatpak-remotes "%{install-root}%{libexecdir}/rouge/flatpak-remotes"
  - install -Dm644 -t "%{install-root}%{userunitdir}" rouge-flatpak-remotes.service
