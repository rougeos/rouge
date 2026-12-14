#!/usr/bin/env bash
# Step 9: the CPU renderer in a rootless container with no devices. A headless sway (pixman)
# runs inside a rootless podman container built from fedora:44 with only the runtime
# libraries; the stripped day-demo binary is mounted read-only. No --device, no /dev/dri.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out="$here/results/container"
mkdir -p "$out"
bin="$HOME/day-spike/bin"
img=day-spike-runtime
if ! podman image exists "$img"; then
  timeout 900 podman build -t "$img" -f - "$here" <<'EOF'
FROM registry.fedoraproject.org/fedora:44
RUN dnf -y install --setopt=install_weak_deps=False gtk4 libadwaita librsvg2 sqlite-libs \
      gtk4-layer-shell sway grim google-noto-sans-fonts && dnf clean all
# Fedora's sway carries file capabilities, which a rootless container refuses to exec; a plain
# copy drops them.
RUN cp /usr/bin/sway /usr/local/bin/sway && chmod 755 /usr/local/bin/sway
EOF
fi
timeout 120 podman run --rm --network=none --userns=keep-id \
  -v "$bin:/app:ro" -v "$out:/out:Z" \
  -e XDG_RUNTIME_DIR=/tmp/rt -e WLR_BACKENDS=headless -e WLR_RENDERER=pixman \
  -e WLR_LIBINPUT_NO_DEVICES=1 -e GSK_RENDERER=cairo -e DEMO_SCREEN=basics \
  "$img" bash -c '
    mkdir -p -m700 /tmp/rt
    ls /dev > /out/dev-listing.txt
    /usr/local/bin/sway -c /dev/null > /out/sway.log 2>&1 &
    for i in $(seq 50); do ls /tmp/rt/wayland-* >/dev/null 2>&1 && break; sleep 0.1; done
    export WAYLAND_DISPLAY=$(basename $(ls /tmp/rt/wayland-* | grep -v lock | head -1))
    /app/day-demo > /out/app.log 2>&1 &
    sleep 3
    grim /out/container-cairo.png
    grep -E "VmRSS|Threads" /proc/$!/status > /out/app-status.txt
    kill $!
  '
echo done
