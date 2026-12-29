#!/bin/bash
# T2334, a trial for a hosted runner only: which sockets common Flathub apps open after a start.
# Each app runs in a network with a dummy interface only: nothing it sends leaves the runner.
#   os/tools/listen-trial.sh [SECONDS [APPS]]
set -u
wait_s=${1:-60}
out=${OS_JOB_FILES:?on a hosted runner only}
sudo os/tools/ci-apt-install flatpak xvfb dbus-x11 imagemagick >/dev/null
sudo sysctl -q kernel.apparmor_restrict_unprivileged_userns=0
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo

apps="org.mozilla.firefox org.chromium.Chromium com.discordapp.Discord org.telegram.desktop
com.transmissionbt.Transmission org.qbittorrent.qBittorrent com.spotify.Client org.videolan.VLC
org.openttd.OpenTTD net.supertuxkart.SuperTuxKart org.localsend.localsend_app me.kozec.syncthingtk
org.jellyfin.JellyfinServer tv.kodi.Kodi com.visualstudio.code org.libreoffice.LibreOffice
org.mozilla.thunderbird"
[ -z "${2:-}" ] || apps=$2
for a in $apps; do
  flatpak install --user -y --noninteractive flathub "$a" >/dev/null 2>"$out/install-$a.log" || echo "INSTALL-FAILED $a: $(tail -1 "$out/install-$a.log")"
done
df -h / | tail -1

sudo ip netns add t
n() { sudo ip -n t "$@"; }
n link set lo up
n link add eth0 type dummy
n link set eth0 multicast on up
n addr add 192.168.77.2/24 dev eth0
n -6 addr add fd00:77::2/64 dev eth0 nodad
n route add default via 192.168.77.1
n -6 route add default via fd00:77::1

Xvfb :9 -screen 0 1280x800x24 -nolisten tcp >/dev/null 2>&1 &
sleep 2
run_one() { # label app args...
  local label=$1 app=$2; shift 2
  flatpak info --user "$app" >/dev/null 2>&1 || return 0
  echo "== $label"
  flatpak info --user --show-permissions "$app" | grep '^shared=' || echo "shared= (no network)"
  sudo nsenter --net=/run/netns/t sudo -u "$USER" env -i HOME="$HOME" USER="$USER" PATH="$PATH" LANG=C.UTF-8 \
    XDG_RUNTIME_DIR="/run/user/$(id -u)" DISPLAY=:9 \
    dbus-run-session -- flatpak run --user "$app" "$@" </dev/null >"$out/$label.log" 2>&1 &
  local job=$! t0=$SECONDS
  : > "$out/$label.sockets"
  while [ $((SECONDS - t0)) -lt "$wait_s" ]; do
    sudo nsenter --net=/run/netns/t ss -H -tulnp 2>/dev/null |
      awk -v t=$((SECONDS - t0)) '{p=$7; sub(/^users:\(\("/,"",p); sub(/".*/,"",p); print t, $1, $5, p}' >> "$out/$label.sockets"
    sleep 1
  done
  # first sight of each socket, and the last second it was seen
  awk '{k=$2" "$3" "$4; if(!(k in f))f[k]=$1; l[k]=$1} END{for(k in f) print "  " k, "first=" f[k] "s", "last=" l[k] "s"}' "$out/$label.sockets" | sort
  DISPLAY=:9 import -window root -resize 640x400 "$out/$label.png" 2>/dev/null
  echo "  alive=$(flatpak ps --columns=application | grep -cx "$app")"
  flatpak kill "$app" 2>/dev/null
  for p in $(sudo ip netns pids t); do sudo kill -9 "$p" 2>/dev/null; done
  wait "$job" 2>/dev/null
}
for a in $apps; do run_one "$a" "$a"; done
[ -z "${2:-}" ] || { run_one code-wait com.visualstudio.code --wait --disable-gpu; run_one discord-nogpu com.discordapp.Discord --disable-gpu; run_one spotify-nogpu com.spotify.Client --disable-gpu; exit 0; }
# Hosting, asked for on the command line in place of the menu's button.
run_one openttd-host org.openttd.OpenTTD -D
run_one supertuxkart-host net.supertuxkart.SuperTuxKart --lan-server=trial --no-graphics
