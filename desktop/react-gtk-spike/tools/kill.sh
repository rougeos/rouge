#!/usr/bin/env bash
# Stop every app process this proof starts (dev server, app runner, built bundles).
for p in gtkx-dev-runner '@gtkx/cli/bin/gtkx' 'bin/gtkx dev' 'dist/bundle.mjs'; do
  pkill -f -- "$p" 2>/dev/null || true
done
sleep 0.5
for p in gtkx-dev-runner 'dist/bundle.mjs'; do
  pkill -9 -f -- "$p" 2>/dev/null || true
done
exit 0
