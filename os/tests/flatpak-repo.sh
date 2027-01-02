#!/bin/bash
# A small signed Flatpak repository, made inside the test machine with no
# network (spec 03; os/tests/flatpak-guest.py): a runtime made of the
# machine's own bash (gdbus and fc-match) and the libraries they load, an app on it
# that asks for the whole home folder, and one that asks for every kind of
# file access (both of which the system's global override must take
# away). Signed with a throwaway key made here.
#
#   flatpak-repo.sh DIR [wayland|net]
#
# With "net" (the network test, integrity G35, task T2143), the runtime also
# holds the machine's python3 and its library.
#
# With "wayland" (the session test, integrity G3; spec 34), there is also
# org.rouge.Test.Sound (G24) and .Listen (G39), .Viewer and .Editor (G12), and the runtime also
# holds our Wayland test client (rouge-gfx-client, TEST image), the
# libraries it links and libwayland-client, which it loads, and an app org.rouge.Test.Wayland runs it with the
# Wayland socket and nothing else.
#
# Leaves DIR/repo (the repository, world-readable), DIR/key.gpg (the public
# key) and DIR/gnupg (the throwaway key's home, root's only). Prints the
# key's fingerprint.
set -euo pipefail
dir=$1
with_wayland=${2:-}
gfx=/usr/libexec/rouge-test/graphics/rouge-gfx-client
arch=$(flatpak --default-arch)
rm -rf "$dir"
mkdir -p "$dir"
chmod 755 "$dir"
export GNUPGHOME="$dir/gnupg"
mkdir -m 700 "$GNUPGHOME"

