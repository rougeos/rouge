#!/bin/bash
# Run as a regular Linux user with bubblewrap. Optionally pass a directory
# containing the extracted Flatpak packages (usr/bin and usr/lib64).
set -euo pipefail
tools=()
if (( $# )); then
    tools=(--ro-bind "$1" /tools --setenv LD_LIBRARY_PATH /tools/usr/lib64)
fi

if (( $# == 2 )); then
    tools+=(--ro-bind "$2" /peer.mjs)
fi

# The test installation, repo, home and signing key all vanish on exit.
# No network, host session bus or existing user deployment in this namespace.
exec bwrap --unshare-all --die-with-parent --clearenv \
    --ro-bind /usr /usr --ro-bind /etc /etc \
    --symlink usr/bin bin --symlink usr/lib lib --symlink usr/lib64 lib64 \
    --proc /proc --dev /dev --tmpfs /run --tmpfs /tmp --tmpfs /trial \
    --ro-bind "$(dirname "$0")" /test --chdir /trial \
    --setenv PATH /tools/usr/bin:/usr/bin --setenv LANG C.UTF-8 \
    "${tools[@]}" -- python3 /test/trial.py
