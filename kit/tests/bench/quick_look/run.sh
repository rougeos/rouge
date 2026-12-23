#!/usr/bin/env bash
# Prints the two commands of the measure, and starts neither: run.sh PHOTO [PHOTO]
# Two photos take a minute and a half. The times are printed by the first command.
set -euo pipefail
[ $# -ge 1 ] && [ $# -le 2 ] || { echo "run.sh PHOTO [PHOTO]: one photo or two" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
photos=$(for p in "$@"; do printf ' %q' "$(realpath "$p")"; done)
cat <<T
1. As the person whose session is on the screen. Wait for its line READY:
   python3 $here/table.py $here/presses$photos

2. As root, within a minute of READY:
   python3 -I $here/keys.py $# > $here/presses

Before another run: rm $here/presses
T
