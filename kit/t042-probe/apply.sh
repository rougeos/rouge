#!/usr/bin/env bash
# T042 probe, never merged: builds kit against the pinned renderer with some of the fork's
# patches reverted or neutralized (fork.diff, made from the fork's `patched` with `git revert`
# and small edits) and some of kit's uses of them removed (kit.diff, Rust only: it reaches the
# test jobs through the built module). batch.txt says what this batch takes away and which
# checks are expected to fail. Run from kit/ by tests/ci/suite.sh's build stage.
set -euo pipefail
kit=$(cd "$(dirname "$0")/.." && pwd)
probe=$kit/t042-probe
cd "$kit"
rev=$(grep -m1 -oE 'rougeos/rune", rev = "[0-9a-f]+' Cargo.toml | grep -oE '[0-9a-f]{40}')
cargo fetch -q >/dev/null 2>&1 || cargo fetch
src=$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/git/checkouts/rune-*/"${rev:0:7}" | head -1)
[ -d "$src" ] || { echo "FAIL t042-probe: no checkout of the pinned renderer"; exit 1; }
dst=/tmp/t042-rune
rm -rf "$dst"; cp -r "$src" "$dst"; rm -rf "$dst/.git"
if [ -s "$probe/fork.diff" ]; then (cd "$dst" && git apply --whitespace=nowarn "$probe/fork.diff"); fi
if [ -s "$probe/kit.diff" ]; then (cd "$kit/.." && git apply --whitespace=nowarn "$probe/kit.diff"); fi
mkdir -p .cargo
python3 - "$dst" <<'PY'
import os, re, sys
root = sys.argv[1]
out = ['[patch."https://github.com/rougeos/rune"]']
seen = set()
for d, dirs, fs in os.walk(root):
    dirs[:] = [x for x in dirs if x not in ("target", ".git")]
    if "Cargo.toml" not in fs:
        continue
    m = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', open(os.path.join(d, "Cargo.toml")).read(), re.M | re.S)
    if m and m.group(1) not in seen:
        seen.add(m.group(1))
        out.append(f'{m.group(1)} = {{ path = "{d}" }}')
open(".cargo/config.toml", "w").write("\n".join(out) + "\n")
print(f"t042-probe: renderer at {root} ({len(out) - 1} packages patched in)")
PY
echo "t042-probe: $(head -1 "$probe/batch.txt")"
