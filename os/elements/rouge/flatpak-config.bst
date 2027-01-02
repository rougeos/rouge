# How the image's Flatpak (rouge/flatpak.bst) is set up for per-user
# installations in the users' folders (specs/03-app-model.md sections 4.1
# and 5; decisions D34 and D108). The session's variables, which put each
# user's installation and app data in their folder, are the account
# service's (rouge/accounts.bst, 50-rouge-session).
#
# - The global override every app gets, linked at every boot from the
#   system installation's overrides, which our Flatpak applies to the
#   users' installations (D108). What every app may reach of the files
#   (decisions D24 and D26, specs/03-app-model.md section 5): ~/files,
#   read-write, and its own folders in apps/<id>, which Flatpak adds
#   itself; and, to read only, the two GTK style files of the person's
#   settings, never their folders (T761, T1188: gtk-3.0 also holds the
#   places saved in the file dialog). Nothing else.
#   `--nofilesystem=host:reset` drops every filesystem entry of the layers
#   below it (the app's own metadata): home, host, the xdg-* names, ~ paths
#   and absolute paths alike. Cancelling
#   entries one by one (`!home;!host`) would leave every other entry an app
#   asks for. The file is written by this build's own Flatpak, so that its
#   syntax is the one that Flatpak reads.
#   And three variables, by which Qt's and KDE's apps take our font and colors
#   (T2534, desktop/portal/docs/gtk-style.md): KDE's theme, its settings asked
#   of the portal, and the folder with our file of them, which a sandbox sees
#   read-only under /run/host/user-share/icons.
# - An override of its own for each app of ours that needs no folder
#   (no-folders.list, T701): the same reset with nothing given back.
#   Flatpak applies a system's overrides for one app after those for all
#   (D108's patch keeps that order), so it takes ~/files away from that app
#   alone. Linked at boot beside the global one.
# - The remotes the image names, with their keys: Flatport's file, which is
#   here, and Flathub's, as
#   freedesktop-sdk pins it (vm/config/flathub.bst), copied under /usr so
#   that its key is verified with the rest of /usr (/etc is writable by
#   root at run time). The image has no source for the whole machine, so
#   not freedesktop-sdk's own copy in /etc/flatpak/remotes.d: nothing is
#   installed there, and a second Flathub would make `flatpak install` in an
#   account ask which of the two is meant, or fail.
# - For a remote that the image keeps in every account (T1600,
#   os/docs/app-delivery.md), its keys once more as a file, keys/<name>.gpg,
#   made here from the remote's own.
# - The order of the sources, the one to prefer first (D459), which rouge-apps
#   reads (os/services/apps/src/sources.rs).
# - A user service that adds any of those remotes the user's installation
#   lacks, when their session starts (enabled by rouge/presets.bst). Our own
#   sources, which carry no key, and those that the image keeps are added and
#   put right by it at each start.
# - The list of what an app gets written in its settings at its first
#   install (D446), which rouge-apps reads (os/services/apps/src/settings.rs).
# - The ids only the image's own apps may use (T527, os/docs/apps.md), read
#   by our Flatpak's patch 0007.
# - Which of them is Software's (T516), for rouge-apps, and which the
#   Terminal's (T2722), for the sessions of the environments, and each one's
#   grant: that service's socket. The grants' folder is made at each boot, so
#   the grant is copied into it then; Flatpak follows no link there. The socket
#   itself comes from an override for that app, linked at boot as the others
#   are: the reset for every app drops what the app's own metadata asks for.
# License texts: none. Our own files (GPL-3.0-only) and Flathub's and Flatport's repository files, which are configuration and carry no license.
kind: manual

sources:
- kind: local
  path: files/flatpak

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
# What the checks below run.
- freedesktop-sdk.bst:components/grep.bst
- freedesktop-sdk.bst:components/sed.bst
- filename: freedesktop-sdk.bst:vm/config/flathub.bst
  config:
    location: /flathub

depends:
- rouge/flatpak.bst

variables:
  strip-binaries: ''
  userunitdir: '%{indep-libdir}/systemd/user'

