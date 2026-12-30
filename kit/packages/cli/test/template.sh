#!/usr/bin/env bash
# The template app and `kit-react create`, in the behaviour session (the part `template` of
# packages/components/test/behaviour.sh; Linux, a session already started). The template is built
# and checked with its own check (apps/template/test/check.py). Then an app is created from it as a
# newcomer would create one, where our apps live (the repository's apps/, beside kit/), built as its
# `build` script says (Yarn runs no script of a folder that its lock does not hold yet), started as its `start` script says and checked by its own copy of the check,
# which reads its tree; it is removed after. (Its install into the root's lock is the conformance
# check clean-install's.) The exit status is the number of failures.
set -uo pipefail
kit=$(cd "$(dirname "$0")/../../.." && pwd)
apps=$(dirname "$kit")/apps
failed=0

cd "$kit/apps/template"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build || exit 1
timeout 120 python3 test/check.py || failed=$((failed + $?))

made=$apps/hello-notes
# Never over an app of the repository's that has this name.
[ -e "$made" ] && { echo "FAIL template.create: $made exists; the check creates its app there"; exit 1; }
had_apps=; [ -d "$apps" ] && had_apps=1
remove_made() { rm -rf "$made"; [ -n "$had_apps" ] || rmdir "$apps" 2>/dev/null; }
trap remove_made EXIT
node "$kit/packages/cli/node/cli.mjs" create "$made" --id com.rougeos.HelloNotes --name "Hello Notes" || exit 1
cd "$made"
timeout 120 node "$kit/packages/cli/node/cli.mjs" build || exit 1
timeout 120 python3 test/check.py || failed=$((failed + $?))
exit "$failed"
