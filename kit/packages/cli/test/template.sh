#!/usr/bin/env bash
# The template app and `kit-react create`, in the behaviour session (the part `template` of
# packages/components/test/behaviour.sh; Linux, a session already started). The template is built
# and checked with its own check (apps/template/test/check.py). Then an app is created from it as a
# newcomer would create one, built by its own `npm run build`, started as its `start` script says
# and checked by its own copy of the check. The exit status is the number of failures.
set -uo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
failed=0

cd "$kit/apps/template"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build || exit 1
timeout 120 python3 test/check.py || failed=$((failed + $?))

made="$kit/tests/run/created/hello-notes"
rm -rf "$kit/tests/run/created"
mkdir -p "$kit/tests/run/created"
node "$kit/packages/cli/node/cli.mjs" create "$made" --id io.rouge.HelloNotes --name "Hello Notes" || exit 1
cd "$made"
timeout 120 npm run --silent build || exit 1
timeout 120 python3 test/check.py || failed=$((failed + $?))
rm -rf "$kit/tests/run/created"
exit "$failed"
