#!/usr/bin/env bash
# Step 6: the Text tab in the live window under the system font configuration, with Droid Sans
# Fallback rejected, and (control) with Noto CJK rejected so Korean could only come from Droid.
# (The headless agent renders with its own fixed fonts, so this has to be the window.)
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
. /tmp/exact-session/env
for c in system no-droid-fallback droid-first; do
  "$here/run.sh" stop; sleep 0.5
  export FONTCONFIG_FILE=; [ "$c" = system ] || FONTCONFIG_FILE=$here/fonts/$c.conf
  if [ "$c" = system ]; then "$here/run.sh" demo >/dev/null
  else "$here/run.sh" demo FONTCONFIG_FILE=$here/fonts/$c.conf >/dev/null; fi
  sleep 3
  "$here/input.sh" click 268 24; sleep 1
  grim -g '0,250 700x120' "$here/../results/step6-korean-$c.png"
  echo "$c: $(FONTCONFIG_FILE=${FONTCONFIG_FILE:-} EXACT_SMOKE=1 timeout 60 $(cat ~/exact-spike/apps/demo/.bin) 2>&1 | grep -o "fonts [^;]*")"
done
"$here/run.sh" stop
