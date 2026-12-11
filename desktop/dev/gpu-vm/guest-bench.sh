#!/usr/bin/env bash
# Runs inside the guest. Benchmarks OpenGL ES (glmark2) and Vulkan (vkmark)
# on each driver path and prints one score line per run, at 1280x800.
#   offscreen runs: no compositor needed (glmark2 GBM flavour, vkmark headless)
#   on-screen runs: only when a compositor is running (see ./compositor)
# Usage from the host: ./ssh 'bash -s' < guest-bench.sh   (about 25 minutes)
# Set BENCH_QUICK=1 for a one-scene smoke test of every path.
set -uo pipefail
export XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-/run/user/$(id -u)}
out=${BENCH_OUT:-/tmp/gpu-bench}
mkdir -p "$out"
size=1280x800
quick=()
[[ -n ${BENCH_QUICK:-} ]] && quick=(-b shading:shading=phong:duration=3)

report() { # label, log, renderer-pattern, score-pattern
  printf '%-34s %-58s %s\n' "$1" \
    "$(grep -m1 -E "$3" "$2" | sed -E "s/.*($3) *//")" \
    "$(grep -m1 -E "$4" "$2" | sed -E 's/^ +//' || true)"
  grep -qE "$4" "$2" || echo "    (no score; exit $5; see $2)"
}

gl() { # label, binary, extra args..., then env after --
  local label=$1 bin=$2; shift 2
  local args=() envs=()
  while (($#)) && [[ $1 != -- ]]; do args+=("$1"); shift; done
  [[ ${1:-} == -- ]] && shift
  envs=("$@")
  local log=$out/glmark2-${label// /-}.log
  env "${envs[@]}" "$bin" -s "$size" "${args[@]}" "${quick[@]}" > "$log" 2>&1
  report "glmark2-es2 $label" "$log" 'GL_RENDERER: ' 'glmark2 Score' $?
}

vk() { # label, winsys, device-name-pattern, extra args...
  local label=$1 winsys=$2 dev=$3; shift 3
  local uuid log=$out/vkmark-${label// /-}.log
  uuid=$(vkmark -L 2>/dev/null | grep -A3 "$dev" | grep -m1 UUID | awk '{print $NF}')
  vkmark --winsys "$winsys" -s "$size" -D "$uuid" "$@" "${quick[@]}" > "$log" 2>&1
  report "vkmark $label" "$log" 'Device Name: ' 'vkmark Score' $?
}

echo "== offscreen =="
gl "offscreen virgl"    glmark2-es2-gbm
gl "offscreen zink"     glmark2-es2-gbm    -- MESA_LOADER_DRIVER_OVERRIDE=zink
gl "offscreen llvmpipe" glmark2-es2-gbm    -- MESA_LOADER_DRIVER_OVERRIDE=llvmpipe
vk "headless venus"     headless Venus
vk "headless lavapipe"  headless llvmpipe

sock=$(cd "$XDG_RUNTIME_DIR" && ls wayland-? 2>/dev/null | head -1)
if [[ -n $sock ]]; then
  export WAYLAND_DISPLAY=$sock
  echo "== on screen, in the running compositor ($sock) =="
  gl "wayland virgl"    glmark2-es2-wayland --fullscreen
  gl "wayland llvmpipe" glmark2-es2-wayland --fullscreen -- LIBGL_ALWAYS_SOFTWARE=1
  vk "wayland venus"    wayland Venus --fullscreen
else
  echo "(no compositor running: on-screen runs skipped)"
fi
