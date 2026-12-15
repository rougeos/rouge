#!/bin/sh
# Copies the spike's sources into the Linux machine's work directory (run on the machine that
# holds the checkout). Usage: dev/sync.sh <machine> <directory in the machine>
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
machine=$1 dir=$2
cd "$here"
COPYFILE_DISABLE=1 tar -cf - package.json nsh-react src app/*.tsx app/nsh.json baseline dev 2>/dev/null \
  | orb -m "$machine" bash -c "mkdir -p \$HOME/$dir && cd \$HOME/$dir && tar xf - 2>/dev/null; true"
