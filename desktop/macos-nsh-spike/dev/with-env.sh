#!/usr/bin/env bash
# Runs one command inside the contained environment of dev/env.sh: dev/with-env.sh nsh --version
set -euo pipefail
. "$(dirname "$0")/env.sh"
exec "$@"
