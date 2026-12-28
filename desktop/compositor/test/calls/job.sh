#!/bin/bash
# T1729: the calls of a pass that hand work to the card, counted (count.py; README, "Drawing
# without the library's fences"). Builds a copy of the compositor with those calls counted, in
# build/t1729/, and puts Cargo.toml, Cargo.lock and src/backend.rs back after. NODE: vgem's card
# node, for windows that draw into the card's memory.
#
#   bash test/calls/job.sh        from desktop/compositor, where it builds
set -eo pipefail
T=$(git rev-parse --show-toplevel); C=$T/desktop/compositor; W=$T/build/t1729; mkdir -p "$W"; cd "$C"
src=$(cargo metadata --format-version 1 --locked | python3 -c 'import json,os,sys; print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"]=="smithay"))')
changed="Cargo.toml Cargo.lock src/backend.rs"
git diff --quiet -- $changed || { echo "commit or set aside what is changed in $changed first"; exit 1; }
trap 'git -C "$C" checkout -q -- $changed' EXIT
python3 -I test/calls/patch.py "$src" "$T"
CARGO_TARGET_DIR=$W/target CARGO_PROFILE_RELEASE_DEBUG=1 cargo build --release --features test-hooks --bins --examples >"$W/build.log" 2>&1 \
  || { grep -vE '^ *(Compiling|Downloaded)' "$W/build.log" | tail -60; exit 1; }
grep -E '^error|probe:|Finished' "$W/build.log"
python3 -I test/calls/count.py --target "$W/target/release" --out "$W/count.json" ${NODE:+--node "$NODE"}
