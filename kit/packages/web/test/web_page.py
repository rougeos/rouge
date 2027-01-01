#!/usr/bin/env python3
"""A real page in a web view, with the real engine (crates/web-cef) and input of the session
(test/app/webPage.tsx). No run of the workflow has that engine, so this one is run by hand or in a job.

- `selects`: a drag over plain text selects it;
- `copies`, `cuts`, `pastes`: Control+C, Control+X and Control+V between the page and a field of the app's own;
- `password`: nothing of a password's field gets to the clipboard, of one in a closed or an open shadow
  root and by Select All neither;
- `unasked`: what a page's script writes to its clipboard by itself, or at a press on a button of the page's,
  is not on the desktop's;
- `reads`: a script that asks for the clipboard gets nothing;
- `follows`: a press on a link to a place in the same page goes there.

The page comes from a server of this script's, on this computer only.

    KIT_WEB_ENGINE=…/kit-web-engine python3 packages/web/test/web_page.py

On macOS the keys and presses are posted through the system (mac_input.py's, which needs a session that takes
them: the hosted runner), and `unasked`, `button-writes-nothing` and `reads` are not asked.

Exit status: the number of failures."""
import http.server, os, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from reading import out  # noqa: E402

IS_MAC = sys.platform == "darwin"

BUNDLE = os.path.join(HERE, "app", "dist", "webPage.mjs")
WORDS = "alpha bravo charlie delta echo"
SECRET = "hunter2"
# The words are one line at the page's top, the link is below them, then a text to cut, three password fields
# (the second in a closed shadow root, the third in an open one) and a button that writes to the clipboard. The title says what the page
# has selected, where it is in itself, what it saw of the pointer, what is in its text, what it got of the
# clipboard and how often its button was pressed. It asks for the clipboard at every key and twice a second,
# and writes to it by itself while nothing is selected.
HTML = f"""<!doctype html><meta charset="utf-8"><body style="margin:0;font:20px/40px sans-serif;height:2000px">
<p style="margin:0;white-space:nowrap">{WORDS}</p>
<a href="#went" style="position:absolute;left:0;top:80px;width:300px;line-height:40px;background:#ddd">a link to follow</a>
<textarea id="area" style="position:absolute;left:0;top:130px;width:300px;height:50px;font:16px sans-serif">to be cut</textarea>
<input type="password" value="{SECRET}" style="position:absolute;left:0;top:190px;width:300px;height:30px">
<div id="shadow" style="position:absolute;left:0;top:230px;width:300px;height:30px"></div>
<div id="opened" style="position:absolute;left:0;top:310px;width:300px;height:30px"></div>
<button id="writes" style="position:absolute;left:0;top:270px;width:300px;height:36px">write to the clipboard</button>
<p id="went" style="position:absolute;left:0;top:1200px">there</p>
<script>
const seen = [], got = new Set();
let presses = 0;
const say = () => {{ document.title = [String(getSelection()).trim().slice(0, 60), location.hash, seen.join(" "), area.value, [...got].join(","), presses].join("|"); }};
shadow.attachShadow({{ mode: "closed" }}).innerHTML = '<input type="password" value="{SECRET}" style="width:300px;height:30px">';
opened.attachShadow({{ mode: "open" }}).innerHTML = '<input type="password" value="{SECRET}" style="width:300px;height:30px">';
const write = (text) => {{
  navigator.clipboard && navigator.clipboard.writeText(text).catch(() => {{}});
  const set = (e) => {{ e.clipboardData.setData("text/plain", text); e.preventDefault(); }};
  addEventListener("copy", set, true);
  document.execCommand("copy");
  removeEventListener("copy", set, true);
}};
const read = () => {{
  navigator.clipboard && navigator.clipboard.readText().then((t) => {{ if (t) {{ got.add("read:" + t.slice(0, 20)); say(); }} }}, () => {{}});
  if (document.execCommand("paste")) got.add("exec");
}};
writes.addEventListener("click", () => {{ presses++; write("from the button"); read(); say(); }});
if ({"false" if IS_MAC else "true"}) setInterval(() => {{ if (!String(getSelection()) && document.activeElement !== area) write("by itself"); read(); }}, 500);
addEventListener("keydown", read, true);
addEventListener("paste", (e) => {{ got.add("paste-event:" + e.clipboardData.getData("text/plain").slice(0, 20)); say(); }}, true);
for (const t of ["mousedown", "mouseup", "click"])
  addEventListener(t, e => {{ const w = `${{t}}:${{e.button}}`; if (!seen.includes(w)) seen.push(w); say(); }}, true);
for (const t of ["selectionchange", "hashchange", "input"]) addEventListener(t, say, true);
seen.push("ready");
say();
</script>"""


def wait_for(holds, timeout=10.0):
    end = time.time() + timeout
    while not holds() and time.time() < end:
        time.sleep(0.1)
    return bool(holds())


class LinuxHand:
    """The session's own keyboard and pointer, at the window's points."""

    def move(self, x, y):
        pointer("move", int(x), int(y))

    def click(self):
        pointer("click")

    def drag(self, x0, x1, y):
        self.move(x0, y)
        time.sleep(0.2)
        pointer("down")
        for step in range(1, 11):
            self.move(x0 + (x1 - x0) * step / 10, y)
            time.sleep(0.05)
        pointer("up")

    def command(self, letter):
        """The platform's shortcut of a letter."""
        from driving import key
        key("ctrl+" + letter)

    def type(self, text):
        from driving import typed
        typed(text)


