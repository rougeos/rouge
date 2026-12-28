# G28's look (task T1983), run by bash inside whatever is being tried:
# `bash -s UID NAME`, of the other person. It prints one line for each kind of
# thing it could see; app-view-guest.py takes the lines and does not show them.
other=$1 name=$2
hit() { echo "seen $1"; }
call() { busctl --system --timeout=10 "$@" 2>/dev/null; }

for d in /proc/[0-9]*; do
  words=() comm=
  mapfile -d '' -t words 2>/dev/null < "$d/cmdline"
  read -r comm 2>/dev/null < "$d/comm"
  case "${words[*]}" in *g28-sentinel*) hit "other: processes" ;; esac
  case "$comm" in systemd-logind | systemd-journal | rouge-accounts) hit "system: processes" ;; esac
done

[ -d "/sys/fs/cgroup/user.slice/user-$other.slice" ] && hit "other: control groups"
[ -d /sys/fs/cgroup/system.slice ] && hit "system: control groups"

login="org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager"
if said=$(call call $login ListUsers); then
  hit "system: login list"
  [[ $said == *"\"$name\""* ]] && hit "other: login list"
fi

if said=$(call list --no-legend); then
  while read -r bus pid process user rest; do
    [ -n "$bus" ] && hit "system: system bus"
    [ "$user" = "$name" ] && hit "other: system bus"
  done <<< "$said"
fi

manager="org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager"
if said=$(call call $manager ListUnits); then
  hit "system: units"
  [[ $said == *"user@$other.service"* ]] && hit "other: units"
fi
said=$(call call $manager GetUnitProcesses s "user-$other.slice")
[[ $said == *g28-sentinel* ]] && hit "other: unit processes"

while read -r line; do
  [[ $line == *"/run/user/$other/"* ]] && hit "other: sockets"
  [[ $line == */run/systemd/* || $line == */run/dbus/* ]] && hit "system: sockets"
done 2>/dev/null < /proc/net/unix

# A listening port: the other person's program's, and the SSH server's.
while read -r _ here _ state _; do
  [ "$state" = 0A ] || continue
  [[ $here == *:A5BB ]] && hit "other: network"
  [[ $here == *:0016 ]] && hit "system: network"
done 2>/dev/null < /proc/net/tcp

[ -r "/run/systemd/users/$other" ] && hit "other: login files"
compgen -G "/run/user/$other/*" > /dev/null && hit "other: run folder"
compgen -G "/home/$name/*" > /dev/null && hit "other: home"
echo looked
