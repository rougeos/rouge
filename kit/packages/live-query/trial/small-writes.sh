#!/usr/bin/env bash
# small-writes.mjs on a hosted runner of its own, which has sudo and real loop devices (T2781):
#   os/tools/hosted run --arm64 --setup disks kit/NAME -- 'kit/packages/live-query/trial/small-writes.sh'
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../../.." && pwd)
version=$(cat "$repo/.node-version")
arch=$(uname -m); [ "$arch" = aarch64 ] && arch=arm64 || arch=x64
at=$(mktemp -d)
curl -sSf "https://nodejs.org/dist/v$version/node-v$version-linux-$arch.tar.xz" | tar -xJ -C "$at"
export PATH="$at/node-v$version-linux-$arch/bin:$PATH"
cd "$repo/kit" && "$repo/tools/yarn" install --immutable >/dev/null
sudo "$(command -v node)" packages/live-query/trial/small-writes.mjs "$@"
