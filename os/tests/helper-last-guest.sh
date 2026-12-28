#!/bin/bash
# Guest side of G3's step on the end of a Flatpak app (T2292): the program that
# carries its bus messages (xdg-dbus-proxy, in the app's scope) is there until
# the app has ended. Run as the signed-in user, with the session's bus:
#
#   helper-last-guest.sh APP     APP is the tests' Flatpak app (flatpak-repo.sh)
#
# The app asks the bus something at its start, and again half a second after it
# got SIGTERM. Its scope is stopped, as at a sign-out; then, started again, the
# app alone is ended by SIGKILL (flatpak kill). Prints lines name=value.
app=$1
said=$HOME/apps/$app/data/helper-last
inside='said=$XDG_DATA_HOME/helper-last
ask() {
  if gdbus call --session --timeout 2 --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
      --method org.freedesktop.DBus.GetId >/dev/null 2>&1; then echo answered; else echo none; fi
}
# Waits without starting a program: a stop also signals what starts while it
# sends its signals.
exec 9<> <(:)
trap "read -t 0.5 -u 9; ask > \$said.end; exit 0" TERM
ask > "$said.start"
while :; do read -t 0.1 -u 9; done'

start() {
  rm -f "$said.start" "$said.end"
  systemd-run --user --quiet --collect --unit="helper-last-$1.service" flatpak run --command=bash "$app" -c "$inside"
  for _ in $(seq 300); do [ -s "$said.start" ] && break; sleep 0.1; done
  scope=$(systemctl --user list-units --type=scope --no-legend --plain "app-flatpak-$app-*.scope" | awk '{ print $1; exit }')
  pids=$(cat "/sys/fs/cgroup$(systemctl --user show -P ControlGroup "$scope")/cgroup.procs" 2>/dev/null)
  echo "$1_start=$(cat "$said.start" 2>/dev/null)"
  echo "$1_programs=$(for p in $pids; do cat "/proc/$p/comm" 2>/dev/null; done | tr '\n' ' ')"
}
# How many of the scope's processes are still there, once none is or after 5 s.
left() {
  for _ in $(seq 50); do
    n=0
    for p in $pids; do [ -d "/proc/$p" ] && n=$((n + 1)); done
    [ "$n" = 0 ] && break
    sleep 0.1
  done
  echo "$n"
}

start stop
t=${EPOCHREALTIME/./}
systemctl --user stop "$scope"
echo "stop_ms=$(((${EPOCHREALTIME/./} - t) / 1000))"
echo "stop_end=$(cat "$said.end" 2>/dev/null)"
echo "stop_left=$(left)"

start kill
flatpak kill "$app"
echo "kill_left=$(left)"
systemctl --user stop "app-flatpak-$app-*.scope" 2>/dev/null
rm -f "$said.start" "$said.end"
