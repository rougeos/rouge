#!/usr/bin/env python3
"""A page that is an object, with the real engine (crates/web-cef) and input of the session
(test/app/webPages.tsx). No run of the workflow has that engine, so this one is run by hand or in a job.

- `move`: a page goes to another view with its history, its scroll place and a half-written form;
- `hidden`: a page that no view shows keeps running and stops drawing, and draws again when shown;
- `history`: a followed link, back and forward;
- `error`: the address that was not loaded is told for as long as the engine's page about it is shown, also
  as the first one of a page, and never for a page that the engine does not show one for;
- `new`: a link for a new window is refused unless the app takes the page, which keeps its opener.

The pages come from a server of this script's, on this computer only.

    KIT_WEB_ENGINE=…/kit-web-engine python3 packages/web/test/web_real.py

Exit status: the number of failures."""
import http.server, os, socket, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import key, typed, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer, screenshot  # noqa: E402
from png import read  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webPages.mjs")
# The title says which page this is, what its field holds, where it is scrolled to, whether it thinks it is
# shown, how many times it drew and how often its timer ran.
PAGE = """<!doctype html><meta charset="utf-8"><body style="margin:0;height:3000px;background:%s">
<a id="next" href="/two" style="position:absolute;left:0;top:0;width:100%%;height:60px;display:block">next</a>
<input id="field" style="position:absolute;left:0;top:70px;width:200px;height:30px">
<a href="/three" target="_blank" rel="opener" style="position:absolute;left:0;top:115px;width:200px;height:30px;display:block">another window</a>
<script>
if (location.pathname === "/three" && window.opener) document.body.style.background = "#0000c0";
let drawn = 0, ran = 0;
const say = () => {{ document.title = [location.pathname, field.value, Math.round(scrollY), document.visibilityState, drawn, ran].join("|"); }};
const frame = () => {{ drawn++; requestAnimationFrame(frame); }};
requestAnimationFrame(frame);
setInterval(() => {{ ran++; say(); }}, 100);
for (const t of ["input", "scroll", "visibilitychange"]) addEventListener(t, say);
say();
</script>""".replace("{{", "{").replace("}}", "}")
# One colour a page, seen below the link and the field.
COLOURS = {"/one": ("#00c000", (0, 192, 0)), "/two": ("#c000c0", (192, 0, 192)), "/three": ("#c0c000", (0, 0, 192))}


# Pages that go on by themselves: to where nothing answers, and to a scheme that nothing opens.
LEAVES = """<!doctype html><title>%s</title><script>setTimeout(() => location.href = "%s", 500)</script>"""


class Page(http.server.BaseHTTPRequestHandler):
    def send(self, body):
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/slow":
            time.sleep(30)
            return
        if self.path == "/leaves":
            return self.send((LEAVES % ("leaves", self.server.refused)).encode())
        if self.path == "/astray":
            return self.send((LEAVES % ("astray", "nope://other.example/")).encode())
        body = (PAGE % COLOURS.get(self.path, ("white",))[0]).encode()
        self.send(body)

    def log_message(self, *_):
        pass


def said(a):
    """Path, field, scroll, visibility, frames drawn and timer's runs."""
    parts = (out(a, "title") or "").split("|")
    return (parts[0], parts[1], int(parts[2]), parts[3], *map(int, parts[4:])) if len(parts) == 6 else ("", "", 0, "", 0, 0)


def colour(a, id):
    a.inspect.idle(2)
    path = os.path.join(tempfile.gettempdir(), "web-real.png")
    screenshot(a, path)
    x, y, w, h = find(a.tree(), id)["bounds"]
    return tuple(read(path)[2][round(y + h * 0.8)][round(x + w / 2)][:3])


def is_colour(a, id, page):
    want = COLOURS[page][1]
    return all(abs(got - want[i]) < 8 for i, got in enumerate(colour(a, id)))


def at_top(a, id, down):
    x, y = centre(a, id)
    _, _, _, h = find(a.tree(), id)["bounds"]
    pointer("move", int(x - 100), int(y - h / 2 + down))


def press(a, id, down):
    at_top(a, id, down)
    time.sleep(0.2)
    pointer("click")
    time.sleep(0.3)


def errors(base, refused):
    """A page that was opened on an empty one, as a browser opens its first."""
    at = lambda a: (out(a, "address"), out(a, "error-at"), out(a, "pending"))
    for which, astray in (("", "/astray"), (".from-a-page", "/leaves")):
        a = App(bundle=BUNDLE, size="760x780", painter="shipped",
                env={"KIT_WEB_ENGINE": os.environ["KIT_WEB_ENGINE"], "WEB_START": "about:blank", "WEB_NEXT": f"{base}/two",
                     "WEB_REFUSED": refused, "WEB_SLOW": f"{base}/slow", "WEB_ASTRAY": base + astray})
        try:
            a.wait_first_frame(60)
            a.wait_sockets()
            wait_for(lambda: out(a, "address") == "about:blank" and out(a, "history") == "- -", 100)
            time.sleep(2.0)

            def holds(name, want, seconds=4.0):
                there = wait_for(lambda: at(a) == want, 60)
                # The engine's page loads once more about a second later.
                time.sleep(seconds)
                check(f"web.real.error.{name}{which}", there and at(a) == want, (want, at(a), out(a, "history"), out(a, "title")))

            if which:
                # What a page does by itself: over its document, to where nothing answers.
                a.inspect.act("astray")
                holds("over-its-document", (f"{base}/leaves", refused, "-"))
                continue
            a.inspect.act("refused")
            holds("first", ("about:blank", refused, "-"))
            a.inspect.act("move")
            a.inspect.act("away")
            time.sleep(1.0)
            a.inspect.act("away")
            holds("in-another-view", ("about:blank", refused, "-"), 2.0)
            a.inspect.act("slow")
            holds("asked-for-another", ("about:blank", "-", f"{base}/slow"), 1.0)
            a.inspect.act("stop")
            holds("stopped", ("about:blank", refused, "-"), 2.0)
            a.inspect.act("go")
            holds("corrected", (f"{base}/two", "-", "-"), 2.0)
            a.inspect.act("refused")
            holds("over-a-document", (f"{base}/two", refused, "-"))
            a.inspect.act("back")
            holds("back", (f"{base}/two", "-", "-"), 2.0)
            a.inspect.act("refused")
            a.inspect.act("go")
            holds("replaced", (f"{base}/two", "-", "-"))
            # Nothing comes to show a failure, so the document stays and nothing is said to have failed over it.
            a.inspect.act("astray")
            holds("only-where-shown", (f"{base}/astray", "-", "-"))
        finally:
            a.stop()


