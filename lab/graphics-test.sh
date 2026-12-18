#!/bin/bash
# Lab tool (task T069): graphics on the lab machine's real screen, with the
# TEST image's graphics tools (rouge-test-graphics, anvil, the test clients,
# kmscube). One run takes about four minutes and leaves the machine as it
# found it: anvil and the clients stopped, the console back on tty1.
#
#   lab/graphics-test.sh [NAME]       one run with the driver in use now
#   lab/graphics-test.sh driver [nvidia|nouveau|none]
#                                     show, or set for the next restart, the
#                                     driver that takes the Nvidia card
#                                     (default nvidia; does not restart)
#
# Switching drivers: `lab/graphics-test.sh driver nouveau`, then
# `lab/ssh.sh systemctl reboot`, then `lab/ssh.sh bootstrap` once the
# machine is up (the SSH key lives in memory), then a run. Back to Nvidia's
# driver the same way with `driver nvidia`.
#
# A run, in order: what the machine draws with (DRM devices and drivers,
# EGL, GBM and Vulkan driver files, the seat, kernel messages); anvil started
# on the screen (its renderer from its log); each client alone for 8 s with
# a screenshot: shared memory (red #e01b24), OpenGL ES through EGL (green
# #2ec27e), Vulkan (blue #1c71d8), wgpu on Vulkan (yellow #f6d32d, a white
# square crossing it) and wgpu on OpenGL ES (purple #9141ac); how each
# client's buffers reach anvil (dmabuf, wl_drm or shared memory); the four
# together; anvil at scale 1.5 with wgpu and EGL; kmscube straight to the
# screen with no compositor. Each client prints its device, renderer and
# frame rate.
#
# Needs: the machine running the TEST image, reachable with lab/ssh.sh
# (build/lab/host), and the KVM for screenshots. LAB_SHOT names a command
# that takes a screenshot (args: NAME; prints the file's path) in place of
# the KVM, to rehearse the script against the image in QEMU, as LAB_HOST,
# LAB_SSH_PORT and LAB_TYPE do for lab/ssh.sh; LAB_GFX_START=--software
# starts anvil with software rendering (a VM has no GPU). Results:
# build/lab/results/graphics-NAME-TIME/ (summary.txt first, then one file
# per step, and the screenshots).
set -u
root="$(cd "$(dirname "$0")/.." && pwd)"
ssh() { "$root/lab/ssh.sh" "$@"; }

if [ "${1:-}" = driver ]; then
  shift
  ssh rouge-test-graphics driver "$@"
  exit $?
fi

name=${1:-run}
out="$root/build/lab/results/graphics-$name-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$out"
t0=$(date +%s)
log() { echo "[$(( $(date +%s) - t0 ))s] $*" | tee -a "$out/steps.txt"; }

shot() {  # shot NAME: wake the screen, take the KVM's screenshot, keep it here
  if [ -n "${LAB_SHOT:-}" ]; then
    p=$("$LAB_SHOT" "graphics-$name-$1" 2>>"$out/steps.txt" | tail -1)
  else
    "$root/lab/kvm.sh" key ShiftLeft >/dev/null 2>&1
    p=$("$root/lab/kvm.sh" shot "graphics-$name-$1" 2>>"$out/steps.txt" | tail -1)
  fi
  if [ -f "$p" ]; then cp "$p" "$out/$1.${p##*.}"; log "screenshot $1"; else log "screenshot $1 failed"; fi
}

cleanup() {
  ssh 'rouge-test-graphics stop; rm -f /run/lab-gfx-*.log' >/dev/null 2>&1
}
trap cleanup EXIT

ssh true || { echo "the machine does not answer over SSH (lab/ssh.sh bootstrap?)" >&2; exit 1; }

log "what the machine draws with"
ssh 'rouge-test-graphics info' > "$out/info.txt" 2>&1
ssh 'rouge-test-graphics driver' > "$out/driver.txt" 2>&1

# client MODE COLOUR SECONDS [ARGS...]: start a client in the background.
client() {
  mode=$1 colour=$2 secs=$3; shift 3
  env=""; m=$mode
  case "$mode" in
    wgpu) env="WGPU_BACKEND=vulkan " ;;
    wgpu-gl) env="WGPU_BACKEND=gl "; m=wgpu ;;
  esac
  ssh "($env rouge-test-graphics client $m --color $colour --seconds $secs $* > /run/lab-gfx-$mode.log 2>&1 &)"
}
collect() {  # collect MODE FILE: wait for the client to finish, keep its output
  for _ in $(seq 1 40); do
    ssh "grep -qE '^result mode=|^[a-z]+: error:' /run/lab-gfx-$1.log" && break
    sleep 1
  done
  ssh "cat /run/lab-gfx-$1.log" > "$out/$2.txt" 2>&1
  log "$2: $(grep -E '^result mode=|^[a-z]+: error:' "$out/$2.txt" | tail -1)"
}

