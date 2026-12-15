#!/bin/bash
# Lab helper: start the lab machine from shutdown with a Wake-on-LAN magic
# packet (lab/README.md, "Starting the machine without a person").
# The wired card's MAC address is read from build/lab/mac (not tracked; write
# it from the running OS: cat /sys/class/net/<nic>/address). The packet goes
# to the limited broadcast address and to the machine's last known address,
# on UDP ports 9 and 7. The lab image turns wake on at every start
# (os/files/test/wake-on-lan.link); the firmware needs WakeOnLan=LanOnly and
# DeepSleepCtrl=Disabled.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
mac=$(cat "$root/build/lab/mac")
host=$(cat "$root/build/lab/host")
ip=$(dscacheutil -q host -a name "$host" 2>/dev/null | awk '/ip_address/ {print $2; exit}' || true)
python3 -I - "$mac" "${ip:-}" <<'PY'
import socket, sys
mac = bytes.fromhex(sys.argv[1].strip().replace(":", ""))
packet = b"\xff" * 6 + mac * 16
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.setsockopt(socket.SOL_SOCKET, socket.SO_BROADCAST, 1)
targets = ["255.255.255.255"] + ([sys.argv[2]] if sys.argv[2] else [])
sent = 0
for a in targets:
    for port in (9, 7):
        try:
            s.sendto(packet, (a, port)); sent += 1
        except OSError as e:
            print(f"not sent to {'broadcast' if a.endswith('255') else 'the machine'}:{port}: {e}")
print(f"magic packet sent {sent} times")
sys.exit(0 if sent else 1)
PY
