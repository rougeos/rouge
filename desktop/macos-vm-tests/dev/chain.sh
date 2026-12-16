#!/bin/bash
# In the macOS test VM: run the visible-window steps one after another (VoiceOver off), each with
# its own log, stopping before a step if the screen reports locked.
#   chain.sh STEP...   steps: text kb ime hosted scroll perf
T="$HOME/rouge-test"; cd "$T" || exit 1
for s in "$@"; do
  if "$T/tmp/probe" | grep -q 'locked=1'; then echo "$(date +%T) screen locked: stopped before $s"; exit 2; fi
  echo "$(date +%T) start $s"
  case $s in
    text) dev/text-run.sh ;;
    kb) dev/kb-tab.sh ;;
    ime) dev/ime-run.sh ;;
    ime2) dev/ime2.sh ;;
    text2) ONLY="multi|NSH" dev/text-run.sh ;;
    hosted) dev/hosted-check.sh ;;
    scroll) dev/scroll-run.sh ;;
    perf) . dev/vm-env.sh; python3 dev/perf.py ;;
  esac > "logs/step-$s.log" 2>&1
  echo "$(date +%T) end $s ($?)"
  dev/vm-app.sh stop >/dev/null 2>&1
done
echo CHAINDONE
