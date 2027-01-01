"""One call of com.rougeos.Sleep on the person's own socket: `sleepcall.py METHOD [JSON]`."""
import json
import socket
import sys

s = socket.socket(socket.AF_UNIX)
s.settimeout(20)
s.connect("/run/rouge-idle-guard/socket")
s.sendall(json.dumps({"method": "com.rougeos.Sleep." + sys.argv[1], "parameters": json.loads(sys.argv[2]) if len(sys.argv) > 2 else {}}).encode() + b"\0")
print(s.recv(4096).rstrip(b"\0").decode())
