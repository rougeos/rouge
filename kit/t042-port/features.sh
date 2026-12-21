#!/bin/bash
# T042, temporary (removed before landing): what the renderer features we turned off cost, in
# build time, peak memory of one compile and the native module's size. Run from kit/ in the
# workflow's container (the remote machine). Each variant builds the native module cold, in its
# own target directory and without the shared compile cache.
# Variants: `off` is the branch as committed (web-browser, web-video, pdf-preview and jspi off);
# `all` turns the four back on; a feature's name turns that one back on alone.
set -uo pipefail
out=${OUT:-/src/build/t042-features}
mkdir -p "$out"
variants=${VARIANTS:-"all off"}
cp Cargo.toml "$out/Cargo.toml.orig"; cp Cargo.lock "$out/Cargo.lock.orig"
unset RUSTC_WRAPPER CARGO_BUILD_RUSTC_WRAPPER
for v in $variants; do
  cp "$out/Cargo.toml.orig" Cargo.toml; cp "$out/Cargo.lock.orig" Cargo.lock
  case $v in
    off) ;;
    all) for f in web-browser web-video pdf-preview jspi; do sed -i "s/^    \"tooling\",$/&\n    \"$f\",/" Cargo.toml; done ;;
    *) sed -i "s/^    \"tooling\",$/&\n    \"$v\",/" Cargo.toml ;;
  esac
  echo "== $v: $(grep -c '^    "' Cargo.toml) feature lines"
  t=$out/target-$v
  rm -rf "$t"
  CARGO_TARGET_DIR=$t KIT_ADDON=$t/addon/kit_node_host.node /usr/bin/time -v -o "$out/time-$v.txt" \
    crates/node-host/build-addon.sh >"$out/build-$v.log" 2>&1 || { echo "$v: build failed"; tail -20 "$out/build-$v.log"; }
  grep -E 'Elapsed|Maximum resident' "$out/time-$v.txt" | sed "s/^/$v: /"
  stat -c "$v: module %s bytes" "$t/addon/kit_node_host.node" 2>/dev/null
  rm -rf "$t"
done
cp "$out/Cargo.toml.orig" Cargo.toml; cp "$out/Cargo.lock.orig" Cargo.lock
