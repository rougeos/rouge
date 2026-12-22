#!/usr/bin/env bash
# The image's package resolver (os/files/kit-launcher/node-modules.mjs, T257) run on a clean copy
# of a commit's workspace (HEAD by default), with that commit's own resolver, so that a tree that
# npm and our checks accept but the image cannot build goes red here and not at the image's build
# (T257: a folder under `apps/*` with no package.json).
# The resolver itself is run, not a copy of its logic. Its second argument, the build tools'
# node_modules, is a stand-in: one folder with a package.json for each outside package the
# root package-lock.json names, so that every one of them resolves. Node only, no network.
#   kit/tests/ci/image-resolver.sh [REV]
set -uo pipefail
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel) || exit 2
rev=${1:-HEAD}
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
start=$(date +%s%N)
mkdir -p "$t/tree" "$t/tools"
# The commit's tree, as the image's source would be: no node_modules, nothing untracked.
git -C "$root" archive "$rev" | tar -x -C "$t/tree" || { echo "FAIL image-resolver: the tree could not be copied"; exit 1; }
node - "$t/tree/package-lock.json" "$t/tools" <<'JS' || { echo "FAIL image-resolver: no stand-in for the build tools"; exit 1; }
const { readFileSync, mkdirSync, writeFileSync } = require("node:fs");
const { join } = require("node:path");
const [lock, tools] = process.argv.slice(2);
let n = 0;
for (const [key, p] of Object.entries(JSON.parse(readFileSync(lock, "utf8")).packages)) {
  const name = key.startsWith("node_modules/") ? key.slice("node_modules/".length) : "";
  if (!name || name.includes("/node_modules/") || p.link) continue; // the root, nested copies, our own
  mkdirSync(join(tools, name), { recursive: true });
  writeFileSync(join(tools, name, "package.json"), JSON.stringify({ name, version: p.version }));
  n++;
}
console.log(`stand-in: ${n} outside packages from package-lock.json`);
JS
# The OS coordinator's file and the way it is called: if it moves or its arguments change, this
# says so by name (they tell the kit coordinator in the same commit; T257).
file=os/files/kit-launcher/node-modules.mjs
usage="//   node node-modules.mjs WORKSPACE_DIR TOOLS_NODE_MODULES"
if [ ! -f "$t/tree/$file" ]; then
  echo "FAIL image-resolver: $file is not in $rev's tree (moved? the OS coordinator owns it)"; exit 1
fi
if ! grep -qxF "$usage" "$t/tree/$file"; then
  echo "FAIL image-resolver: $file no longer says it is called as '${usage#//   }': its arguments may have changed; read it and update this script"; exit 1
fi
out=$(node "$t/tree/$file" "$t/tree" "$t/tools" 2>&1)
code=$?
ms=$(( ($(date +%s%N) - start) / 1000000 ))
printf '%s\n' "$out" | grep -v '^    at ' | sed 's/^/  /'
if [ "$code" -eq 0 ]; then
  echo "PASS image-resolver: $file accepts $rev's tree ($ms ms)"
else
  msg=$(printf '%s\n' "$out" | grep -m1 '^Error: ' || printf '%s\n' "$out" | tail -1)
  echo "FAIL image-resolver: $file refuses $rev's tree: ${msg#Error: } ($ms ms)"
fi
exit "$code"
