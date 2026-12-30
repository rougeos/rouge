#!/usr/bin/env python3
"""The fetch of the terminal's engine (tests/ci/terminal-engine-pull.py), from a registry that
stands in for ghcr.io on this machine. Nothing leaves it."""
import hashlib, io, json, os, platform, shutil, subprocess, sys, tarfile, tempfile, threading, unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PULL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "terminal-engine-pull.py")


def layer(files):
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for name, data in files.items():
            info = tarfile.TarInfo(name)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
    return out.getvalue()


@unittest.skipUnless(platform.system() == "Linux", "OS builds the library for Linux only")
class Pull(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.dir)
        processor = platform.machine()
        self.tag = f"libghostty-vt-{processor}-abc123"
        self.tool = os.path.join(self.dir, "tag")
        with open(self.tool, "w") as f:
            f.write('#!/bin/sh\necho "libghostty-vt-$1-abc123"\n')
        os.chmod(self.tool, 0o755)
        self.pages = {"/token": json.dumps({"token": "t"}).encode()}
        served = self.pages

        class Registry(BaseHTTPRequestHandler):
            def do_GET(self):
                body = served.get(self.path.split("?")[0])
                self.send_response(200 if body is not None else 404)
                self.end_headers()
                self.wfile.write(body or b"")

            def log_message(self, *a):
                pass

        server = ThreadingHTTPServer(("127.0.0.1", 0), Registry)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.registry = f"http://127.0.0.1:{server.server_port}"

    def publish(self, files, served=None):
        data = layer(files)
        digest = "sha256:" + hashlib.sha256(data).hexdigest()
        self.pages[f"/v2/rougeos/rouge-kit-box/manifests/{self.tag}"] = json.dumps({"layers": [{"digest": digest}]}).encode()
        self.pages[f"/v2/rougeos/rouge-kit-box/blobs/{digest}"] = served or data

    def pull(self):
        env = dict(os.environ, KIT_VT_REGISTRY=self.registry, KIT_VT_TAG_TOOL=self.tool, KIT_VT_WORK=os.path.join(self.dir, "work"), no_proxy="*")
        return subprocess.run([sys.executable, PULL], capture_output=True, text=True, env=env)

    def test_says_where_the_library_is(self):
        self.publish({"usr/include/ghostty/vt.h": b"h", "usr/lib/triplet/libghostty-vt.a": b"a"})
        p = self.pull()
        self.assertEqual(p.returncode, 0, p.stderr)
        at = os.path.join(self.dir, "work", self.tag, "usr")
        self.assertEqual(p.stdout, f"export KIT_VT_PREFIX='{at}' KIT_VT_LIBDIR='{at}/lib/triplet'\n")

    def test_a_missing_tag_is_said(self):
        p = self.pull()
        self.assertEqual(p.returncode, 1)
        self.assertIn(f"rouge-kit-box:{self.tag} is not there", p.stderr)
        self.assertEqual(p.stdout, "")

    def test_other_bytes_are_refused(self):
        self.publish({"usr/include/ghostty/vt.h": b"h"}, served=layer({"usr/include/ghostty/vt.h": b"x"}))
        self.assertIn("not what its digest says", self.pull().stderr)

    def test_a_file_outside_is_refused(self):
        self.publish({"../out": b"x"})
        self.assertEqual(self.pull().returncode, 1)
        self.assertFalse(os.path.exists(os.path.join(self.dir, "work", "out")))


if __name__ == "__main__":
    unittest.main()
