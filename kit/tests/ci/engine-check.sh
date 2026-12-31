#!/usr/bin/env bash
# The web engine's own program (kit/crates/web-cef) compiles: clippy on it, warnings as errors,
# for the machine this runs on. Without the engine: the program is only checked, never linked.
#   kit/tests/ci/engine-check.sh
#
# What makes it cheap (kit/docs/ci.md): the build script of `cef-dll-sys` downloads the engine
# and compiles its C++ wrapper, and needs a TLS library to do it. Cargo runs no build script, and
# compiles none of its dependencies, when its `links` key is overridden, and the crate's bindings
# are in its own sources. The one thing the script would have set that the sources read is OUT_DIR.
#
# Then that the list the plan job starts this by (`engine()` in .github/workflows/kit.yml) holds
# every file of the repository that was compiled, as rustc's own dep-info names them.
set -uo pipefail
kit=$(cd "$(dirname "$0")/../.." && pwd -P)
repo=$(dirname "$kit")
cd "$kit" || exit 1

rustup component add clippy || { echo "FAIL engine.check: no clippy"; exit 1; }
host=$(rustc -vV | sed -n 's/^host: //p')
export CARGO_TARGET_DIR=$kit/target/engine-check
log=$CARGO_TARGET_DIR.log
mkdir -p "$CARGO_TARGET_DIR"
start=$(date +%s)
cargo clippy --locked -p kit-web-cef --no-deps --all-targets \
  --config "target.$host.cef_dll_wrapper.rustc-env.OUT_DIR='/no-engine'" -- -D warnings 2>&1 | tee "$log"
code=${PIPESTATUS[0]}
if [ "$code" != 0 ]; then
  # One FAIL line an error, which `kit/tests/tools/ci status` shows; its first lines if none says where.
  fails=$(awk '/^error/ { e = $0 } e && /^ *--> / { print "FAIL engine.check kit/" $2 ": " e; e = "" }' "$log")
  [ -n "$fails" ] || fails=$(grep '^error' "$log" | head -10 | sed 's/^/FAIL engine.check /')
  printf '%s\n' "${fails:-FAIL engine.check: cargo ended $code}" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
  exit 1
fi

if find "$CARGO_TARGET_DIR" -name '*download_cef*' | grep -q .; then
  echo "FAIL engine.check: cef-dll-sys's build script ran: the override no longer names its \`links\` key"
  exit 1
fi

eval "$(sed -n '/^        engine() {/,/^        }$/p' "$repo/.github/workflows/kit.yml")"
# A dep-info file is `output: source source …`; a source of the workspace is relative to kit/.
sources=$(find "$CARGO_TARGET_DIR" -name '*.d' -exec sed -n 's/^[^#]*[^\\]: //p' {} + | tr ' ' '\n' \
  | grep -v '^$' | python3 -c '
import os, sys
kit, repo = sys.argv[1], sys.argv[2]
for line in sys.stdin:
    path = os.path.normpath(os.path.join(kit, line.strip()))
    if path.startswith(repo + "/") and not path.startswith(kit + "/target/"):
        print(os.path.relpath(path, repo))
' "$kit" "$repo" | sort -u)
grep -qx kit/crates/web-cef/src/main.rs <<<"$sources" || { echo "FAIL engine.list: the dep-info names no source of the program"; exit 1; }
missing=0
while read -r f; do
  if ! engine "$f"; then
    echo "FAIL engine.list: $f is compiled into the web engine's program and is not in engine() of the plan job (.github/workflows/kit.yml)"
    missing=1
  fi
done <<<"$sources"
[ "$missing" = 0 ] || exit 1
echo "PASS engine.check: kit-web-cef compiles for $host, $(wc -l <<<"$sources" | tr -d ' ') files of the repository, in $(($(date +%s) - start)) s" \
  | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
