#!/bin/sh
# What the throwaway account does (lab/gpu-container.sh), as a service of its
# systemd manager: rootless containers that ask for the card and containers
# that do not. One line a check: "ok: ..." or "NOT OK: ...", with what was
# seen under it.
#   inside.sh card      a computer with an Nvidia card under Nvidia's driver
#   inside.sh rehearse  without one: what runs on any card, with Mesa
set -u
mode=$1
here=$(cd "$(dirname "$0")" && pwd)
failed=0
check() { # check TITLE COMMAND...
  title=$1; shift
  if got=$("$@" 2>&1); then echo "ok: $title"; else echo "NOT OK: $title"; failed=1; fi
  printf '%s\n' "$got" | tail -6 | sed 's/^/    /'
}
none() { # none TITLE: a container that asks for nothing reaches no card
  check "a container that did not ask has no graphics device ($1)" podman run -q --rm "$1" \
    sh -c 'for f in /dev/dri /dev/kfd /dev/nvidia* /usr/bin/nvidia-smi; do [ ! -e "$f" ] || { echo "there: $f"; exit 1; }; done'
}

debian=docker.io/library/debian:stable-slim
fedora=docker.io/library/fedora:latest
python=docker.io/library/python:3-slim
packages="python3 libegl1 libgles2 libvulkan1 vulkan-tools libx11-6 libxext6 ffmpeg"
[ "$mode" = card ] || packages="$packages libegl-mesa0 libgl1-mesa-dri mesa-vulkan-drivers"
for i in $debian $fedora $python; do
  check "pulled $i" podman pull -q "$i"
done
mkdir -p "$XDG_RUNTIME_DIR/gpu-image"
printf 'FROM %s\nRUN apt-get update && apt-get install -y --no-install-recommends %s\n' "$debian" "$packages" \
  > "$XDG_RUNTIME_DIR/gpu-image/Containerfile"
check "built Debian with its own EGL, Vulkan and ffmpeg" podman build -q -t localhost/gpu-draw "$XDG_RUNTIME_DIR/gpu-image"

for i in $debian $fedora; do none "$i"; done
check "podman lists the names" sh -c "podman info --format json | grep -oE '\"(system|nvidia\.com|amd\.com|intel\.com)/gpu=[a-z0-9]+\"'"

if [ "$mode" = card ]; then
  dev="--device nvidia.com/gpu=all"
  if [ "${2:-}" = -without-modeset ]; then
    check "the container has no /dev/nvidia-modeset" podman run -q --rm $dev $debian sh -c '! test -e /dev/nvidia-modeset'
  fi
  for i in $debian $fedora; do
    check "nvidia-smi sees the card ($i)" podman run -q --rm $dev "$i" nvidia-smi -L
  done
  check "the same with --gpus all" podman run -q --rm --gpus all $debian nvidia-smi -L
  check "the same with system/gpu=all" podman run -q --rm --device system/gpu=all $debian nvidia-smi -L
  check "nvidia.com/gpu=0 is the card nvidia-smi calls 0" sh -c "
    one=\$(podman run -q --rm --device nvidia.com/gpu=0 $debian nvidia-smi --query-gpu=uuid --format=csv,noheader)
    first=\$(podman run -q --rm $dev $debian nvidia-smi --query-gpu=uuid --format=csv,noheader | head -1)
    echo \"\$one / \$first\"; [ -n \"\$one\" ] && [ \"\$one\" = \"\$first\" ]"
  check "computing: a CUDA kernel's result is right" podman run -q --rm $dev -v "$here:/t:ro" $python python3 /t/cuda.py
  wanted=NVIDIA
else
  dev="--device system/gpu=all"
  check "the card's node opens" podman run -q --rm $dev $debian sh -c 'ls /dev/dri && for n in /dev/dri/renderD*; do exec 3<>"$n"; done && echo opened'
  wanted=
fi
check "drawing with EGL: a triangle drawn and read back" podman run -q --rm $dev -v "$here:/t:ro" localhost/gpu-draw \
  python3 /t/egl.py $wanted
check "Vulkan names the card" podman run -q --rm $dev localhost/gpu-draw \
  sh -c "vulkaninfo --summary 2>/dev/null | grep deviceName | grep -i '${wanted:-.}'"
if [ "$mode" = card ]; then
  # yuv420p, as nearly every video: from the test picture's RGB the encoder
  # would take 4:4:4, which the cards do not decode in H.264.
  check "video: encoded and decoded on the card" podman run -q --rm $dev localhost/gpu-draw sh -c '
    ffmpeg -v error -f lavfi -i testsrc=size=1280x720:rate=30 -t 2 -pix_fmt yuv420p -c:v h264_nvenc /tmp/a.mp4 &&
    ffmpeg -v error -c:v h264_cuvid -i /tmp/a.mp4 -f null - && ls -l /tmp/a.mp4'
fi
exit "$failed"