config:
  build-commands:
  - |
    t="$(mktemp -d)"
    HOME="$t" FLATPAK_USER_DIR="$t/user" FLATPAK_SYSTEM_DIR="$t/system" FLATPAK_CONFIG_DIR="$t/etc" \
      flatpak override --user --nofilesystem=host:reset --filesystem='~/files' \
        --filesystem=xdg-config/gtk-4.0/gtk.css:ro --filesystem=xdg-config/gtk-3.0/gtk.css:ro \
        --env=QT_QPA_PLATFORMTHEME=kde --env=PLASMA_INTEGRATION_USE_PORTAL=1 \
        --env=XDG_CONFIG_DIRS=/run/host/user-share/icons/rouge-look:/app/etc/xdg:/etc/xdg
    cp "$t/user/overrides/global" global-override
    rm -rf "$t"
    cat global-override
    # Exactly the reset, the host entry it implies, ~/files and the two style
    # files, read only, the reset first; and the three variables. Six lines.
    test "$(grep -c . global-override)" = 6
    grep -qx '\[Context\]' global-override
    grep -qx '\[Environment\]' global-override
    grep -qx 'QT_QPA_PLATFORMTHEME=kde' global-override
    grep -qx 'PLASMA_INTEGRATION_USE_PORTAL=1' global-override
    grep -qx 'XDG_CONFIG_DIRS=/run/host/user-share/icons/rouge-look:/app/etc/xdg:/etc/xdg' global-override
    fs="$(sed -n 's/^filesystems=//p' global-override)"
    case "$fs" in '!host:reset;'*) ;; *) echo "the reset is not first: $fs"; exit 1 ;; esac
    test "$(printf '%s' "$fs" | tr ';' '\n' | grep . | LC_ALL=C sort | tr '\n' ' ')" = '!host !host:reset xdg-config/gtk-3.0/gtk.css:ro xdg-config/gtk-4.0/gtk.css:ro ~/files '
  - |
    set -eu
    mkdir own-overrides
    cp rouge-flatpak.conf tmpfiles.conf
    echo "# Our apps that need no folder of the person's (no-folders.list, T701)." >> tmpfiles.conf
    while read -r id; do
      case "$id" in ''|'#'*) continue ;; esac
      t="$(mktemp -d)"
      HOME="$t" FLATPAK_USER_DIR="$t/user" FLATPAK_SYSTEM_DIR="$t/system" FLATPAK_CONFIG_DIR="$t/etc" \
        flatpak override --user --nofilesystem=host:reset "$id"
      cp "$t/user/overrides/$id" "own-overrides/$id"
      rm -rf "$t"
      # The reset and the host entry it implies, and nothing given.
      test "$(grep -c . "own-overrides/$id")" = 2
      grep -qx '\[Context\]' "own-overrides/$id"
      test "$(sed -n 's/^filesystems=//p' "own-overrides/$id" | tr ';' '\n' | grep . | sort | tr '\n' ' ')" = '!host !host:reset '
      echo "L+ /var/lib/flatpak/overrides/$id - - - - %{datadir}/rouge/flatpak/overrides/$id" >> tmpfiles.conf
    done < no-folders.list
    test -n "$(ls own-overrides)"
    cat tmpfiles.conf

  - |
    set -eu
    # For each of them: one id, and a kept one, which the grant is given to by
    # name. What the grant may name is checked here, one line of it.
    names() { sed '1d; /^#/d; /^$/d' "$1"; }
    for app in software terminal; do
      case "$app" in
        software) line=xdg-run/rouge-apps/apps:ro ;;
        terminal) line=xdg-run/rouge-environments/sessions.sock:ro ;;
      esac
      test "$(sed -n 1p "$app")" = "rouge-$app 1"
      id="$(names "$app")"
      test "$(names "$app" | grep -cxE '[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z][A-Za-z0-9_]*){2,}')" = 1
      test "$(names "$app" | grep -c .)" = 1
      names reserved-ids | while read -r name; do case "$id" in "$name" | "$name".*) echo kept ;; esac; done | grep -q kept
      test ! -e "grants/$id"
      install -Dm644 "$app-grant" "grants/$id"
      # The image's file wins at each start of the computer: the grants' folder
      # stays over updates, and C alone would keep an older grant for good. The
      # old one is removed first (--boot --remove), before anyone's session.
      printf '%s\n' "# The grant of the image's $app." \
        "r! /var/lib/rouge/flatpak/grants/$id" \
        "C /var/lib/rouge/flatpak/grants/$id 0644 root root - %{datadir}/rouge/flatpak/grants/$id" >> tmpfiles.conf
      tail -n 3 tmpfiles.conf
      # The grant only raises what the app may have at most, and the override
      # for every app resets what an app asks for itself. So the image gives the
      # socket too, in an override of the app's own, from the grant's one line.
      # The override resets as well: Software shows what strangers wrote, the
      # Terminal what any program prints, and neither needs a file of the
      # person's, so each gets its socket and nothing else.
      socket="$(sed -n 's/^filesystem //p' "$app-grant")"
      test "$socket" = "$line"
      test ! -e "own-overrides/$id"
      t="$(mktemp -d)"
      HOME="$t" FLATPAK_USER_DIR="$t/user" FLATPAK_SYSTEM_DIR="$t/system" FLATPAK_CONFIG_DIR="$t/etc" \
        flatpak override --user --nofilesystem=host:reset --filesystem="$socket" "$id"
      cp "$t/user/overrides/$id" "own-overrides/$id"
      rm -rf "$t"
      test "$(grep -c . "own-overrides/$id")" = 2
      grep -qx '\[Context\]' "own-overrides/$id"
      fs="$(sed -n 's/^filesystems=//p' "own-overrides/$id")"
      case "$fs" in '!host:reset;'*) ;; *) echo "the reset is not first: $fs"; exit 1 ;; esac
      test "$(printf '%s' "$fs" | tr ';' '\n' | grep . | LC_ALL=C sort | tr '\n' ' ')" = "!host !host:reset $socket "
      echo "L+ /var/lib/flatpak/overrides/$id - - - - %{datadir}/rouge/flatpak/overrides/$id" >> tmpfiles.conf
    done

  - |
    set -eu
    # Five words or more in each line, and a card that is one.
    while read -r app card file unless line; do
      case "$app" in ''|'#'*) continue ;; esac
      case "$card" in any|nvidia) ;; *) echo "not a card: $app $card"; exit 1 ;; esac
      test -n "$line" || { echo "not a line: $app $card $file $unless"; exit 1; }
    done < settings

  # The keys of the sources that the image keeps in every account, out of their
  # own files.
  - |
    set -eu
    mkdir keys
    for name in flatport; do
      grep -q '^Url=https://.' "$name.flatpakrepo"
      grep -q '^Title=.' "$name.flatpakrepo"
      # The one spelling of a collection that the account and the service read.
      if [ "$(grep -v '^#' "$name.flatpakrepo" | grep -c 'CollectionID')" != "$(grep -cE '^CollectionID=[A-Za-z0-9._-]+$' "$name.flatpakrepo")" ] ||
        [ "$(grep -c '^CollectionID=' "$name.flatpakrepo")" -gt 1 ]; then
        echo "$name: name its collection once, as CollectionID=NAME and nothing after it"; exit 1
      fi
      # Empty when all its keys are withdrawn, and never without the line.
      grep -q '^GPGKey=' "$name.flatpakrepo"
      sed -n 's/^GPGKey=//p' "$name.flatpakrepo" | base64 -d > "keys/$name.gpg"
      sha256sum "keys/$name.gpg"
    done
  # The order, in the form that rouge-apps reads: with a fault in it no source of
  # others' would be used. No source twice, one line for each that is here, and
  # Flatport's as it is decided (D459, T3093).
  - |
    set -eu
    test "$(head -n1 order)" = 'rouge-sources 1'
    sed '1d; /^#/d; /^$/d' order > order.lines
    if grep -vEx '[a-z-]+( confirmed)?' order.lines; then echo "order: not in its form"; exit 1; fi
    sed 's/ .*//' order.lines > order.names
    test -z "$(sort order.names | uniq -d)"
    for file in keys/*.gpg; do grep -qx "$(basename "$file" .gpg)" order.names; done
    for name in rouge flatport flathub; do grep -qx "$name" order.names; done
    grep -qx 'flatport confirmed' order.lines
    # Before Flathub: a runtime that both have is Flatport's.
    test "$(sed '/^flathub$/q' order.names | grep -cx flatport)" = 1

  install-commands:
  - install -Dm644 settings "%{install-root}%{datadir}/rouge/flatpak/settings"
  - install -Dm644 global-override "%{install-root}%{datadir}/rouge/flatpak/overrides/global"
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/flatpak/overrides" own-overrides/*
  - install -Dm644 reserved-ids "%{install-root}%{datadir}/rouge/flatpak/reserved-ids"
  - install -Dm644 software "%{install-root}%{datadir}/rouge/flatpak/software"
  - install -Dm644 terminal "%{install-root}%{datadir}/rouge/flatpak/terminal"
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/flatpak/grants" grants/*
  - install -Dm644 tmpfiles.conf "%{install-root}%{indep-libdir}/tmpfiles.d/rouge-flatpak.conf"
  - install -Dm644 /flathub%{sysconfdir}/flatpak/remotes.d/flathub.flatpakrepo "%{install-root}%{datadir}/rouge/flatpak/remotes/flathub.flatpakrepo"
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/flatpak/remotes" flatport.flatpakrepo
  - install -Dm644 -t "%{install-root}%{datadir}/rouge/flatpak/keys" keys/*
  - install -Dm644 order "%{install-root}%{datadir}/rouge/flatpak/order"
  # Our own sources, described with no key (D406): none yet, as they have no
  # address. The folder is there for the tests, which stand in for it.
  - install -d "%{install-root}%{datadir}/rouge/flatpak/sources"
  - install -Dm755 rouge-flatpak-remotes "%{install-root}%{libexecdir}/rouge/flatpak-remotes"
  - install -Dm644 -t "%{install-root}%{userunitdir}" rouge-flatpak-remotes.service
