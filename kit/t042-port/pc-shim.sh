#!/usr/bin/env bash
# T042, temporary: pkg-config files and unversioned links for the compositor's system libraries,
# which the workflow's container has at run time but without their development files.
set -u
d=${1:-/tmp/pcshim}; mkdir -p "$d/lib" "$d/pc"
for spec in libudev:udev libinput:input libseat:seat libdrm:drm gbm:gbm xkbcommon:xkbcommon pixman-1:pixman-1 wayland-server:wayland-server wayland-client:wayland-client libsystemd:systemd egl:EGL; do
  pc=${spec%%:*}; lib=${spec##*:}
  so=$(ls /usr/lib64/lib$lib.so.* 2>/dev/null | head -1)
  [ -n "$so" ] || { echo "shim: no lib$lib"; continue; }
  ln -sf "$so" "$d/lib/lib$lib.so"
  printf 'Name: %s\nDescription: shim\nVersion: 999\nLibs: -L%s -l%s\nCflags:\n' "$pc" "$d/lib" "$lib" > "$d/pc/$pc.pc"
done
echo "$d/pc"
