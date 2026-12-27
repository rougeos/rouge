#!/bin/bash
# T1844, never to land: what the check measures (test/lists.py --measure) with other values, and with GNOME's own size of text.
F=$(mktemp -d); mkdir -p "$F/config/gtk-3.0"
printf '[Settings]\ngtk-font-name=Inter Variable 9.75\ngtk-xft-dpi=98304\n' >"$F/config/gtk-3.0/settings.ini"
printf '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>/src/kit/fonts/files</dir><cachedir>%s/fonts</cachedir></fontconfig>' "$F" >"$F/fonts.conf"
one() { # NAME POINTS RULE
  printf 'window, popover, tooltip { font-size: %spt; }\n%s\n' "$2" "$3" >"$F/config/gtk-3.0/gtk.css"
  echo "$1: $(XDG_CONFIG_HOME=$F/config FONTCONFIG_FILE=$F/fonts.conf GDK_BACKEND=x11 GDK_SCALE=1 NO_AT_BRIDGE=1 GTK_THEME=Adwaita xvfb-run -a python3 /src/desktop/portal/test/lists.py --measure 2>&1 | tail -1)"
}
one "GNOME's 11 points, no rule" 11 ""
one "13, no rule" 13 ""
for v in "3 3" "4 4" "5 5" "3 6" "4 5" "2 7"; do set -- $v; one "13, $1 above and $2 below" 13 "combobox button cellview { margin-top: -$1px; margin-bottom: -$2px; }"; done
one "13, the wider wording" 13 "combobox cellview { margin-top: -3px; margin-bottom: -3px; }"
