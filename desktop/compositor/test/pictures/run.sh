#!/bin/bash
# See README.md.
cd "$(dirname "$0")" || exit
ulimit -c 0
mkdir -p out
./picture-cost "$@" 2>&1 | tee out/report.txt
code=${PIPESTATUS[0]}; echo "exit $code"; exit "$code"
