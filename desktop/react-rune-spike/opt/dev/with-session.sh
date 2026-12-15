#!/usr/bin/env bash
# Run inside the Linux machine: start a headless sway session at scale 1 (the proof's
# dev/session.sh, with its own state folder), run the given command in it, stop the session.
#   opt/dev/with-session.sh CMD...
set -euo pipefail
here=$(cd "$(dirname "$0")/../.." && pwd)
export SESS_STATE=${SESS_STATE:-$here/sess}
eval "$("$here/dev/session.sh" start 1)"
trap '"$here/dev/session.sh" stop' EXIT
cd "$here"
"$@"
