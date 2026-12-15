#!/usr/bin/env bash
# Copies the step-3 results from the machine copy into the project, with the machine's absolute
# paths made relative to the spike folder. Run inside the machine copy:  opt/renderers/collect.sh DEST
set -euo pipefail
dest=$1/opt/results
mkdir -p "$dest"
for f in opt/results/s3-*; do
  sed -e "s#$PWD/##g" -e "s#$HOME#~#g" -e "s#$(whoami)#user#g" "$f" >"$dest/$(basename "$f")"
done
ls "$dest" | grep -c '^s3-'
