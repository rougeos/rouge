#!/usr/bin/env bash
# Runs inside the GPU VM as the dev user (piped in by `open` and `stop`).
#   guest-canvas.sh start <kit dir> <painter> <scale> [folder...]
#   guest-canvas.sh stop
#   guest-canvas.sh status
# start: a compositor on the VM's display (sway, rendering with OpenGL ES on virgl; the text
# console is stopped while it runs, as desktop/dev/gpu-vm/guest-compositor.sh does), then the
# canvas in dev mode, full screen in it. If a compositor is already running it is used, and
# left running by `stop`.
# painter: `cpu` (the renderer's software painter; the compositor still presents on the GPU),
# `gpu` (its GPU path, Vulkan), `gl` (its GPU path through OpenGL) or `auto` (the renderer's
# default: software first, then the GPU). In the UTM VM only `cpu` works today (README).
set -euo pipefail
export XDG_RUNTIME_DIR=/run/user/$(id -u)
state=$HOME/.kit-canvas
mkdir -p "$state"
cmd=${1:-status}

compositor_running() { pgrep -u "$(id -u)" -x 'sway|weston|labwc' >/dev/null; }
canvas_pid() { [[ -f $state/canvas.pid ]] && kill -0 "$(cat "$state/canvas.pid")" 2>/dev/null && cat "$state/canvas.pid"; }

case $cmd in
  start)
    kit=$2 painter=${3:-auto} scale=${4:-auto}
    [[ $kit == /* ]] || kit=$HOME/$kit
    shift 4 || shift $#
    if [[ -n $(canvas_pid || true) ]]; then echo "the canvas is already running" >&2; exit 0; fi
    if ! compositor_running; then
      sudo systemctl stop kmsconvt@tty1.service 2>/dev/null || true
      sudo chvt 1
      rm -f "$XDG_RUNTIME_DIR"/wayland-*
      cat > "$state/sway.config" <<'EOF'
# The canvas's compositor: no bar, no borders, every window full screen.
default_border none
default_floating_border none
focus_follows_mouse no
seat * hide_cursor 0
output * bg #202020 solid_color
for_window [title=".*"] fullscreen enable
EOF
      LIBSEAT_BACKEND=seatd WLR_RENDERER=gles2 nohup sway -c "$state/sway.config" > "$state/sway.log" 2>&1 < /dev/null &
      echo $! > "$state/sway.pid"
      for _ in $(seq 50); do
        sock=$(cd "$XDG_RUNTIME_DIR" && ls wayland-? 2>/dev/null | head -1 || true)
        [[ -n $sock ]] && break
        compositor_running || { echo "sway exited; log:" >&2; tail -20 "$state/sway.log" >&2; exit 1; }
        sleep 0.2
      done
      [[ -n ${sock:-} ]] || { echo "no Wayland socket appeared" >&2; exit 1; }
    else
      rm -f "$state/sway.pid"
    fi
    sock=$(cd "$XDG_RUNTIME_DIR" && ls wayland-? | head -1)
    export WAYLAND_DISPLAY=$sock
    export SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock 2>/dev/null | head -1 || true)
    # The output's scale: 2 on a large (Retina-sized) display, 1 otherwise, unless given.
    if [[ $scale == auto && -n $SWAYSOCK ]]; then
      w=$(swaymsg -t get_outputs -r | python3 -c 'import json,sys; o=json.load(sys.stdin); print(o[0]["current_mode"]["width"] if o else 0)')
      scale=$(( w >= 2400 ? 2 : 1 ))
    fi
    [[ $scale != auto && -n $SWAYSOCK ]] && swaymsg "output * scale $scale" >/dev/null
    case $painter in
      gpu) export RUNE_CPU_FIRST=off ;;
      gl) export RUNE_CPU_FIRST=off RUNE_GPU_BACKEND=gl ;;
      cpu) export RUNE_CPU_FIRST=only ;;
      *) unset RUNE_CPU_FIRST ;;
    esac
    cd "$kit"
    export KIT_INSPECT=$state/inspect.sock KIT_TITLE=Canvas
    folders=()
    for f in "$@"; do [[ $f == /* ]] && folders+=("$f") || folders+=("$HOME/$f"); done
    (( ${#folders[@]} )) || folders=("$kit")
    nohup node packages/canvas/node/cli.mjs dev "${folders[@]}" > "$state/canvas.log" 2>&1 < /dev/null &
    echo $! > "$state/canvas.pid"
    for _ in $(seq 100); do
      grep -q '"first-frame"' "$state/canvas.log" 2>/dev/null && break
      kill -0 "$(cat "$state/canvas.pid")" 2>/dev/null || { echo "the canvas exited; log:" >&2; tail -30 "$state/canvas.log" >&2; exit 1; }
      sleep 0.2
    done
    grep -m1 '"first-frame"' "$state/canvas.log" || echo "the canvas started, no frame reported yet" >&2
    ;;
  stop)
    if pid=$(canvas_pid); then kill "$pid" 2>/dev/null || true; fi
    for _ in $(seq 25); do canvas_pid >/dev/null || break; sleep 0.2; done
    pkill -u "$(id -u)" -f 'packages/canvas/node/cli.mjs' 2>/dev/null || true
    rm -f "$state/canvas.pid"
    if [[ -f $state/sway.pid ]]; then
      kill "$(cat "$state/sway.pid")" 2>/dev/null || true
      for _ in $(seq 25); do compositor_running || break; sleep 0.2; done
      rm -f "$state/sway.pid"
      sudo systemctl start kmsconvt@tty1.service 2>/dev/null || true
    fi
    ;;
  status)
    if pid=$(canvas_pid); then echo "canvas running (pid $pid)"; else echo "canvas not running"; fi
    compositor_running && pgrep -a -u "$(id -u)" -x 'sway|weston|labwc' || echo "no compositor"
    ;;
  *) echo "usage: start <kit dir> <painter> <scale> [folder...] | stop | status" >&2; exit 2 ;;
esac
