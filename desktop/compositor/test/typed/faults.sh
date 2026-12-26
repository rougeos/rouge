#!/usr/bin/env bash
# TRIAL ONLY (T1594). Each fault put in, to see the line it turns red: nomods (shift, caps and
# layout lose the person's modifiers), all (the bystander is sent keymaps), remember (the typed
# keys' serials are kept as the person's presses).
set -e
export ROUGE_TRIAL_FAULT
for ROUGE_TRIAL_FAULT in "" nomods all remember; do
  echo "== fault: ${ROUGE_TRIAL_FAULT:-none}"
  bash desktop/compositor/test/typed/build.sh full.py --only gtk4 --cases one,shift,caps,layout || true
done
