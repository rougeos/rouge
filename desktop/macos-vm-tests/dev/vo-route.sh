#!/bin/bash
# In the macOS test VM: the fixed VoiceOver route. For each app and screen: open it, click it
# active, VO-Home (first item), then VO-Right N times, recording the caption panel at each stop.
# Output: ~/rouge-test/results/vo/<app>-<screen>/ (s*.png captions, sheet-*.png for reading).
set -u
T="$HOME/rouge-test"
"$T/dev/vo.sh" on
route=${ROUTE:-"rune:basics:16 rune:tasks:30 rune:controls:30 rune:text:45 rune:big:20 \
rune-hosted:tasks:30 rune-hosted:text:50 rune-hosted:controls:45 \
react:basics:30 react:tasks:30 react:text:30 react:big:20 \
nsh:basics:40 nsh:tasks:30 nsh:controls:30 axref:x:20"}
for r in $route; do
  IFS=: read -r app screen n <<<"$r"
  "$T/dev/vm-app.sh" start "$app" "$screen" >/dev/null || { echo "$app $screen: no window"; continue; }
  sleep 1
  out="$T/results/vo/$app-$screen"; rm -rf "$out"
  "$T/dev/vo-walk.sh" "$out" "$n" ctrl+opt+home >/dev/null
  echo "$app $screen: done"
done
"$T/dev/vm-app.sh" stop
