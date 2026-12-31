#!/usr/bin/env bash
# The opener against the real document portal and a real Flatpak (D239, T2904;
# docs/proposals/open-file.md, "An app that only shows files"). On a hosted runner only: it wants a
# privileged container (FUSE, a sandbox) that is thrown away.
#
#     os/tools/hosted run --x86_64 BRANCH -- 'bash kit/tests/documents/run.sh'
#
# It builds the native module in a Fedora 44 container, packages a small app with `kit-react package`,
# installs it from a repository of its own (the runtime is Flathub's), opens files in it with
# openFilesWith, and reads what the app could do with each (check.mjs, app.sh). The app is first
# declared as any other, then as only showing files (kit.opensReadOnly). The installed entry is as
# Flatpak writes it (session.sh).
set -euo pipefail
[ -n "${CI:-}" ] || { echo "$0: for a hosted runner, which is thrown away" >&2; exit 2; }
repo=$(cd "$(dirname "$0")/../../.." && pwd)
base=$(grep -v '^#' "$repo/kit/tests/ci/box-base" | grep -m1 .)
# Ubuntu's runners refuse a user namespace to any program without a profile.
sudo sysctl -q -w kernel.apparmor_restrict_unprivileged_userns=0 || true
mkdir -p "$repo/build/cargo-home"
docker run -d --name kit-documents --privileged -v "$repo:/src" -v "$repo/build/cargo-home:/cargo" -w /src "$base" sleep infinity >/dev/null
in_box() { docker exec "$@"; }
in_box -e HOST_UID="$(id -u)" -e HOST_GID="$(id -g)" kit-documents bash /src/kit/tests/ci/setup-fedora.sh --rust >/tmp/setup.log 2>&1 || { tail -40 /tmp/setup.log; exit 1; }
in_box kit-documents dnf -y -q install flatpak xdg-desktop-portal fuse3 shared-mime-info >/tmp/dnf.log 2>&1 || { tail -20 /tmp/dnf.log; exit 1; }
in_box kit-documents rpm -q flatpak xdg-desktop-portal
in_box -u ci kit-documents bash -lc 'cd /src && tools/yarn install --immutable >/tmp/yarn.log 2>&1 && kit/crates/node-host/build-addon.sh >/tmp/build.log 2>&1 || { tail -40 /tmp/yarn.log /tmp/build.log; exit 1; }'
# Where a session's runtime folder is: a sandbox has the documents under that name and no other.
in_box kit-documents install -d -m 700 -o "$(id -u)" -g "$(id -g)" "/run/user/$(id -u)"
in_box -u ci kit-documents bash -lc 'export XDG_RUNTIME_DIR=/run/user/$(id -u); cd /src/kit/tests/documents && dbus-run-session -- bash session.sh'
