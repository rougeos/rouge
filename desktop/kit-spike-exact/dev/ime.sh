#!/usr/bin/env bash
# Copied from the GTK 4 and Dioxus Native spikes dev/ime.sh.
# Start fcitx5 as the Wayland input method (input-method-v2 on sway's side,
# text-input-v3 towards the app) with Pinyin enabled, for step 6.
#
#   dev/ime.sh start     start fcitx5 (config kept under /tmp/exact-session)
#   dev/ime.sh on|off    activate / deactivate the input method
#   dev/ime.sh stop
set -euo pipefail
. /tmp/exact-session/env
export XDG_CONFIG_HOME=/tmp/exact-session/config
case "${1:-start}" in
  start)
    mkdir -p "$XDG_CONFIG_HOME/fcitx5"
    cat > "$XDG_CONFIG_HOME/fcitx5/profile" <<'EOF'
[Groups/0]
Name=Default
Default Layout=us
DefaultIM=pinyin

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[Groups/0/Items/1]
Name=pinyin
Layout=

[GroupOrder]
0=Default
EOF
    pkill -x fcitx5 2>/dev/null || true
    setsid fcitx5 --replace -d > /tmp/exact-session/fcitx5.log 2>&1 < /dev/null
    for _ in $(seq 50); do fcitx5-remote >/dev/null 2>&1 && break; sleep 0.1; done
    echo "fcitx5 state: $(fcitx5-remote) (0 closed, 1 inactive, 2 active)"
    ;;
  on) fcitx5-remote -o; echo "state $(fcitx5-remote), im $(fcitx5-remote -n)" ;;
  off) fcitx5-remote -c ;;
  stop) pkill -x fcitx5 || true ;;
esac
