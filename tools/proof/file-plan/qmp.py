#!/usr/bin/env python3
"""Send one human-monitor command to the proof VM's QEMU and print the reply.
Usage: qmp.py 'block_resize virtio0 120G'"""
import os, socket, sys, time
sock = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../build/proof-file-plan/qemu-monitor.sock")
s = socket.socket(socket.AF_UNIX); s.connect(sock); time.sleep(0.3); s.recv(65536)
s.send((sys.argv[1] + "\n").encode()); time.sleep(1.5)
print(s.recv(65536).decode(errors="ignore").splitlines()[-2:])
