#!/usr/bin/env python3
"""Serves web_gestures.html and writes what it was given, one event a line.

    web_gestures.py PORT LOG
"""
import http.server, json, os, sys

PAGE = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "web_gestures.html"), "rb").read()


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(PAGE)))
        self.end_headers()
        self.wfile.write(PAGE)

    def do_POST(self):
        said = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        with open(sys.argv[2], "a") as f:
            for e in said["events"]:
                f.write(json.dumps({"who": said["who"], **e}) + "\n")
        self.send_response(204)
        self.end_headers()

    def log_message(self, *_):
        pass


http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
