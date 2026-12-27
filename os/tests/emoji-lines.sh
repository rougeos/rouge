#!/bin/bash
# Run as the signed-in person, in their session (integrity G7, task T131): a line
# with an emoji and one without, for a picture, as two file names that Files
# shows and as the text of a GTK window.
#
#   emoji-lines.sh FOLDER
set -eu
plain='A line without an emoji'
party='A line with an emoji 🎉'
mkdir -p "$1"
touch "$1/$plain" "$1/$party"
busctl --user --timeout=30 call com.rougeos.Files /com/rougeos/Files org.freedesktop.Application Open 'asa{sv}' 1 "file://$1" 0
sleep 3
systemd-run --user --quiet --collect --slice=app.slice --setenv=GTK_CSD=0 --unit=app-org.gnome.Zenity@7e58.service \
  -- /usr/bin/zenity --info --title Emoji --text "$plain"$'\n'"$party"
