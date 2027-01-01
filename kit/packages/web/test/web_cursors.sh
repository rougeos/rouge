#!/usr/bin/env bash
# web_cursors.py with the real engine, in the checks' container (a hosted job; T3006):
#
#   kit/tests/tools/remote start --hosted BRANCH -- 'packages/web/test/web_cursors.sh'
#
# Builds the engine's program over the pinned distribution (crates/web-cef/fetch.sh), unless
# KIT_WEB_ENGINE names one already: then that engine is checked. The native module and our compositor
# are a kit run's (the job fetches them). Nothing is installed: the packages that the engine needs are
# unpacked beside the build.
set -uo pipefail
cd "$(dirname "$0")/../../.." || exit 1
top=$(cd .. && pwd)
E=$top/build/web-engine
mkdir -p "$E/rpms" "$E/root" "$E/cef"
for f in target/addon/kit_node_host.node target/compositor/rouge-compositor; do
  [ -f "$f" ] || { echo "FAIL web.cursor: $f is not here: no kit run has built these sources"; exit 1; }
done
pkgs="cmake ninja-build nss nspr atk at-spi2-atk at-spi2-core cups-libs libdrm libxkbcommon libXcomposite libXdamage libXfixes libXrandr libXext libX11 libxcb mesa-libgbm pango cairo alsa-lib dbus-libs expat glib2"
dnf download -q --resolve --setopt=cachedir="$E/dnf" --destdir "$E/rpms" $pkgs >"$E/dnf.log" 2>&1 || { tail -5 "$E/dnf.log"; echo "FAIL web.cursor: packages"; exit 1; }
(cd "$E/root" && for r in "$E"/rpms/*.rpm; do rpm2archive - <"$r" | tar xzf -; done)
export PATH=$E/root/usr/bin:$PATH LD_LIBRARY_PATH=$E/root/usr/lib64
if [ -z "${KIT_WEB_ENGINE:-}" ]; then
  sh crates/web-cef/fetch.sh "$E/cef" >"$E/fetch.out" 2>"$E/fetch.err" || { tail -5 "$E/fetch.err"; echo "FAIL web.cursor: download"; exit 1; }
  src=$(sed -n 's/^CEF_PATH=//p' "$E/fetch.out")
  cp -al "$src"/Release/. "$src"/Resources/. "$src"/
  CEF_PATH=$src cargo build --release --locked -p kit-web-cef --bin kit-web-engine >"$E/build.log" 2>&1 \
    || { grep -A14 '^error' "$E/build.log" | head -60; tail -20 "$E/build.log"; echo "FAIL web.cursor: build"; exit 1; }
  cp "${CARGO_TARGET_DIR:-target}/release/kit-web-engine" "$src/"
  export KIT_WEB_ENGINE=$src/kit-web-engine
fi
# The container gives no namespaces: pages run open, as in a development run.
export KIT_WEB_FLAGS="--no-sandbox --disable-component-update --disable-background-networking ${KIT_WEB_FLAGS:-}"
(cd packages/web/test/app && timeout 120 node ../../../cli/node/cli.mjs build --entry webCursors.tsx --css app.css --out dist/webCursors.mjs) || exit 1
chmod +x target/compositor/rouge-compositor
timeout 1500 dbus-run-session -- python3 packages/web/test/web_cursors.py
