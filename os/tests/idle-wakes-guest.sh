#!/bin/bash
# The guest half of integrity test IW1 (task T2279): services that wait for a
# folder that is not there wake every 4 seconds to look for it. GLib's file
# monitor does that, in the thread "gmain" (gio/inotify/inotify-missing.c),
# when the folder it is to watch, or the folder of the file, does not exist.
# rouge-watched-folders.conf (tmpfiles.d) makes the folders that exist for
# nothing else; this says that they are there, root's and nobody else's to
# write, and that none of the four wakes on that timer.
units="polkit NetworkManager udisks2 fwupd"

result() { echo "result $1 $2"; }

# The folders each of the four watches that no package brings. A missing one
# is named, so that a red run says which to make.
for d in /etc/NetworkManager/VPN /usr/lib/*-linux-gnu/NetworkManager/VPN \
	/etc/polkit-1/actions /run/polkit-1/actions /run/polkit-1/rules.d \
	/usr/local/share/polkit-1/actions /usr/local/share/polkit-1/rules.d \
	/etc/nvme \
	/var/etc/fwupd /var/lib/fwupd/local.d /usr/share/fwupd/local.d \
	/var/lib/fwupd/metadata/lvfs /var/lib/fwupd/metadata/lvfs-testing /var/lib/fwupd/metadata/lvfs-embargo; do
	# Owner and mode of the folder itself. 755: its owner alone writes there.
	is=$(stat -L -c '%U %a' "$d" 2>/dev/null)
	echo "folder $d: ${is:-missing}"
	case $is in
	"root 755" | "root 750" | "root 700") ;;
	*) echo "bad-folder $d" ;;
	esac
done >/run/iw1-folders
cat /run/iw1-folders
if grep -q '^bad-folder ' /run/iw1-folders; then result folders no; else result folders yes; fi

systemctl start $units 2>&1
# Each has read its files by now; what is still read is told to it, not looked for.
sleep 45

# The voluntary context switches of the "gmain" thread of a unit's main process.
switches() {
	pid=$(systemctl show -p MainPID --value "$1.service")
	[ "$pid" -gt 0 ] 2>/dev/null || return 1
	for t in /proc/"$pid"/task/*; do
		if [ "$(cat "$t/comm" 2>/dev/null)" = gmain ]; then
			echo "$pid $(awk '/^voluntary_ctxt_switches/ { print $2 }' "$t/status")"
			return 0
		fi
	done
	return 1
}

declare -A before
for u in $units; do before[$u]=$(switches "$u"); done
sleep 20
for u in $units; do
	after=$(switches "$u")
	# No thread, or another process than 20 s ago, says nothing: not a pass.
	if [ -z "${before[$u]}" ] || [ -z "$after" ] || [ "${before[$u]% *}" != "${after% *}" ]; then
		echo "$u: no gmain thread of one process over the 20 s (before '${before[$u]}', after '$after')"
		result "$u" no
		continue
	fi
	woke=$((${after#* } - ${before[$u]#* }))
	echo "$u: its gmain thread woke $woke times in 20 s"
	# A 4 s timer makes 5. Two leaves room for a word about a real change.
	if [ "$woke" -le 2 ]; then result "$u" yes; else result "$u" no; fi
done
