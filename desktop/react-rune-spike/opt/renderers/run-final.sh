#!/usr/bin/env bash
# The final step-3 measurement: rebuild every bundle, then two passes of bench-all.sh (the second
# writes s3-<name>-r2.json). Run inside the machine copy:
#   opt/dev/m.sh opt/dev/with-session.sh opt/renderers/run-final.sh
set -uo pipefail
opt/renderers/build-all.sh
opt/renderers/bench-all.sh
S3_SUFFIX=-r2 opt/renderers/bench-all.sh
