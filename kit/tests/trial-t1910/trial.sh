#!/bin/bash
# T1910's trial, never to land: what store apps do when their Home is in memory, refuses to be written, or is a folder of
# their own. Free apps only, as they are published, nothing pressed or typed in them.
#   trial.sh prepare    as root, from outside the container (box.sh on this branch)
#   trial.sh GROUP...   the groups' apps, from the file `groups` beside this one (as ci, in the job's container)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); W=/tmp/t1910
if [ "$1" = prepare ]; then
  dnf -q -y install --setopt=install_weak_deps=False flatpak dbus-daemon dbus-tools sway xorg-x11-server-Xwayland grim ImageMagick pulseaudio >/dev/null 2>&1 || echo "dnf: exit $?"
  rpm -q flatpak bubblewrap sway xorg-x11-server-Xwayland grim pulseaudio
  dbus-uuidgen --ensure; dbus-uuidgen --ensure=/etc/machine-id
  install -d /run/dbus; dbus-daemon --system --fork; ls -l /run/dbus/system_bus_socket
  install -d -m 1777 /tmp/.X11-unix; install -d -o ci $W /var/lib/t1910; chown ci /home; df -h /var/lib/t1910 | tail -1
  exit
fi
[ "$1" != desk ] || export XDG_CURRENT_DESKTOP=sway  # as a session says: some apps end without it
case "$1" in bare|x11|folders|repeat|desk|download|named) export TRIAL=$1; shift ;; esac  # a second chance: started without its launcher, or in an X11 session; or only the Home of its own
export FLATPAK_USER_DIR=/var/lib/t1910/flatpak LANG=C.UTF-8
unset XDG_DATA_HOME XDG_CONFIG_HOME XDG_CACHE_HOME XDG_STATE_HOME
flatpak --user config --set languages en
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
# A codec that is not free comes with the runtimes by itself: not here.
flatpak --user mask org.freedesktop.Platform.openh264 >/dev/null
# No folder of the person's but ~/user, whatever the app asks for.
flatpak --user override --nofilesystem=host:reset --filesystem='~/user'
cat $FLATPAK_USER_DIR/overrides/global
if [ "${TRIAL:-}" = download ] || [ "${TRIAL:-}" = named ]; then  # each browser is opened on a file that this server offers for download
  python3 -c '
import http.server
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"a test download\n" * 1000 if self.path.startswith("/file") else b""
        self.send_response(200 if body else 404); self.send_header("Content-Type", "application/octet-stream"); self.send_header("Content-Length", str(len(body)))
        self.send_header("Content-Disposition", "attachment; filename=\"t1910-download.bin\""); self.end_headers(); self.wfile.write(body)
    def log_message(self, *a): print("served", self.path, flush=True)
http.server.ThreadingHTTPServer(("127.0.0.1", 8099), H).serve_forever()' &
  trap "kill $!" EXIT
fi
# shellcheck disable=SC2046 # one word an app
python3 -B "$here/trial.py" $(for g in "$@"; do sed -n "s/^$g: //p" "$here/groups"; done)
df -h /var/lib/t1910 | tail -1