def main():
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Page)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    base = f"http://127.0.0.1:{server.server_port}"
    # A port that was free a moment ago: nothing listens there.
    with socket.socket() as free:
        free.bind(("127.0.0.1", 0))
        refused = server.refused = f"http://127.0.0.1:{free.getsockname()[1]}/not-there?q=1#part"
    errors(base, refused)
    # The painter as shipped: the checks' own draws no surface.
    a = App(bundle=BUNDLE, size="760x780", painter="shipped",
            env={"KIT_WEB_ENGINE": os.environ["KIT_WEB_ENGINE"], "WEB_START": f"{base}/one", "WEB_NEXT": f"{base}/two"})
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        loaded = wait_for(lambda: said(a)[0] == "/one" and said(a)[4] > 0, 100)
        check("web.real.loads", loaded and wait_for(lambda: is_colour(a, "left", "/one"), 40), (out(a, "title"), colour(a, "left")))
        time.sleep(0.5)
        press(a, "in-left", 30)
        followed = wait_for(lambda: said(a)[0] == "/two" and out(a, "history") == "back -", 40)
        check("web.real.history.link", followed, (out(a, "title"), out(a, "history"), out(a, "address")))

        time.sleep(0.5)
        press(a, "in-left", 85)
        typed("half")
        # By a key in the page's body: the wheel of the check's pointer does not scroll this engine's page.
        press(a, "in-left", 200)
        key("Page_Down")
        time.sleep(1.0)
        before = said(a)
        check("web.real.move.before", before[1] == "half" and before[2] > 0, before)
        a.inspect.act("move")
        time.sleep(1.0)
        after = said(a)
        check("web.real.move.keeps", after[:3] == before[:3] and out(a, "history") == "back -", (before, after, out(a, "history")))
        check("web.real.move.draws", wait_for(lambda: is_colour(a, "right", "/two")) and not is_colour(a, "left", "/two"), (colour(a, "left"), colour(a, "right")))

        a.inspect.act("away")
        hidden = wait_for(lambda: said(a)[3] == "hidden", 40)
        time.sleep(1.0)
        one = said(a)
        time.sleep(3.0)
        two = said(a)
        check("web.real.hidden.draws-nothing", hidden and two[4] == one[4], (one, two))
        check("web.real.hidden.runs-on", two[5] > one[5], (one, two))
        a.inspect.act("away")
        shown = wait_for(lambda: said(a)[3] == "visible" and said(a)[4] > two[4], 40)
        check("web.real.hidden.draws-again", shown and said(a)[:3] == before[:3] and wait_for(lambda: is_colour(a, "left", "/two")), (before, said(a), colour(a, "left")))

        a.inspect.act("back")
        back = wait_for(lambda: said(a)[0] == "/one" and out(a, "history") == "- forward" and out(a, "address") == f"{base}/one", 40)
        check("web.real.history.back", back and wait_for(lambda: is_colour(a, "left", "/one")), (out(a, "title"), out(a, "history"), out(a, "address"), colour(a, "left")))
        a.inspect.act("forward")
        check("web.real.history.forward", wait_for(lambda: said(a)[0] == "/two" and out(a, "history") == "back -", 40), (out(a, "title"), out(a, "history")))
        a.inspect.act("back")
        wait_for(lambda: said(a)[0] == "/one" and is_colour(a, "left", "/one"), 40)
        time.sleep(0.5)
        press(a, "in-left", 130)
        refused = wait_for(lambda: out(a, "offers") == "1", 40)
        time.sleep(1.0)
        check("web.real.new.refused", refused and said(a)[0] == "/one" and find(a.tree(), "in-opened") is None and is_colour(a, "left", "/one"), (out(a, "offers"), out(a, "title"), colour(a, "left")))
        a.inspect.act("taking")
        press(a, "in-left", 130)
        taken = wait_for(lambda: out(a, "offers") == "2" and find(a.tree(), "in-opened") is not None, 40)
        # Blue: it is the third page and has its opener. Yellow without one.
        check("web.real.new.taken", taken and wait_for(lambda: is_colour(a, "opened", "/three"), 40) and said(a)[0] == "/one", (out(a, "offers"), out(a, "title"), taken and colour(a, "opened")))
        check("web.real.no-error", out(a, "error") == "-" and out(a, "pending") == "-", (out(a, "error"), out(a, "pending")))
    finally:
        a.stop()
        server.shutdown()


main()
print(f"web page object: {len(failures)} failed", flush=True)
sys.exit(len(failures))
