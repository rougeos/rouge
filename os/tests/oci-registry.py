#!/usr/bin/env python3
"""A read-only container registry that serves one OCI image layout, and logs
every request with the bytes it sent. For the update tests
(os/tests/updates.py): a VM pulls from it through QEMU's user network
(10.0.2.2), and the log says exactly which blobs an update fetched.

    os/tests/oci-registry.py --layout DIR [--port 5000] [--log FILE]

Every repository name maps to the same layout; a tag is the layout's
org.opencontainers.image.ref.name annotation (what `skopeo copy ...
oci:DIR:TAG` writes). Only what a pull needs is implemented: GET and HEAD
on /v2/, manifests (by tag or digest) and blobs. Standard library only.
"""
import argparse
import http.server
import json
import os
import re
import threading
import time

REF_NAME = "org.opencontainers.image.ref.name"
LOCK = threading.Lock()


def blob_path(layout, digest):
    algo, hexd = digest.split(":", 1)
    if not re.fullmatch(r"[a-f0-9]{64}", hexd) or algo != "sha256":
        return None
    return os.path.join(layout, "blobs", algo, hexd)


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, fmt, *args):  # the JSON log below replaces it
        pass

    def record(self, status, sent, kind, digest=""):
        entry = {"t": round(time.time(), 3), "method": self.command, "path": self.path,
                 "status": status, "bytes": sent, "kind": kind, "digest": digest}
        with LOCK:
            with open(self.server.log_file, "a") as f:
                f.write(json.dumps(entry) + "\n")

    def reply(self, status, body=b"", ctype="application/json", headers=None, kind="api", digest=""):
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Docker-Distribution-API-Version", "registry/2.0")
        for k, v in (headers or {}).items():
            self.send_header(k, v)
        self.end_headers()
        sent = 0
        if self.command != "HEAD":
            self.wfile.write(body)
            sent = len(body)
        self.record(status, sent, kind, digest)

    def manifest(self, ref):
        layout = self.server.layout
        if ref.startswith("sha256:"):
            path = blob_path(layout, ref)
            if path and os.path.exists(path):
                data = open(path, "rb").read()
                mtype = json.loads(data).get("mediaType", "application/vnd.oci.image.manifest.v1+json")
                return data, mtype, ref
            return None
        with open(os.path.join(layout, "index.json")) as f:
            index = json.load(f)
        for m in index.get("manifests", []):
            if m.get("annotations", {}).get(REF_NAME) == ref:
                data = open(blob_path(layout, m["digest"]), "rb").read()
                return data, m["mediaType"], m["digest"]
        return None

    def do_HEAD(self):
        self.do_GET()

    def do_GET(self):
        path = self.path.split("?", 1)[0]
        if path in ("/v2", "/v2/"):
            return self.reply(200, b"{}")
        m = re.fullmatch(r"/v2/(.+)/tags/list", path)
        if m:
            index = json.load(open(os.path.join(self.server.layout, "index.json")))
            tags = sorted(x["annotations"][REF_NAME] for x in index.get("manifests", [])
                          if REF_NAME in x.get("annotations", {}))
            return self.reply(200, json.dumps({"name": m.group(1), "tags": tags}).encode())
        m = re.fullmatch(r"/v2/(.+)/manifests/([^/]+)", path)
        if m:
            found = self.manifest(m.group(2))
            if not found:
                return self.reply(404, b'{"errors":[{"code":"MANIFEST_UNKNOWN"}]}')
            data, mtype, digest = found
            return self.reply(200, data, mtype, {"Docker-Content-Digest": digest}, "manifest", digest)
        m = re.fullmatch(r"/v2/(.+)/blobs/(sha256:[a-f0-9]{64})", path)
        if m:
            digest = m.group(2)
            bp = blob_path(self.server.layout, digest)
            if not bp or not os.path.exists(bp):
                return self.reply(404, b'{"errors":[{"code":"BLOB_UNKNOWN"}]}')
            size = os.path.getsize(bp)
            self.send_response(200)
            self.send_header("Content-Type", "application/octet-stream")
            self.send_header("Content-Length", str(size))
            self.send_header("Docker-Content-Digest", digest)
            self.end_headers()
            sent = 0
            if self.command != "HEAD":
                with open(bp, "rb") as f:
                    while chunk := f.read(1 << 20):
                        try:
                            self.wfile.write(chunk)
                        except (BrokenPipeError, ConnectionResetError):
                            break
                        sent += len(chunk)
            return self.record(200, sent, "blob", digest)
        return self.reply(404, b'{"errors":[{"code":"NAME_UNKNOWN"}]}')


class Server(http.server.ThreadingHTTPServer):
    def handle_error(self, request, client_address):
        pass  # a client closing its connection early is not an error here


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--layout", required=True)
    ap.add_argument("--port", type=int, default=5000)
    ap.add_argument("--bind", default="127.0.0.1")
    ap.add_argument("--log", default="registry-log.jsonl")
    a = ap.parse_args()
    srv = Server((a.bind, a.port), Handler)
    srv.layout = os.path.abspath(a.layout)
    srv.log_file = os.path.abspath(a.log)
    srv.daemon_threads = True
    print(f"serving {srv.layout} on {a.bind}:{a.port}", flush=True)
    srv.serve_forever()


if __name__ == "__main__":
    main()
