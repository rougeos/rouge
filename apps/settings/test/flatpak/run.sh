#!/bin/bash
# Run as a regular Linux user with bubblewrap. Optionally pass a directory
# containing extracted Flatpak packages instead of the installed tools.
set -euo pipefail
tools=()
if [[ ${1:-} == --observe ]]; then
    tools+=(--setenv TRIAL_OBSERVE 1)
    shift
fi
if (( $# )) && [[ $1 != --bundle ]]; then
    [[ -x $1/usr/bin/flatpak ]] || { echo "Expected an extracted Flatpak directory" >&2; exit 2; }
    tools+=(--ro-bind "$1" /tools --setenv LD_LIBRARY_PATH /tools/usr/lib64)
    shift
fi

if (( $# )); then
    if [[ $1 == --bundle ]]; then
        shift
    fi
    if (( $# != 1 )) || [[ ! -f $1 ]]; then
        echo "Usage: $0 [--observe] [tools-directory] [--bundle peer.mjs]" >&2
        exit 2
    fi
    tools+=(--ro-bind "$1" /peer.mjs)
fi

# The test installation, repo, home and signing key all vanish on exit.
# No network, host session bus or existing user deployment in this namespace.
exec bwrap --unshare-all --die-with-parent --clearenv \
    --ro-bind /usr /usr --ro-bind /etc /etc \
    --symlink usr/bin bin --symlink usr/lib lib --symlink usr/lib64 lib64 \
    --proc /proc --dev /dev --tmpfs /run --tmpfs /tmp --tmpfs /trial \
    --ro-bind "$(dirname "$0")/trial.py" /test/trial.py --chdir /trial \
    --setenv PATH /tools/usr/bin:/usr/bin --setenv LANG C.UTF-8 \
    "${tools[@]}" -- python3 /test/trial.py
