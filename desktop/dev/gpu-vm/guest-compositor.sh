#!/usr/bin/env bash
# Runs inside the guest as the dev user (piped in by ./compositor).
#   start <sway|weston|labwc> [gles2|vulkan|pixman]   start on the DRM/KMS display
#   stop                                              stop it, bring back the text console
#   status
# Fedora 45's text console is kmscon, which holds DRM master on tty1, so it is
# stopped while a compositor runs. seatd hands the display and input devices
# to the compositor without a logind seat session, so this works over SSH.
set -euo pipefail
export XDG_RUNTIME_DIR=/run/user/$(id -u)
log=/tmp/compositor.log
cmd=${1:-status}

running() { pgrep -u "$(id -u)" -x 'sway|weston|labwc' >/dev/null; }

case $cmd in
  start)
    name=${2:-sway} renderer=${3:-gles2}
    running && { echo "a compositor is already running; stop it first" >&2; exit 1; }
    sudo systemctl stop kmsconvt@tty1.service 2>/dev/null || true
    sudo chvt 1
    rm -f "$XDG_RUNTIME_DIR"/wayland-*
    export LIBSEAT_BACKEND=seatd
    case $name in
      sway|labwc)
        export WLR_RENDERER=$renderer
        args=()
        [[ $name == sway ]] && args=(-c /etc/gpu-vm/sway.config)
        nohup "$name" "${args[@]}" > "$log" 2>&1 < /dev/null & ;;
      weston)
        [[ $renderer == gles2 ]] && renderer=gl
        nohup weston --backend=drm --renderer="$renderer" --shell=kiosk > "$log" 2>&1 < /dev/null & ;;
      *) echo "unknown compositor: $name" >&2; exit 2 ;;
    esac
    for _ in $(seq 50); do
      sock=$(cd "$XDG_RUNTIME_DIR" && ls wayland-? 2>/dev/null | head -1 || true)
      [[ -n $sock ]] && break
      running || { echo "compositor exited; log:" >&2; tail -20 "$log" >&2; exit 1; }
      sleep 0.2
    done
    [[ -n ${sock:-} ]] || { echo "no Wayland socket appeared; log in $log" >&2; exit 1; }
    echo "WAYLAND_DISPLAY=$sock"
    ;;
  stop)
    pkill -u "$(id -u)" -x 'sway|weston|labwc' || true
    for _ in $(seq 25); do running || break; sleep 0.2; done
    sudo systemctl start kmsconvt@tty1.service 2>/dev/null || true
    ;;
  status)
    if running; then
      pgrep -a -u "$(id -u)" -x 'sway|weston|labwc'
      (cd "$XDG_RUNTIME_DIR" && ls wayland-? 2>/dev/null) || true
    else
      echo "no compositor running"
    fi
    ;;
  *) echo "usage: start <sway|weston|labwc> [gles2|vulkan|pixman] | stop | status" >&2; exit 2 ;;
esac
