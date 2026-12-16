#!/bin/bash
# In the macOS test VM: switch VoiceOver on or off with its own shortcut (Fn-Cmd-F5, posted as
# real key events), accept the welcome panel it shows when it starts, and log the change.
#   vo.sh on | off | state
set -u
T="$HOME/rouge-test"; log="$T/results/settings/changes.log"; mkdir -p "$(dirname "$log")"
state() { "$T/tmp/probe" | grep -o 'voiceOver=[a-z]*' | cut -d= -f2; }
case "$1" in
  state) state ;;
  on)
    [ "$(state)" = true ] && { echo on; exit 0; }
    "$T/bin/vmt" keys fn+cmd+f5; sleep 3
    q=$(pgrep -f "VoiceOver Quickstart" || true)
    for p in $q; do "$T/bin/vmt" act "$p" "#Use VoiceOver" AXPress >/dev/null 2>&1; done
    sleep 2; echo "$(date +%T) VoiceOver on (Fn-Cmd-F5)$([ -n "$q" ] && echo ', welcome panel: Use VoiceOver')" >> "$log"; state ;;
  off)
    [ "$(state)" = false ] && { echo off; exit 0; }
    "$T/bin/vmt" keys fn+cmd+f5; sleep 3
    echo "$(date +%T) VoiceOver off (Fn-Cmd-F5)" >> "$log"; state ;;
esac
