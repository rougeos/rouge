#!/usr/bin/env bash
# TEMPORARY (T2954): many NAME RENDERER TIMES AT_ONCE
name=$1 renderer=$2 times=$3 at=$4
out=$T/build/t2954/$name; mkdir -p "$out"
seq "$times" | xargs -P "$at" -I{} sh -c "python3 -I test/headless-check.py --renderer $renderer --only app_menu_chosen --target target/checked > $out/{}.log 2>&1 || true"
echo "== $name: $(grep -l '^FAIL.*another window meanwhile' $out/*.log | wc -l) of $times fail at the check; $(grep -l '^FAIL' $out/*.log | wc -l) with any FAIL; $(grep -L '^--- ran 1 steps' $out/*.log | wc -l) did not run"
grep -h '^FAIL' $out/*.log | sed 's/after [0-9.]* s//' | sort | uniq -c
