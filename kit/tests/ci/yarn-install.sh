#!/usr/bin/env bash
# The workspace's install as every job makes it: from yarn.lock, which must not change
# (--immutable), with no warning (D567). A warning is fixed where it comes from (a
# peerDependencies or dependencies line, packageExtensions, a version), never hidden with
# logFilters. Says one PASS or FAIL line, and on a failure every line that is not plain news.
#   kit/tests/ci/yarn-install.sh      from any folder of the repository
set -uo pipefail
root=$(cd "$(dirname "$0")/../../.." && pwd)
cd "$root" || exit 2
log=$(mktemp)
trap 'rm -f "$log"' EXIT
start=$(date +%s)
"$root/tools/yarn" install --immutable --json >"$log" 2>&1
code=$?
s=$(( $(date +%s) - start ))
# Yarn's --json writes one object a line, with its "type". Anything else (Node's own warnings,
# a crash) counts too.
bad=$(grep -v '^{"type":"info",' "$log" || true)
if [ "$code" -ne 0 ] || [ -n "$bad" ]; then
  printf '%s\n' "${bad:-$(tail -20 "$log")}"
  echo "FAIL yarn-install: exit $code, $(printf '%s\n' "$bad" | grep -c . || true) lines that are a warning or an error (${s} s)"
  exit 1
fi
echo "PASS yarn-install: from yarn.lock, no warning (${s} s)"
