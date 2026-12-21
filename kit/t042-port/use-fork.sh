#!/usr/bin/env bash
# T042 port, removed before the branch lands: points kit's renderer at the tip of the fork's
# work branch (patched-2026-12-21, or $1) through an uncommitted kit/.cargo/config.toml, so that
# each step of the port is checked without a commit here. Run from kit/.
set -euo pipefail
branch=${1:-patched-2026-12-21}
dst=/src/build/t042-rune
if [ ! -d "$dst/.git" ]; then
  git clone -q --filter=blob:none --no-checkout https://github.com/rougeos/rune "$dst"
fi
git -C "$dst" fetch -q origin "+refs/heads/$branch:refs/remotes/origin/$branch"
git -C "$dst" checkout -q -f --detach "refs/remotes/origin/$branch"
git -C "$dst" clean -fdq
echo "t042-port: renderer at $(git -C "$dst" log -1 --format='%h %s' | cut -c1-90)"
mkdir -p .cargo
python3 - "$dst" <<'PY'
import os, re, sys
root = sys.argv[1]
out = ['[patch."https://github.com/rougeos/rune"]']
seen = set()
for d, dirs, fs in os.walk(os.path.join(root, "crates")):
    dirs[:] = [x for x in dirs if x not in ("target", ".git", "tests", "examples", "benches")]
    if "Cargo.toml" not in fs:
        continue
    m = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', open(os.path.join(d, "Cargo.toml")).read(), re.M | re.S)
    if m and m.group(1) not in seen:
        seen.add(m.group(1))
        out.append(f'{m.group(1)} = {{ path = "{d}" }}')
open(".cargo/config.toml", "w").write("\n".join(out) + "\n")
print(f"t042-port: {len(out) - 1} packages patched in")
PY
