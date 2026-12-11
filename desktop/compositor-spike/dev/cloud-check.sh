#!/usr/bin/env bash
# Cloud check: run the headless compositor in single-app mode inside a
# rootless Podman container with no devices and no network, and drive it
# through the control socket from outside the container.
# Usage: dev/cloud-check.sh [llvmpipe|pixman]
source "$(dirname "$0")/lib.sh"
R="${1:-llvmpipe}"
OUT="$RES/cloud-check-$R"; rm -rf "$OUT"; mkdir -p "$OUT"
IMG=localhost/compositor-spike-cloud:dev
SHARE="$(mktemp -d /tmp/spike-cloud.XXXXXX)"; chmod 700 "$SHARE"
{
echo "== host: $(uname -m), podman $(podman --version | awk '{print $3}'), running as uid $(id -u) (rootless) =="
podman build -t "$IMG" -f "$HERE/dev/Containerfile" "$HERE" >"$OUT/image-build.log" 2>&1 || { echo "image build failed:"; tail -20 "$OUT/image-build.log"; exit 1; }
# --userns=keep-id: the container user is the host user, so the control
# socket in the shared directory is reachable from the host without opening
# its permissions.
podman run -d --rm --init --name spike-cloud --network=none --userns=keep-id --user "$(id -u):$(id -g)" --cap-drop=all --security-opt=no-new-privileges \
  -v "$SHARE:/run/agent:z" "$IMG" --renderer "$R" --app gnome-calculator >/dev/null
for _ in $(seq 1 100); do [ -S "$SHARE/agent.ctl" ] && "$BIN/spikectl" --control "$SHARE/agent.ctl" info >/dev/null 2>&1 && break; sleep 0.2; done
echo "== devices visible inside the container =="
podman exec spike-cloud sh -c 'ls /dev; ls /dev/dri 2>&1 | head -1'
echo "== container user and capabilities =="
podman exec spike-cloud sh -c 'id; grep CapEff /proc/self/status'
echo "host view of the container's processes (rootless: host uid $(id -u)):"
ps -o user=,pid=,args= -p "$(podman inspect -f '{{.State.Pid}}' spike-cloud)"
echo "== control channel from outside the container =="
C="$BIN/spikectl --control $SHARE/agent.ctl"
$C info
T0=$(date +%s.%N)
for _ in $(seq 1 600); do
  $C list | python3 -c "import json,sys; sys.exit(0 if any(w['width']>0 for w in json.load(sys.stdin)['windows']) else 1)" && break; sleep 0.2
done
echo "calculator showed content $(python3 -c "print(round($(date +%s.%N)-$T0,1))") s after the control socket came up (load average $(cut -d' ' -f1 /proc/loadavg))"
sleep 1
$C list
$C type '7*6' >/dev/null; $C key enter >/dev/null; sleep 1
$C screenshot "$OUT/single-app-in-container.png"
echo "== closing the only app: the compositor (and so the container) exits =="
ID=$($C list | python3 -c "import json,sys; print(json.load(sys.stdin)['windows'][0]['id'])")
$C close "$ID" >/dev/null
for i in $(seq 1 50); do podman container exists spike-cloud || { echo "container gone after ~$((i*200)) ms"; break; }; sleep 0.2; done
podman container exists spike-cloud && { echo "container still running"; podman logs spike-cloud | tail -5; podman rm -f spike-cloud >/dev/null; }
} 2>&1 | tee "$OUT/cloud-check.txt"
rm -rf "$SHARE"