class MacHand:
    CODES = {"a": 0, "c": 8, "x": 7, "v": 9}

    def __init__(self, app, work):
        sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
        from mac_input import POINTER_SRC, Window
        helper = os.path.join(work, "macpointer")
        subprocess.run(["swiftc", "-O", "-o", helper, POINTER_SRC], check=True)
        self.window, self.at = Window(app, helper), (0, 0)
        self.window.run("activate", app.p.pid)

    def move(self, x, y):
        self.at = self.window.on_screen(x, y)
        self.window.post("move", *self.at)

    def click(self):
        self.window.post("click", *self.at)

    def drag(self, x0, x1, y):
        end = self.window.on_screen(x1, y)
        self.window.post("drag", *self.window.on_screen(x0, y), *end)
        # A release that is posted by itself is lost now and then on the hosted runner (macpointer's `release`).
        for _ in range(2):
            time.sleep(0.3)
            self.window.post("up", 0, *end)

    def command(self, letter):
        self.window.post("cmdkey", self.CODES[letter])

    def type(self, text):
        self.window.post("type", text)


def middle(a, id):
    """The middle of the element, where the hand points."""
    if not IS_MAC:
        return centre(a, id)
    x, y, w, h = find(a.tree(), id)["bounds"]
    return x + w / 2, y + h / 2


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
    """The page's selection, its place in itself, what it saw, its text, what it got and its button's presses."""
    parts = (out(a, "title") or "").split("|")
    return parts if len(parts) == 6 else [""] * 6


def main(work):
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    # The painter as shipped: the checks' own draws no surface.
    a = App(bundle=BUNDLE, size=None, painter="shipped",
            env={"KIT_WEB_ENGINE": os.environ["KIT_WEB_ENGINE"], "WEB_START": f"http://127.0.0.1:{server.server_port}/"})
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        for _ in range(100):
            if "ready" in said(a)[2]:
                break
            time.sleep(0.2)
        check("web.page.loads", "ready" in said(a)[2], out(a, "title"))
        time.sleep(1.0)
        hand = MacHand(a, work) if IS_MAC else LinuxHand()
        x, y = middle(a, "page")
        _, _, w, h = find(a.tree(), "page")["bounds"]
        left, top = x - w / 2, y - h / 2
        at = lambda px, py: hand.move(left + px, top + py)

        # A press is left of 70 points where it can be: the hosted Mac runner has a dialog of the system's beside it.
        def press(px, py):
            """A press in the page. Whether the app's field lost the keyboard to it."""
            at(px, py)
            time.sleep(0.1)
            hand.click()
            time.sleep(0.6)
            return "focused" not in (find(a.tree(), "field").get("states") or [])

        def in_field(words):
            hand.move(*middle(a, "field"))
            hand.click()
            time.sleep(0.3)
            hand.command("a")
            hand.type(words)
            hand.command("a")

        def hold(words):
            """Puts it on the clipboard, by the app's own field."""
            in_field(words)
            hand.command("c")

        def on_clipboard(wanted):
            """What the app's own field pastes."""
            time.sleep(0.8)
            in_field("other")
            hand.command("v")
            wait_for(lambda: (out(a, "field") or "").strip() == wanted)
            return (out(a, "field") or "").strip()

        hand.drag(left + 2, left + 380, top + 20)
        selects = wait_for(lambda: said(a)[0] == WORDS)
        check("web.page.selects", selects, said(a))
        hand.command("c")
        got = on_clipboard(WORDS)
        check("web.page.copies", got == WORDS, got)

        press(40, 155)
        hand.command("a")
        time.sleep(0.3)
        hand.command("x")
        cut = wait_for(lambda: said(a)[3] == "")
        got = on_clipboard("to be cut")
        check("web.page.cuts", cut and got == "to be cut", (got, said(a)))

        hold("pasted in")
        press(40, 155)
        hand.command("v")
        pastes = wait_for(lambda: said(a)[3] == "pasted in")
        check("web.page.pastes", pastes, said(a))

        for name, py in (("own", 205), ("shadow", 245), ("open-shadow", 325)):
            hold("sentinel")
            reached = press(40, py)
            hand.command("a")
            time.sleep(0.3)
            hand.command("c")
            time.sleep(0.5)
            hand.command("x")
            got = on_clipboard("sentinel")
            check(f"web.page.password.{name}", reached and got == "sentinel", (reached, got))
        # All of the page, from a place that is no field.
        press(350, 100)
        hold("sentinel")
        press(350, 100)
        hand.command("a")
        time.sleep(0.5)
        hand.command("c")
        time.sleep(1.0)
        in_field("other")
        hand.command("v")
        time.sleep(0.5)
        got = out(a, "field") or ""
        check("web.page.password.select-all", SECRET not in got and WORDS in got, got[:200])

        if not IS_MAC:
            press(350, 100)
            hold("sentinel")
            time.sleep(1.5)
            got = on_clipboard("sentinel")
            check("web.page.unasked", got == "sentinel", got)
            hold("sentinel")
            press(100, 288)
            pressed = wait_for(lambda: said(a)[5] == "1")
            got = on_clipboard("sentinel")
            check("web.page.button-writes-nothing", pressed and got == "sentinel", (pressed, got))
            check("web.page.reads", said(a)[4] == "" and "sentinel" not in said(a)[3], said(a))

        time.sleep(1.0)
        press(40, 100)
        follows = wait_for(lambda: said(a)[1] == "#went")
        check("web.page.follows", follows, said(a))
    finally:
        a.stop()
        server.shutdown()


with tempfile.TemporaryDirectory(prefix="wp-") as folder:
    main(folder)
print(f"web page: {len(failures)} failed", flush=True)
sys.exit(len(failures))
