#!/usr/bin/env bash
# Builds every step-3 bundle into dist-opt/ and writes size reports to opt/results/.
# Run inside the machine copy (through opt/dev/m.sh). Needs `npm install` in opt/renderers once.
set -euo pipefail
mkdir -p opt/results
node opt/dev/build-opt.mjs                                   # the React baseline: dist-opt/app.mjs
node opt/renderers/build.mjs --renderer react --report opt/results/s3-size-react.json
node opt/renderers/build.mjs --renderer react --no-memo --report opt/results/s3-size-react-nomemo.json
node opt/renderers/build.mjs --renderer react --compiler --report opt/results/s3-size-react-rc.json --compiler-log opt/results/s3-compiler-log-memo.json
node opt/renderers/build.mjs --renderer react --compiler --no-memo --report opt/results/s3-size-react-rc-nomemo.json --compiler-log opt/results/s3-compiler-log-nomemo.json
node opt/renderers/build.mjs --renderer preact --report opt/results/s3-size-preact.json
node opt/renderers/build.mjs --renderer solid --report opt/results/s3-size-solid.json