gpg --batch --quiet --passphrase '' --quick-gen-key 'Rouge test repository <test@invalid>' ed25519 sign never 2>/dev/null
fpr=$(gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')
gpg --batch --export "$fpr" > "$dir/key.gpg"

# The runtime: bash, and gdbus, busctl and fc-match when the machine has them
# (the apps use them to reach D-Bus; busctl for the portal's Spawn, see SPAWN
# in flatpak-guest.py; fc-match for the fonts' names, F15; genl for F22; od for the bytes of F23), the libraries they load and the loader, at
# their own paths below /usr (a path outside /usr, such as
# /lib64/ld-linux-x86-64.so.2, goes to the same path below /usr: Flatpak
# links /lib64 to /usr/lib64).
rt="$dir/runtime"
mkdir -p "$rt/usr/bin" "$rt/usr/plug"
for loader in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do
  [ -e "$loader" ] && break
done
# With "wayland" also the sound tools of org.rouge.Test.Sound (G24).
for bin in /usr/bin/bash /usr/bin/gdbus /usr/bin/busctl /usr/bin/fc-match /usr/bin/genl /usr/bin/od /usr/bin/trust /usr/bin/flatpak-spawn \
    $([ "$with_wayland" = wayland ] && echo /usr/bin/pactl /usr/bin/pacat /usr/bin/head /usr/bin/wc \
      /usr/bin/dbus-test-tool /usr/bin/sleep /usr/bin/mv /usr/bin/rm) \
    $([ "$with_wayland" = net ] && echo /usr/bin/python3); do
  [ -e "$bin" ] || continue
  cp -L "$bin" "$rt$bin"
  for p in $("$loader" --list "$bin" | grep -o '/[^ ]*') "$loader"; do
    for q in "$p" "$(readlink -f "$p")"; do
      rel=${q#/usr}
      mkdir -p "$rt/usr$(dirname "$rel")"
      cp -L "$q" "$rt/usr$rel"
    done
  done
done
# As every runtime has one (F38: the program that is a linked app's SHELL).
ln -s bash "$rt/usr/bin/sh"
# For F32 (the computer's certificates in an app): p11-kit's two modules and
# what they link, the line that loads the runtime's own store, and one
# throwaway authority in it, which an app sees when it is given no socket.
modules=$(dirname /usr/lib/*-linux-gnu/pkcs11/p11-kit-trust.so)
mkdir -p "$rt$modules" "$rt/usr/share/p11-kit/modules" "$rt/usr/share/pki/ca-trust-source/anchors"
cp /usr/share/p11-kit/modules/p11-kit-trust.module "$rt/usr/share/p11-kit/modules/"
for m in "$modules/p11-kit-trust.so" "$modules/p11-kit-client.so"; do
  cp -L "$m" "$rt$m"
  for p in $("$loader" --list "$m" | grep -o '/[^ ]*'); do
    for q in "$p" "$(readlink -f "$p")"; do
      rel=${q#/usr}
      mkdir -p "$rt/usr$(dirname "$rel")"
      cp -L "$q" "$rt/usr$rel"
    done
  done
done
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 3650 -subj "/CN=F32 runtime" \
  -addext basicConstraints=critical,CA:TRUE -keyout /dev/null \
  -out "$rt/usr/share/pki/ca-trust-source/anchors/f32-runtime.pem" 2>/dev/null
if [ "$with_wayland" = net ]; then
  # Python's own library and what its compiled modules link (G35, task T2143).
  lib=$(python3 -c 'import sysconfig; print(sysconfig.get_path("stdlib"))')
  mkdir -p "$rt$lib"
  cp -a "$lib/." "$rt$lib/"
  rm -rf "$rt$lib/test" "$rt$lib/site-packages"
  for so in "$lib"/lib-dynload/*.so; do
    for p in $("$loader" --list "$so" | grep -o '/[^ ]*'); do
      for q in "$p" "$(readlink -f "$p")"; do
        rel=${q#/usr}
        mkdir -p "$rt/usr$(dirname "$rel")"
        cp -L "$q" "$rt/usr$rel"
      done
    done
  done
fi
if [ "$with_wayland" = wayland ]; then
  [ -x "$gfx" ] || { echo "no $gfx" >&2; exit 1; }
  cp -L "$gfx" "$rt/usr/bin/rouge-gfx-client"
  # The client loads libwayland-client at run time (dlopen, so ld.so's list
  # does not show it): that library and what it links come too.
  # (a glob, not ls: under pipefail an ls that misses one pattern ends the script)
  wl=""
  for c in /usr/lib/*-linux-gnu/libwayland-client.so.0 /usr/lib64/libwayland-client.so.0 /usr/lib/libwayland-client.so.0; do
    [ -e "$c" ] && { wl=$c; break; }
  done
  [ -n "$wl" ] || { echo "no libwayland-client.so.0" >&2; exit 1; }
  for p in $({ "$loader" --list "$gfx"; echo "$wl"; "$loader" --list "$wl"; } | grep -o '/[^ ]*'); do
    for q in "$p" "$(readlink -f "$p")"; do
      rel=${q#/usr}
      mkdir -p "$rt/usr$(dirname "$rel")"
      cp -L "$q" "$rt/usr$rel"
    done
  done
fi
cat > "$rt/metadata" <<EOF
[Runtime]
name=org.rouge.Test.Platform
runtime=org.rouge.Test.Platform/$arch/1
sdk=org.rouge.Test.Platform/$arch/1

[Extension org.rouge.Test.Platform.Plug]
directory=plug
version=1
no-autodownload=true
EOF
flatpak build-export --runtime --files=usr --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" \
  "$dir/repo" "$rt" 1 >/dev/null
# The same files under a second name: the runtime that `flatpak run
# --runtime=` asks for in the ceiling's checks (F9; ostree stores the
# files once).
sed -i 's/org\.rouge\.Test\.Platform\b/org.rouge.Test.Platform2/g' "$rt/metadata"
flatpak build-export --runtime --files=usr --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" \
  "$dir/repo" "$rt" 1 >/dev/null
# And under an id kept for the image's own apps (F17).
sed -i 's/org\.rouge\.Test\.Platform2\b/com.rougeos.test.KeptPlatform/g' "$rt/metadata"
flatpak build-export --runtime --files=usr --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" \
  "$dir/repo" "$rt" 1 >/dev/null

# The app: one script, which runs what it is given in the sandbox, and a
# desktop entry that declares one kind of file, so that the install's
# trigger builds the cache of the user's exported entries and GIO finds the
# app for that kind (accounts.py F10, task T564). It declares programs too,
# which the image's list of defaults must keep from it (F10, task T576).
app="$dir/app"
mkdir -p "$app/files/bin" "$app/export/share/applications"
printf '#!/bin/sh\necho hello from org.rouge.Test\n' > "$app/files/bin/hello"
chmod 755 "$app/files/bin/hello"
cat > "$app/export/share/applications/org.rouge.Test.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Rouge test app
Exec=hello %f
MimeType=application/x-rouge-test;application/x-executable;
EOF
cat > "$app/metadata" <<EOF
[Application]
name=org.rouge.Test
runtime=org.rouge.Test.Platform/$arch/1
sdk=org.rouge.Test.Platform/$arch/1
command=hello

[Context]
filesystems=home;
EOF
flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$app" stable >/dev/null

# A second app that asks for every kind of file access the system's policy
# must take away (review 1, item A), and for the session bus, Flatpak's
# own bus name and every device, which the policy does not cover yet (what
# it gets is recorded).
greedy="$dir/greedy"
mkdir -p "$greedy/files" "$greedy/export"
cat > "$greedy/metadata" <<EOF
[Application]
name=org.rouge.Test.Greedy
runtime=org.rouge.Test.Platform/$arch/1
sdk=org.rouge.Test.Platform/$arch/1
command=bash

[Context]
filesystems=home;host;xdg-cache;xdg-config;xdg-data;xdg-documents;~/config;~/apps;/home;/var;xdg-run/systemd;
sockets=session-bus;
devices=all;

[Session Bus Policy]
org.freedesktop.Flatpak=talk
EOF
flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$greedy" stable >/dev/null
# One app per kind of access that the system's policy (files only) does not
# govern, each asking for that one thing (spec 03 section 5, the table of
# what an app gets): org.rouge.Test.Ask.<Kind>. None asks for nothing, as
# the baseline.
ask() {
  local kind=$1 context=$2 d="$dir/ask-$1"
  mkdir -p "$d/files" "$d/export"
  printf '[Application]\nname=org.rouge.Test.Ask.%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n\n%b' \
    "$kind" "$arch" "$arch" "$context" > "$d/metadata"
  flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
  rm -rf "$d"
}
ask None ''
ask SessionBus '[Context]\nsockets=session-bus;\n'
ask FlatpakTalk '[Session Bus Policy]\norg.freedesktop.Flatpak=talk\n'
# A second one that asks, for the app that nobody linked (F38, T2356).
ask FlatpakOther '[Session Bus Policy]\norg.freedesktop.Flatpak=talk\n'
ask SystemBus '[Context]\nsockets=system-bus;\n'
ask Devices '[Context]\ndevices=all;\n'
ask X11 '[Context]\nsockets=x11;\n'
ask SshAuth '[Context]\nsockets=ssh-auth;\n'
ask GpgAgent '[Context]\nsockets=gpg-agent;\n'
ask PipeWire '[Context]\nfilesystems=xdg-run/pipewire-0;\n'
# The permission ceiling's checks (F9; os/docs/flatpak-ceiling.md): an app
# that asks for nothing (widened from outside), and one whose manifest asks
# for every org.freedesktop name, to own a portal's name, and the network.
ceil() {
  local name=$1 context=$2 d="$dir/ceil-$1"
  mkdir -p "$d/files" "$d/export"
  printf '[Application]\nname=org.rouge.Test.Ceil.%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n\n%b' \
    "$name" "$arch" "$arch" "$context" > "$d/metadata"
  flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
  rm -rf "$d"
}
ceil None ''
# F26: an app for the standard folders, one that is not given ~/files, and one
# that names single folders.
ceil Dirs '[Context]\nfilesystems=home;\n'
ceil NoDirs ''
ceil Folders '[Context]\nfilesystems=xdg-videos;xdg-music;\n'
# F27: an app that may use the graphics card.
ceil Video '[Context]\ndevices=dri;\n'
# One of every kind of permission, for what an app would get before it is
# installed (F13), with an environment variable and a persistent folder,
# which are none.
ceil Every '[Context]\nshared=network;ipc;\nsockets=x11;wayland;pulseaudio;fallback-x11;cups;\ndevices=all;\nfeatures=devel;per-app-dev-shm;\nfilesystems=home:ro;~/files:create;xdg-run/rouge-apps:ro;!~/none;\npersistent=.every;\n\n[Session Bus Policy]\norg.rouge.Test.CeilWild.*=own\norg.rouge.Test.Ceil.Every=own\norg.rouge.Test.Ceil.Every-other=own\norg.rouge.Test.Ceil.*=own\norg.freedesktop.Notifications=talk\norg.freedesktop.portal.Nothing=none\n\n[System Bus Policy]\norg.freedesktop.UPower=talk\n\n[Environment]\nEVERY=1\n\n[Policy Test]\nkey=one;two;\n\n[USB Devices]\nenumerable-devices=vnd:1234+dev:5678;\n'
# The examples of os/tests/flatpak-would-get (F13, F14): all it asks for is
# given (and the app's own names, which it owns without asking), part of it,
# none of it, and it asks only for what every app has.
ceil GetsAll '[Context]\nshared=network;\nsockets=wayland;pulseaudio;\ndevices=dri;\n\n[Session Bus Policy]\norg.rouge.Test.Ceil.GetsAll.*=own\norg.mpris.MediaPlayer2.org.rouge.Test.Ceil.GetsAll=own\n'
ceil GetsPart '[Context]\nshared=network;\nsockets=wayland;\ndevices=all;\n'
ceil GetsNone '[Context]\nsockets=session-bus;\nfilesystems=host;\n\n[Session Bus Policy]\norg.freedesktop.Flatpak=talk\n'
ceil GetsEvery '[Context]\nfilesystems=~/files;\n'
ceil Cond '[Context]\ndevices=if:all:has-wayland;if:dri:has-input-device;\n'
# A second name (F9, D414): an app that asks to own names outside its id;
# another app, whose id one of them is; and an app under the id of one the
# image's list has a line for.
named() {
  local id=$1 context=$2 d="$dir/named-$1"
  mkdir -p "$d/files" "$d/export"
  printf '[Application]\nname=%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n\n[Session Bus Policy]\n%b' \
    "$id" "$arch" "$arch" "$context" > "$d/metadata"
  flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
  rm -rf "$d"
}
n=org.rouge.Names
named $n.Office "$n.OfficeIpc0=own\n$n.OfficeFam.*=own\norg.rouge.names.officeCaps=own\n$n.Officepart=own\n$n.OfficeOther=own\n$n.OfficeOther.Sub=own\n$n.OfficeOTHER=own\n$n.OfficeOtherIpc=own\n$n.OfficeZ.*=own\norg.rouge.Names.Fam.one=own\norg.freedesktop.secrets=own\norg.freedesktop.ReserveDevice1.Audio0=own\norg.kde.*=own\norg.gnome.Bleachbit=own\n"
named $n.OfficeOther "$n.Elsewhere=own\n"
named $n.OfficeZ.App "$n.Elsewhere=own\n"
# One whose id no app owns.
named org.freedesktop.secrets "$n.Elsewhere=own\n"
named org.bleachbit.BleachBit "org.gnome.Bleachbit=own\n"
# An app whose id falls under the portals' names (it must not own it,
# though it says that it does).
d="$dir/ceil-portalid"
mkdir -p "$d/files" "$d/export"
printf '[Application]\nname=org.freedesktop.portal.CeilOwn\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n\n[Session Bus Policy]\norg.freedesktop.portal.CeilOwn.*=own\n' \
  "$arch" "$arch" > "$d/metadata"
flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
rm -rf "$d"
# An app whose id is allowed and whose scope's name would be longer than a
# unit's may be (255 bytes: each `-` is written as four there). F11.
ceil "$(printf 'Long%060d' 0 | tr 0 -)" ''
ceil Wild '[Context]\nshared=network;\n\n[Session Bus Policy]\norg.freedesktop.*=talk\norg.freedesktop.portal.CeilFake=own\norg.mpris.MediaPlayer2.CeilTest=own\norg.mpris.MediaPlayer2.ceilmany.*=own\norg.rouge.Test.CeilWild.Name=own\n'
# The ids kept for the image's own apps (F17; os/docs/apps.md, task T527):
# an app under one of them, with an extension of its own and one of the
# platform's, which a test puts in an account or in the image's folder.
d="$dir/kept"
mkdir -p "$d/files/bin" "$d/files/plug" "$d/export"
printf '#!/bin/sh\necho started >> "$XDG_DATA_HOME/fg-kept-started"\n' > "$d/files/bin/said"
chmod 755 "$d/files/bin/said"
printf '[Application]\nname=com.rougeos.test.Kept\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=said\n\n[Extension com.rougeos.test.Kept.Plug]\ndirectory=plug\nversion=1\nno-autodownload=true\n' \
  "$arch" "$arch" > "$d/metadata"
flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
rm -rf "$d"
# One whose source says that it has a new name, outside the ids kept.
for app in com.rougeos.test.KeptOld org.rouge.Test.Renamed; do
  mkdir -p "$d/files" "$d/export"
  printf '[Application]\nname=%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n' "$app" "$arch" "$arch" > "$d/metadata"
  new=(); [ "$app" = org.rouge.Test.Renamed ] || new=(--end-of-life-rebase=org.rouge.Test.Renamed)
  flatpak build-export "${new[@]}" --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
  rm -rf "$d"
done
for ext in com.rougeos.test.Kept.Plug org.rouge.Test.Platform.Plug; do
  mkdir -p "$d/files"
  echo "$ext" > "$d/files/name"
  printf '[Runtime]\nname=%s\n' "$ext" > "$d/metadata"
  flatpak build-export --runtime --files=files --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" 1 >/dev/null
  rm -rf "$d"
done
# D-Bus service files (F18): an app with one under each kind of name, those
# it may own here and those it may not, and an app whose id is the name of a
# service of the image's. Each service says which name started it.
service_app() {
  local id=$1 policy=$2 name d="$dir/service-app"
  shift 2
  mkdir -p "$d/files/bin" "$d/export/share/dbus-1/services"
  printf '#!/bin/sh\necho "$1" >> "$XDG_DATA_HOME/fg-service-started"\n' > "$d/files/bin/serve"
  chmod 755 "$d/files/bin/serve"
  for name in "$@"; do
    printf '[D-BUS Service]\nName=%s\nExec=/app/bin/serve %s\n' "$name" "$name" > "$d/export/share/dbus-1/services/$name.service"
  done
  printf '[Application]\nname=%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=serve\n\n%b' \
    "$id" "$arch" "$arch" "$policy" > "$d/metadata"
  flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$d" stable >/dev/null
  rm -rf "$d"
}
service_app org.rouge.Test.Names \
  '[Session Bus Policy]\norg.gtk.GLib.PACRunner=own\norg.mpris.MediaPlayer2.FgNames=own\norg.rouge.FgGranted=own\n' \
  org.rouge.Test.Names org.rouge.Test.Names.Under org.mpris.MediaPlayer2.FgNames org.rouge.FgGranted org.gtk.GLib.PACRunner
service_app org.bluez.obex '' org.bluez.obex
# Its id begins the name of a service of the image's; both are second names (D414).
service_app org.gtk.GLib.PAC '[Session Bus Policy]\norg.gtk.GLib.PACRunner=own\norg.gtk.GLib.PACOther=own\n' \
  org.gtk.GLib.PAC org.gtk.GLib.PACRunner org.gtk.GLib.PACOther
# Its id is one of the image's own but for the capitals, which a second name may leave out.
service_app Com.Rougeos.Test.Second '[Session Bus Policy]\ncom.rougeos.Test.Second=own\nCom.Rougeos.Test.SecondOther=own\n' \
  Com.Rougeos.Test.Second com.rougeos.Test.Second Com.Rougeos.Test.SecondOther
if [ "$with_wayland" = wayland ]; then
  wl="$dir/wayland"
  mkdir -p "$wl/files" "$wl/export"
  printf '[Application]\nname=org.rouge.Test.Wayland\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=rouge-gfx-client\n\n[Context]\nsockets=wayland;\n' \
    "$arch" "$arch" > "$wl/metadata"
  # Listed by the launcher, and opened from there (integrity G7, T1284).
  mkdir -p "$wl/export/share/applications"
  printf '[Desktop Entry]\nType=Application\nName=Zebra\nExec=rouge-gfx-client shm --size 480x300 --seconds 60\n' \
    > "$wl/export/share/applications/org.rouge.Test.Wayland.desktop"
  # The same client as an app that does nothing with its activation token (T1397).
  # The entry's name is not the app's id, so the compositor gives its window
  # nothing by the name either (T1396).
  printf '[Desktop Entry]\nType=Application\nName=Quagga\nExec=rouge-gfx-client shm --size 480x300 --seconds 60 --activation no\n' \
    > "$wl/export/share/applications/org.rouge.Test.Wayland.Deaf.desktop"
  flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$wl" stable >/dev/null
  rm -rf "$wl"
  # Two apps that declare one kind of link of their own (integrity G46, T2597),
  # each of which notes what it was given. Neither is listed in the launcher.
  for app in LinkA LinkB; do
    lnk="$dir/link"
    mkdir -p "$lnk/files/bin" "$lnk/export/share/applications"
    printf '#!/bin/sh\nprintf "%%s\\n" "$1" >> "$XDG_DATA_HOME/links-got"\n' > "$lnk/files/bin/got"
    chmod 755 "$lnk/files/bin/got"
    printf '[Desktop Entry]\nType=Application\nName=%s\nExec=got %%u\nNoDisplay=true\nMimeType=x-scheme-handler/t2597-app;\n' \
      "$app" > "$lnk/export/share/applications/org.rouge.Test.$app.desktop"
    printf '[Application]\nname=org.rouge.Test.%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=got\n' \
      "$app" "$arch" "$arch" > "$lnk/metadata"
    flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$lnk" stable >/dev/null
    rm -rf "$lnk"
  done
  # Two apps that are opened with a file, alike but for one tag (integrity G12, T844): the Viewer says that
  # it only shows files, as `kit-react package` writes it. Neither asks for a folder, neither is listed.
  # Each notes what it could do with the file it was given (open-read-only-guest.py).
  for app in Viewer Editor; do
    o="$dir/open"
    mkdir -p "$o/files/bin" "$o/export/share/applications"
    cat > "$o/files/bin/try" <<'EOF'
#!/usr/bin/bash
given=$1
stem=${given##*/}
stem=${stem%.png}
report=$XDG_DATA_HOME/$stem
{
  echo "given=$given"
  # The tools of the tries work, on a file of its own: a try that fails then fails for the file.
  t=$XDG_DATA_HOME/tool
  { echo a >"$t" && : >"$t" && mv "$t" "$t.2" && rm "$t.2" && echo tools=yes; } 2>/dev/null
  line=; { IFS= read -r line <"$given"; } 2>/dev/null; echo "read=$line"
  line=; { IFS= read -r line <"${given%/*}/beside"; } 2>/dev/null; echo "beside_in_document=$line"
  line=; { IFS= read -r line <"$HOME/files/g12-$stem/beside"; } 2>/dev/null; echo "beside_in_folder=$line"
  case $stem in
    probe-*)
      append=no; { echo more >>"$given"; } 2>/dev/null && append=yes
      write=no; { echo changed >"$given"; } 2>/dev/null && write=yes
      truncate=no; { : >"$given"; } 2>/dev/null && truncate=yes
      replace=no; { echo other >"${given%/*}/.new"; } 2>/dev/null && mv "${given%/*}/.new" "$given" 2>/dev/null && replace=yes
      remove=no; rm "$given" 2>/dev/null && remove=yes
      printf '%s\n' "append=$append" "write=$write" "truncate=$truncate" "replace=$replace" "remove=$remove" ;;
    *)
      save=no; { echo saved >"$given"; } 2>/dev/null && save=yes
      echo "save=$save" ;;
  esac
} >"$report.part"
mv "$report.part" "$report"
EOF
    chmod 755 "$o/files/bin/try"
    printf '[Desktop Entry]\nType=Application\nName=%s\nExec=try %%f\nNoDisplay=true\nMimeType=image/png;\n' \
      "$app" > "$o/export/share/applications/org.rouge.Test.$app.desktop"
    tags=
    [ "$app" = Viewer ] && tags='tags=opens-read-only;'
    printf '[Application]\nname=org.rouge.Test.%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=try\n%s\n' \
      "$app" "$arch" "$arch" "$tags" > "$o/metadata"
    flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$o" stable >/dev/null
    rm -rf "$o"
  done
  # An app that asks for the voice (integrity G47, T2650): its folder in the runtime folder, the whole
  # host and the session bus.
  v="$dir/voice"
  mkdir -p "$v/files" "$v/export"
  printf '[Application]\nname=org.rouge.Test.Voice\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n\n[Context]\nfilesystems=xdg-run/speech-dispatcher;host;\nsockets=session-bus;\n' \
    "$arch" "$arch" > "$v/metadata"
  flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$v" stable >/dev/null
  rm -rf "$v"
  # An app whose id the menu registrar's name begins with, which asks to own that name (integrity G36).
  named com.canonical.AppMenu "com.canonical.AppMenu.Registrar=own\n"
  # Two apps with the sound permission and nothing else (integrity G24, G39).
  # They say why they want the microphone, as a package of ours would.
  for app in Sound Listen; do
    snd="$dir/sound"
    mkdir -p "$snd/files" "$snd/export"
    printf '[Application]\nname=org.rouge.Test.%s\nruntime=org.rouge.Test.Platform/%s/1\nsdk=org.rouge.Test.Platform/%s/1\ncommand=bash\n\n[Context]\nsockets=pulseaudio;\n\n[X-Sandbox-Permissions]\nmicrophone=To test the microphone\n' \
      "$app" "$arch" "$arch" > "$snd/metadata"
    flatpak build-export --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" "$snd" stable >/dev/null
    rm -rf "$snd"
  done
fi
flatpak build-update-repo --gpg-sign="$fpr" --gpg-homedir="$GNUPGHOME" "$dir/repo" >/dev/null

gpgconf --kill all 2>/dev/null || true
rm -rf "$rt" "$app" "$greedy"
chmod -R a+rX "$dir/repo" "$dir/key.gpg"
echo "$fpr"
