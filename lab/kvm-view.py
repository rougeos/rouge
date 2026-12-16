#!/usr/bin/env python3
# Lab helper: hold the KVM's video stream open for N seconds (argument 1).
# The KVM only runs its video service while a client is watching, and
# kvm.sh shot needs that service. Reads KVM_HOST and KVM_PASS from the
# environment (kvm.sh loads them from .env); prints neither.
import os, socket, ssl, base64, struct, sys, time
host = os.environ["KVM_HOST"].split("://")[-1].split("/")[0]
ctx = ssl.create_default_context(); ctx.check_hostname = False; ctx.verify_mode = ssl.CERT_NONE
s = ctx.wrap_socket(socket.create_connection((host, 443), timeout=10), server_hostname=host)
key = base64.b64encode(os.urandom(16)).decode()
req = (f"GET /api/ws?stream=1 HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
       f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\nX-KVMD-User: admin\r\nX-KVMD-Passwd: {os.environ['KVM_PASS']}\r\n\r\n")
s.sendall(req.encode())
head = b""
while b"\r\n\r\n" not in head: head += s.recv(4096)
print("handshake:", head.split(b"\r\n")[0].decode(), flush=True)
buf = head.split(b"\r\n\r\n", 1)[1]
s.settimeout(60); end = time.time() + int(sys.argv[1])
def need(n):
    global buf
    while len(buf) < n:
        d = s.recv(65536)
        if not d: raise SystemExit("closed by server")
        buf += d
    out, buf = buf[:n], buf[n:]; return out
while time.time() < end:
    try:
        b0, b1 = need(2); op = b0 & 0x0F; ln = b1 & 0x7F
        if ln == 126: ln = struct.unpack(">H", need(2))[0]
        elif ln == 127: ln = struct.unpack(">Q", need(8))[0]
        data = need(ln)
        if op == 9:  # ping -> masked pong
            m = os.urandom(4); s.sendall(bytes([0x8A, 0x80 | len(data)]) + m + bytes(c ^ m[i % 4] for i, c in enumerate(data)))
        elif op == 8: raise SystemExit("server closed")
    except socket.timeout:
        pass
