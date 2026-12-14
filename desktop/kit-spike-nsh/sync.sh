#!/usr/bin/env bash
# Copies the demo into the Linux machine: ~/nsh/apps/demo (TSX with the kit-sqlite nshm) and
# ~/nsh/apps/demots (TSX only, for the prebuilt host: no ext/, no Tasks screen).
#   desktop/kit-spike-nsh/sync.sh [machine]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
m=${1:-rouge-de-gpui}
orb -m "$m" bash -c "
set -e
mkdir -p ~/nsh/apps/demo ~/nsh/apps/demots
rsync -a --exclude .nsh --exclude target '$here/app/' ~/nsh/apps/demo/
rsync -a --delete --exclude .nsh --exclude ext --exclude nsh.json --exclude App.tsx '$here/app/' ~/nsh/apps/demots/
rm -f ~/nsh/apps/demots/src/tasks.tsx ~/nsh/apps/demots/src/db.ts
printf 'export function Tasks() { return null; }\n' > ~/nsh/apps/demots/src/tasks.tsx
cp '$here/app/App.tsx' ~/nsh/apps/demots/App.tsx
printf '{ \"name\": \"nshdemots\", \"id\": \"dev.example.nshdemots\", \"version\": \"0.1.0\", \"build\": 1 }\n' > ~/nsh/apps/demots/nsh.json
"