start_anvil() {  # start_anvil STEP [--scale S]
  step=$1; shift
  ssh "rouge-test-graphics start ${LAB_GFX_START:-} $*" > "$out/$step.txt" 2>&1
  rc=$?
  log "$step: rc $rc, $(grep -m1 'GL Renderer' "$out/$step.txt" | sed 's/.*GL Renderer: //; s/ native=.*//')"
  return $rc
}

shot console-before
if start_anvil anvil; then
  sleep 2
  shot anvil
  for c in "shm e01b24" "egl 2ec27e" "vulkan 1c71d8" "wgpu f6d32d" "wgpu-gl 9141ac"; do
    set -- $c
    client "$1" "$2" 8
    sleep 4
    shot "client-$1"
    collect "$1" "client-$1"
  done
  log "buffer paths"
  for m in shm egl vulkan wgpu; do
    ssh "rouge-test-graphics probe $m" >> "$out/buffer-paths.txt" 2>&1
  done
  ssh "WGPU_BACKEND=gl rouge-test-graphics probe wgpu" 2>&1 | sed 's/^wgpu:/wgpu-gl:/' >> "$out/buffer-paths.txt"
  grep 'buffers made' "$out/buffer-paths.txt" | tee -a "$out/steps.txt"
  log "all four together"
  for c in "shm e01b24" "egl 2ec27e" "vulkan 1c71d8" "wgpu f6d32d"; do set -- $c; client "$1" "$2" 12; done
  sleep 6
  shot together
  for m in shm egl vulkan wgpu; do collect "$m" "together-$m"; done
  ssh 'systemctl is-active rouge-test-anvil' >> "$out/steps.txt" 2>&1
fi
ssh 'cat /run/rouge-test-graphics/anvil.log' > "$out/anvil.log" 2>&1
if start_anvil anvil-scale1.5 --scale 1.5; then
  for c in "wgpu f6d32d" "egl 2ec27e"; do
    set -- $c
    client "$1" "$2" 8
    sleep 4
    shot "scale1.5-$1"
    collect "$1" "scale1.5-$1"
  done
fi
ssh 'cat /run/rouge-test-graphics/anvil.log' > "$out/anvil-scale1.5.log" 2>&1
ssh 'rouge-test-graphics stop' >> "$out/steps.txt" 2>&1
log "kmscube"
ssh '(rouge-test-graphics kmscube 600 > /run/lab-gfx-kmscube.log 2>&1 &)'
sleep 4
shot kmscube
for _ in $(seq 1 30); do ssh 'pgrep -x kmscube >/dev/null' || break; sleep 1; done
ssh 'cat /run/lab-gfx-kmscube.log' > "$out/kmscube.txt" 2>&1
log "kmscube: $(grep Rendered "$out/kmscube.txt" | tail -1)"
ssh "journalctl -k -b --no-pager | grep -iE 'drm|nouveau|nvidia|simpledrm|efifb|gpu' | tail -150" > "$out/kernel.txt" 2>&1
cleanup
shot console-after

{
  echo "graphics test '$name', $(date), $(( $(date +%s) - t0 )) s"
  echo
  grep -h '^driver switch' "$out/driver.txt"
  sed -n '/^== display devices/,/^== modules/p' "$out/info.txt" | sed '$d' | head -12
  echo
  echo "anvil:"; grep -hE 'primary gpu|GL Renderer|GL Vendor|GL Version|panicked|ERROR' "$out/anvil.log" | sed 's/^[^ ]* *//; s/ native=.*//' | sort -u | head -12
  echo
  for f in "$out"/client-*.txt "$out"/together-*.txt "$out"/scale1.5-*.txt; do
    [ -f "$f" ] || continue
    echo "$(basename "$f" .txt):"
    grep -hE 'device "|using "|GL_RENDERER|adapter "|surface format|present mode|buffer [0-9]|result mode=|: error:' "$f" | sed 's/^/  /' | cut -c1-240
  done
  echo
  echo "buffer paths:"; grep -h 'buffers made' "$out/buffer-paths.txt" 2>/dev/null | sed 's/^/  /'
  echo
  echo "kmscube:"; grep -hE 'vendor|renderer|Rendered|fail' "$out/kmscube.txt" | tail -4 | sed 's/^/  /'
} > "$out/summary.txt"
cat "$out/summary.txt"
echo "results: $out"
