# Asks the front end for the namespace, says it is listening, and waits for one change.
# Run outside a sandbox and in one: sh ask.sh FOLDER
here=$1
ns=com.rougeos.desktop.keyboard
front="--session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop"
until_line() { i=0; until grep -q "$1" "$2" 2>/dev/null; do i=$((i+1)); [ $i -lt 100 ] || return 1; sleep 0.1; done; }
[ -f /.flatpak-info ] && echo "sandboxed: yes" || echo "sandboxed: no"
# A name no sandbox may reach: refused in one, answered outside.
gdbus call --session --dest org.freedesktop.impl.portal.desktop.rouge --object-path /org/freedesktop/portal/desktop \
  --method org.freedesktop.impl.portal.Settings.Read $ns shortcut-key >/dev/null 2>&1 && echo "backend directly: answered" || echo "backend directly: refused"
: > $here/mon
gdbus monitor --session --dest org.freedesktop.portal.Desktop > $here/mon 2>&1 &
monitor=$!
until_line "is owned" $here/mon || echo "monitor: no first line"
echo "ReadAll: $(gdbus call $front --method org.freedesktop.portal.Settings.ReadAll "['$ns']" 2>&1)"
echo "ReadOne: $(gdbus call $front --method org.freedesktop.portal.Settings.ReadOne $ns shortcut-key 2>&1)"
touch $here/listening
until_line "SettingChanged" $here/mon && echo "signal: $(grep SettingChanged $here/mon)" || echo "signal: NONE"
kill $monitor
