#!/usr/bin/env bash
# Render the app's DOM (from `rouge-style-demo --dump-html`) with a stylesheet in headless
# Chromium, as the visual reference. Runs inside the machine.
#
#   dev/browser-shot.sh BODY.html STYLE.css OUT.png
# (dump with --dark for the dark theme)
set -euo pipefail
body=$1 css=$2 out=$3
page=$(mktemp -d "$HOME/style-spike/page.XXXX")
{
  echo '<!DOCTYPE html><html><head><meta charset="utf-8"><style>'
  cat "$css"
  echo '</style></head><body style="margin:0">'
  # Blitz serialises empty elements as `<div ... />`, which an HTML parser reads as an
  # open tag; expand them (void elements keep the short form).
  perl -pe 's{<(?!(?:input|br|img|hr|meta|link)\b)([a-z0-9]+)((?:\s[^<>]*?)?)\s*/>}{<$1$2></$1>}g' "$body"
  echo '</body></html>'
} > "$page/index.html"
/usr/lib64/chromium-browser/headless_shell --no-sandbox --hide-scrollbars --force-device-scale-factor=1 \
  --window-size=1280,960 --screenshot="$out" "file://$page/index.html" 2>/dev/null
rm -rf "$page"
echo "$out"
