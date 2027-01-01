#!/bin/bash
# Lab helper: drive the test machine through the KVM's API. Reads KVM_HOST and
# KVM_PASS from the repo's gitignored .env; prints neither.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
set -a; . "$root/.env"; set +a
h="${KVM_HOST#*://}"; h="${h%%/*}"
api() { local m="$1" p="$2"; shift 2; curl -sk --max-time 30 -X "$m" -H "X-KVMD-User: admin" -H "X-KVMD-Passwd: $KVM_PASS" "$@" "https://$h$p"; }
case "${1:-}" in
  shot)  # The KVM serves a picture only while a client watches its stream:
         # if the snapshot is not an image, watch for a while and try again.
         f="$root/build/lab/shots/${2:-shot}-$(date +%H%M%S).jpg"; mkdir -p "$(dirname "$f")"
         for try in 1 2 3 4 5 6; do
           api GET /api/streamer/snapshot -o "$f" -w ''
           [ "$(head -c 2 "$f" | od -An -tx1 | tr -d ' ')" = "ffd8" ] && break
           [ "$try" = 1 ] && { pkill -f 'lab/kvm-view.py' 2>/dev/null || true; nohup python3 -I "$root/lab/kvm-view.py" 900 >/dev/null 2>&1 & }
           sleep 3
         done
         echo "$f" ;;
  key)   shift; for k in "$@"; do api POST "/api/hid/events/send_key?key=$k" -o /dev/null -w "$k:%{http_code} "; sleep 0.15
           # The KVM leaves a modifier pressed alone down: every letter after it is a shortcut then.
           case $k in Meta*|Control*|Alt*|Shift*) api POST "/api/hid/events/send_key?key=$k&state=false" -o /dev/null; sleep 0.1 ;; esac; done; echo ;;
  down)  api POST "/api/hid/events/send_key?key=$2&state=true" -o /dev/null -w "$2 down:%{http_code}\n" ;;
  up)    api POST "/api/hid/events/send_key?key=$2&state=false" -o /dev/null -w "$2 up:%{http_code}\n" ;;
  type)  printf '%s' "$2" | api POST "/api/hid/print?limit=0" --data-binary @- -o /dev/null -w "type:%{http_code}\n" ;;
  click) W=${4:-2560}; H=${5:-1440}; x=$(( $2 * 65535 / W - 32768 )); y=$(( $3 * 65535 / H - 32768 ))
         api POST "/api/hid/events/send_mouse_move?to_x=$x&to_y=$y" -o /dev/null -w "move:%{http_code} "; sleep 0.3
         api POST "/api/hid/events/send_mouse_button?button=left" -o /dev/null -w "click:%{http_code}\n" ;;
  get)   api GET "$2" ;;
  post)  p="$2"; shift 2; api POST "$p" "$@" ;;
  *) echo "usage: kvm.sh shot [name] | key K... | down K | up K | type TEXT | get PATH | post PATH [curl args]"; exit 2 ;;
esac
