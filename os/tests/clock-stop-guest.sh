#!/bin/bash
# Inside an image, as root (integrity test CK1, task T1193): does the clock
# service end at once when its name lookup gets no answer? It puts a DNS
# socket that never answers at resolved's address, with resolved itself
# stopped, which is what a lookup under way meets at a shutdown. Prints:
#   control  MS     a lookup by another program: the socket does hold one up
#   state    STATE  the clock service while it looks its servers up
#   stop     MS     how long stopping it then took
ms() { echo $(( $(date +%s%N) / 1000000 )); }
systemctl stop systemd-timesyncd systemd-resolved-varlink.socket systemd-resolved-monitor.socket systemd-resolved
systemd-run -q --collect --unit=silent-dns python3 -c '
import socket, time
s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
s.bind(("127.0.0.53", 53))
time.sleep(600)'
sleep 1
t=$(ms); getent ahosts control.example > /dev/null; echo "control $(( $(ms) - t ))"
systemctl restart systemd-timesyncd; sleep 2
echo "state $(systemctl is-active systemd-timesyncd)"
t=$(ms); systemctl stop systemd-timesyncd; echo "stop $(( $(ms) - t ))"
systemctl stop silent-dns
