#!/bin/bash
# T2535, a trial that never lands: what Firefox's and Chromium's Flatpaks hold that could hide their buttons.
export XDG_RUNTIME_DIR=/run/user/$(id -u)
flatpak --user remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak --user install -y --noninteractive flathub org.mozilla.firefox >/tmp/i.log 2>&1 || tail -3 /tmp/i.log
flatpak --user info org.mozilla.firefox | grep -E "Version|Commit"
F=$(flatpak --user info -l org.mozilla.firefox)/files
ls -la $F/lib/firefox $F/lib/firefox/defaults $F/lib/firefox/defaults/pref $F/lib/firefox/distribution $F/etc 2>&1
flatpak --user info -m org.mozilla.firefox | grep -A6 "Extension"
rm -rf /tmp/omni; mkdir -p /tmp/omni/{a,b}; cd /tmp/omni
unzip -qo $F/lib/firefox/omni.ja -d a 2>/dev/null; unzip -qo $F/lib/firefox/browser/omni.ja -d b 2>/dev/null
grep -rnE "titlebar-button|titlebar-buttonbox|window-controls|titlebar-close|non-native-titlebar" a/chrome b/chrome --include=*.css | grep -v "windows\|osx" | cut -c1-200 | head -60
for f in $(grep -rlE "moz-window-button-close|titlebar-close" a b --include=*.css); do echo "== $f"; grep -n -B4 -A8 -E "titlebar-close|moz-window-button-close|titlebar-button" $f | head -80; done
mkdir -p "$KIT_JOB_FILES"; cp -r $(grep -rlE "titlebar-button|titlebar-close|window-button" a b --include=*.css) "$KIT_JOB_FILES"/ 2>/dev/null
