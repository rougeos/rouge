#!/usr/bin/env python3
"""A real page in a web view, with the real engine (crates/web-cef) and input of the session
(test/app/webPage.tsx). No run of the workflow has that engine, so this one is run by hand or in a job.

- `selects`: a drag over plain text selects it;
- `copies`: Control+C takes the selected text, and it is pasted into a field of the app's own;
- `follows`: a press on a link to a place in the same page goes there.

The page comes from a server of this script's, on this computer only.

    KIT_WEB_ENGINE=…/kit-web-engine python3 packages/web/test/web_page.py

Exit status: the number of failures."""
import http.server, os, subprocess, sys, threading, time, urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webPage.mjs")
WORDS = "alpha bravo charlie delta echo"
# The words are one line at the page's top, the link is below them. The title says what the page has
# selected, where it is in itself and what it got of the pointer.
HTML = f"""<!doctype html><meta charset="utf-8"><body style="margin:0;font:20px/40px sans-serif;height:2000px">
<p style="margin:0;white-space:nowrap">{WORDS}</p>
<a href="#went" style="position:absolute;left:0;top:80px;width:300px;line-height:40px;background:#ddd">a link to follow</a>
<p id="went" style="position:absolute;left:0;top:1200px">there</p>
<script>
const seen = [];
const say = () => {{ document.title = [String(getSelection()).trim(), location.hash, seen.join(" ")].join("|"); }};
for (const t of ["mousedown", "mousemove", "mouseup", "mouseleave", "selectstart", "dragstart", "click", "focus", "blur"])
  addEventListener(t, e => {{ const w = `${{t}}:${{e.button}},${{e.buttons}},${{e.detail}}`; if (seen.at(-1) !== w && seen.length < 40) seen.push(w); say(); }}, true);
addEventListener("selectionchange", say);
addEventListener("hashchange", say);
seen.push("ready");
say();
</script>"""


class Page(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = HTML.encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


def said(a):
    """The page's selection, its place in itself and what it saw."""
    parts = (out(a, "title") or "").split("|")
    return parts if len(parts) == 3 else ["", "", ""]


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    # The painter as shipped: the checks' own draws no surface.
    a = App(bundle=BUNDLE, size=None, painter="shipped",
            env={"KIT_WEB_ENGINE": os.environ["KIT_WEB_ENGINE"], "WEB_START": "data:text/html;charset=utf-8," + urllib.parse.quote(HTML) if os.environ.get("WEB_DATA_PAGE") else f"http://127.0.0.1:{server.server_port}/"})
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        for _ in range(100):
            if "ready" in said(a)[2]:
                break
            time.sleep(0.2)
        check("web.page.loads", "ready" in said(a)[2], out(a, "title"))
        time.sleep(1.0)
        x, y = centre(a, "page")
        _, _, w, h = find(a.tree(), "page")["bounds"]
        left, top = x - w / 2, y - h / 2
        at = lambda px, py: pointer("move", int(left + px), int(top + py))

        at(2, 20)
        time.sleep(0.2)
        pointer("down")
        for px in range(40, 381, 40):
            at(px, 20)
            time.sleep(0.05)
        pointer("up")
        selects = wait_for(lambda: said(a)[0] == WORDS)
        check("web.page.selects", selects, said(a))
        key("ctrl+c")
        time.sleep(0.5)
        got = subprocess.run(["wl-paste", "-n"], capture_output=True, text=True, timeout=10)
        print("CLIP", repr(got.stdout[:80]), repr(got.stderr[:120]), flush=True)
        fx, fy = centre(a, "field")
        pointer("move", int(fx), int(fy))
        pointer("click")
        time.sleep(0.5)
        key("ctrl+v")
        copies = wait_for(lambda: (out(a, "field") or "").strip() == WORDS)
        check("web.page.copies", copies, out(a, "field"))

        time.sleep(1.0)
        at(40, 100)
        time.sleep(0.2)
        pointer("click")
        follows = wait_for(lambda: said(a)[1] == "#went")
        check("web.page.follows", follows, said(a))
    finally:
        a.stop()
        server.shutdown()


main()
print(f"web page: {len(failures)} failed", flush=True)
sys.exit(len(failures))
