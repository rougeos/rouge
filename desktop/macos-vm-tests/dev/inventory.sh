#!/bin/bash
# In the macOS test VM: what this work left, inside ~/rouge-test and outside it (files created
# since the work started, in the user's Library and home), with sizes. Home paths printed as ~.
since="${1:-2026-12-15 13:00}"
{
  echo "## ~/rouge-test"
  du -sh "$HOME/rouge-test"
  du -sh "$HOME/rouge-test"/* "$HOME/rouge-test"/build/* 2>/dev/null | sort -h | tail -14
  echo "## created outside ~/rouge-test since $since"
  for d in "$HOME" "$HOME/Library/Caches" "$HOME/Library/Application Support" "$HOME/Library/Saved Application State" \
           "$HOME/Library/Preferences" "$HOME/Library/HTTPStorages" "$HOME/Library/WebKit" "$HOME/Library/Containers"; do
    find "$d" -maxdepth 1 -mindepth 1 -newerBt "$since" 2>/dev/null
  done | while read -r f; do echo "$(du -sh "$f" 2>/dev/null | cut -f1)	$(stat -f '%SB' "$f")	$f"; done
} | sed "s#$HOME#~#g"
