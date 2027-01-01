#!/bin/sh
# The session bus of the image's kind for the dialogs' check: dbus-daemon 1.16, which gives a descriptor of a
# connection's process (ProcessFD). Ubuntu 24.04's bus, 1.14, does not, and then no program is found by its
# process (T3005). Built from its release's tag, which is held to its commit.
#
#     PATH=$(sh desktop/portal/test/newer-bus.sh DIR)/bin:$PATH
#
# Needs git, meson, ninja, a C compiler, pkg-config and libexpat1-dev. About a minute. Prints the prefix.
set -eu
mkdir -p "$1"
dir=$(cd "$1" && pwd)
commit=958bf9db2100553bcd2fe2a854e1ebb42e886054
git clone -q --depth 1 --branch dbus-1.16.2 https://gitlab.freedesktop.org/dbus/dbus.git "$dir/source" >&2
[ "$(git -C "$dir/source" rev-parse HEAD)" = "$commit" ] || { echo "newer-bus: the tag is not at the pinned commit" >&2; exit 1; }
meson setup --default-library=static -Dsystemd=disabled -Dmodular_tests=disabled -Ddoxygen_docs=disabled -Dxml_docs=disabled \
  --prefix="$dir/bus" "$dir/source/_build" "$dir/source" >&2
meson install -C "$dir/source/_build" >&2
echo "$dir/bus"
