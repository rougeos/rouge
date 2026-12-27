#!/bin/bash
# See README.md.
cd "$(dirname "$0")" || exit
ulimit -c 0
# Nothing of the graphics driver's is left in the person's folder either.
export MESA_SHADER_CACHE_DISABLE=true
mkdir -p out
./picture-cost "$@" 2>&1 | tee out/report.txt
code=${PIPESTATUS[0]}; echo "exit $code"; exit "$code"
