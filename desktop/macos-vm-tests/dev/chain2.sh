#!/bin/bash
# In the macOS test VM: the second round of visible-window steps (see chain.sh), each with its log.
#   chain2.sh STEP...   steps: text2 ime2 runetrace nested hmr-react hmr-nsh
T="$HOME/rouge-test"; cd "$T" || exit 1
. dev/vm-env.sh
for s in "$@"; do
  if "$T/tmp/probe" | grep -q 'locked=1'; then echo "$(date +%T) screen locked: stopped before $s"; exit 2; fi
  echo "$(date +%T) start $s"
  case $s in
    text2) ONLY="multi|NSH" dev/text-run.sh ;;
    ime2) dev/ime2.sh ;;
    runetrace)
      for m in rune-scroll rune-bounce; do for g in drag-top flick-top flick-mid wheel-down key-pagedown; do
        for r in 1 2 3; do python3 dev/rune_trace.py "$m" "$g" "$r"; done; done; done ;;
    nested) python3 dev/nested.py ;;
    nested2) python3 dev/nested.py ;;
    hmr-react) python3 dev/hmr_vm.py react ;;
    hmr-nsh) python3 dev/hmr_vm.py nsh ;;
    perf2) python3 dev/perf2.py ;;
    hmr-nsh2) python3 dev/hmr_nsh_remount.py ;;
    text3) TAG=3 ONLY="NSTextView" dev/text-run.sh ;;
    runeship) for g in drag-top flick-top flick-mid wheel-down key-pagedown; do
        for r in 1 2 3; do python3 dev/rune_trace.py rune-scroll "$g" "$r"; done; done ;;
  esac > "logs/step-$s.log" 2>&1
  echo "$(date +%T) end $s ($?)"
  dev/vm-app.sh stop >/dev/null 2>&1
done
echo CHAINDONE
