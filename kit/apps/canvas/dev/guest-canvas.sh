#!/usr/bin/env bash
# Runs inside the GPU VM as the dev user (piped in by `open` and `stop`).
#   [CANVAS_MODE=WxH] guest-canvas.sh start <kit dir> <painter> <scale> <natural scrolling: on|off> [folder...]
#   guest-canvas.sh stop
#   guest-canvas.sh status
# start: a compositor on the VM's display (sway, rendering with OpenGL ES on virgl; the text
# console is stopped while it runs, as desktop/dev/gpu-vm/guest-compositor.sh does), then the
# canvas in dev mode, full screen in it. If a compositor is already running it is used, and
# left running by `stop`.
# The display follows the UTM window (guest-display.py: a resized or full-screen window becomes
# the output's mode), and scrolling is natural (content follows the fingers) unless turned off.
# painter: `cpu` (the renderer's software painter; the compositor still presents on the GPU),
# `gpu` (its GPU path, Vulkan), `gl` (its GPU path through OpenGL) or `auto` (the renderer's
# default: software first, then the GPU). What works in the UTM VM, and how fast: kit/docs/linux-vm.md.
set -euo pipefail
export XDG_RUNTIME_DIR=/run/user/$(id -u)
state=$HOME/.kit-canvas
mkdir -p "$state"
cmd=${1:-status}

compositor_running() { pgrep -u "$(id -u)" -x 'sway|weston|labwc' >/dev/null; }
canvas_pid() { [[ -f $state/canvas.pid ]] && kill -0 "$(cat "$state/canvas.pid")" 2>/dev/null && cat "$state/canvas.pid"; }

case $cmd in
  start)
    kit=$2 painter=${3:-auto} scale=${4:-auto} natural=${5:-on}
    [[ $kit == /* ]] || kit=$HOME/$kit
    shift 5 || shift $#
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
    if [[ -n $SWAYSOCK ]]; then
      [[ $natural == off ]] && ns=disabled || ns=enabled
      swaymsg "input type:pointer natural_scroll $ns" >/dev/null
      swaymsg "input type:touchpad natural_scroll $ns" >/dev/null
    fi
    # UTM sends the window's size through the SPICE agent channel, which is open only while a
    # session agent is connected to spice-vdagentd. There is no login session here (sway runs
    # under seatd), so the daemon runs without session checks (-X) and guest-display.py is the
    # session agent.
    if [[ -e /dev/virtio-ports/com.redhat.spice.0 ]]; then
      if ! grep -qx 'SPICE_VDAGENTD_EXTRA_ARGS=-X' /etc/sysconfig/spice-vdagentd 2>/dev/null; then
        echo 'SPICE_VDAGENTD_EXTRA_ARGS=-X' | sudo tee /etc/sysconfig/spice-vdagentd >/dev/null
        sudo systemctl restart spice-vdagentd.service 2>/dev/null || true
      fi
      sudo systemctl start spice-vdagentd.socket spice-vdagentd.service 2>/dev/null || true
      pkill -u "$(id -u)" -x spice-vdagent 2>/dev/null || true
    fi
    # CANVAS_MODE=WxH (open --no-window): a fixed display size, and the display does not follow
    # UTM's window (which is minimized).
    if [[ -n ${CANVAS_MODE:-} && -n $SWAYSOCK ]]; then
      # At 60 Hz: a custom mode without a rate leaves sway's output at "0 Hz", and frames then
      # come about 10 % slower (measured 2026-12-18: 53 against 56 to 58 frames a second).
      swaymsg "output * mode --custom $CANVAS_MODE@60Hz" >/dev/null
    fi
    # The output's scale: 2 on a large (Retina-sized) display, 1 otherwise, unless given.
    if [[ $scale == auto && -n $SWAYSOCK ]]; then
      w=$(swaymsg -t get_outputs -r | python3 -c 'import json,sys; o=json.load(sys.stdin); print(o[0]["current_mode"]["width"] if o else 0)')
      scale=$(( w >= 2400 ? 2 : 1 ))
    fi
    [[ $scale != auto && -n $SWAYSOCK ]] && swaymsg "output * scale $scale" >/dev/null
    pkill -u "$(id -u)" -f 'guest-display.py' 2>/dev/null || true
    if [[ -n $SWAYSOCK && -z ${CANVAS_MODE:-} ]]; then
      sargs=(); [[ $scale != auto ]] && sargs=(--scale "$scale")
      nohup python3 -u "$kit/apps/canvas/dev/guest-display.py" "${sargs[@]}" > "$state/display.log" 2>&1 < /dev/null &
      echo $! > "$state/display.pid"
      # Give it a moment to apply the window's size before the canvas opens.
      sleep 1
    fi
    case $painter in
      # WGPU_VK_NO_ROBUST_BUFFER_ACCESS: read by the proposed renderer patch
      # (patches/rune/proposed/), ignored without it.
      gpu) export RUNE_CPU_FIRST=off WGPU_VK_NO_ROBUST_BUFFER_ACCESS=1 ;;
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
    # Every entry file must have loaded: the control API's health request lists those that did
    # not. Status 3 tells dev/open to say so loudly (the canvas stays open, showing the errors).
    hargs=(); for f in "${folders[@]}"; do hargs+=(--folder "$f"); done
    node packages/canvas/node/cli.mjs health --live --wait 180 "${hargs[@]}" || exit 3
    ;;
  stop)
    if pid=$(canvas_pid); then kill "$pid" 2>/dev/null || true; fi
    for _ in $(seq 25); do canvas_pid >/dev/null || break; sleep 0.2; done
    pkill -u "$(id -u)" -f 'packages/canvas/node/cli.mjs' 2>/dev/null || true
    rm -f "$state/canvas.pid"
    if [[ -f $state/display.pid ]]; then kill "$(cat "$state/display.pid")" 2>/dev/null || true; rm -f "$state/display.pid"; fi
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
  *) echo "usage: start <kit dir> <painter> <scale> <on|off> [folder...] | stop | status" >&2; exit 2 ;;
esac
