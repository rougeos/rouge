#!/usr/bin/env bash
# Step 6: right-to-left editing, an input method (fcitx5 Pinyin: pre-edit and candidate window)
# and the Korean rendering check with and without the Droid Sans Fallback font.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/gtk-session/env
A="$here/atctl.py"
res=$here/../results
db=/tmp/gtk-session/demo.sqlite
"$here/ime.sh" start
"$here/run.sh" stop; sleep 0.3
rm -f $db*
"$here/run.sh" gtk-rs-demo GSK_RENDERER=cairo >/dev/null
sleep 3
python3 "$here/sql.py" $db tab text; sleep 0.8
"$here/run.sh" shot step6-text-default-fonts >/dev/null

echo "== right-to-left field: click, Home, type Arabic, Ctrl+Left, type"
# A real click into the field (AT-SPI grab_focus fails in GTK 4.22, and the bounds it reports
# are offset; the position is read from the screenshot at scale 1), then real keys.
"$here/input.sh" click 1700 518
"$here/input.sh" key Home
"$here/input.sh" type " جديد"
"$here/input.sh" key ctrl+Left
"$here/input.sh" type "x"
sleep 0.4
"$A" get gtk-rs-demo rtl-field | jq -c '{id, text}'
"$here/run.sh" shot step6-rtl-edit >/dev/null

echo "== input method: Pinyin in the IME field"
"$here/input.sh" click 1000 684
sleep 0.3
"$here/ime.sh" on
"$here/input.sh" type "nihao"
sleep 0.8
"$here/run.sh" shot step6-ime-preedit >/dev/null
"$here/input.sh" key space
sleep 0.5
"$A" get gtk-rs-demo ime-field | jq -c '{id, text}'
"$here/ime.sh" off
"$here/run.sh" shot step6-ime-committed >/dev/null

echo "== Korean with Droid Sans Fallback rejected by fontconfig"
"$here/run.sh" stop; sleep 0.3
cat > /tmp/gtk-session/fonts.conf <<'EOF'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <include ignore_missing="no">/etc/fonts/fonts.conf</include>
  <selectfont><rejectfont><glob>*/DroidSansFallback*</glob></rejectfont></selectfont>
</fontconfig>
EOF
"$here/run.sh" gtk-rs-demo GSK_RENDERER=cairo FONTCONFIG_FILE=/tmp/gtk-session/fonts.conf >/dev/null
sleep 3
"$here/run.sh" shot step6-text-droid-fallback-rejected >/dev/null
"$here/run.sh" stop
"$here/ime.sh" stop
echo done
