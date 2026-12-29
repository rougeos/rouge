"""G46's own parts (integrity_links.py, links-guest.py) with no machine."""
import importlib.util
import os
import struct
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import integrity_links  # noqa: E402


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


guest = load("links_guest", os.path.join(HERE, "links-guest.py"))
asks = {"__name__": "asks"}
exec(guest.ASKS, asks)


class Messages(unittest.TestCase):
    def test_what_is_written_is_read_back(self):
        sig, body, _ = asks["opens"]("OpenURI", "https://example.invalid/é")
        data = asks["message"](7, "/a/b", "org.example.Name", "org.example.Interface", "OpenURI", sig, body)
        kind, fields, got, rest = asks["parse"](data + b"next")
        self.assertEqual((kind, got, rest), (1, body, b"next"))
        self.assertEqual(fields, {1: "/a/b", 6: "org.example.Name", 2: "org.example.Interface", 3: "OpenURI", 8: "ssa{sv}"})
        self.assertIsNone(asks["parse"](data[:-1]))
        self.assertEqual(len(body) % 8, 0)
        self.assertEqual(struct.unpack_from("<I", body)[0], 0)

    def test_a_descriptor_is_named_in_the_header(self):
        sig, body, fd = asks["opens"]("OpenFile", os.devnull)
        os.close(fd)
        fields = asks["parse"](asks["message"](1, "/a", "a.b", "a.b", "OpenFile", sig, body, 1))[1]
        self.assertEqual((fields[8], fields[9], len(body)), ("sha{sv}", 1, 16))


def request(app, choices, content):
    """A ChooseApplication's body as the front end writes it."""
    a, pad, text = asks, asks["pad"], asks["text"]
    body = pad(text("/a/handle"), 4) + text(app)
    body = pad(body, 4) + text("")
    words = b""
    for choice in choices:
        words = pad(words, 4) + text(choice)
    body = pad(body, 4) + struct.pack("<I", len(words)) + words
    entries = b""
    for key, value in (("last_choice", "x"), ("content_type", content), ("uri", "t2597-app://x")):
        entries = pad(entries, 8) + pad(text(key) + b"\x01s\0", 4) + text(value)
    body = pad(body, 4) + struct.pack("<I", len(entries))
    return pad(body, 8) + entries


class StandIn(unittest.TestCase):
    def test_the_request_is_read(self):
        got = guest.read_request(request("org.example.Ask", ["a.B", "a.B.links"], "x-scheme-handler/t2597-app"))
        self.assertEqual(got, ("org.example.Ask", ["a.B", "a.B.links"], "x-scheme-handler/t2597-app"))
        self.assertEqual(guest.read_request(request("", [], "x-scheme-handler/x2")), ("", [], "x-scheme-handler/x2"))

    def test_only_the_browsers_link_to_the_one_app_is_handed_over(self):
        one = {"parameters": {"kind": "app", "apps": [{"id": "a.b.C", "entries": ["a.b.C"]}]}}
        two = {"parameters": {"kind": "app", "apps": one["parameters"]["apps"] + [{"id": "a.b.D", "entries": ["a.b.D"]}]}}
        system = {"parameters": {"kind": "system", "apps": one["parameters"]["apps"]}}
        self.assertEqual(guest.chosen(one, ["a.b.C", "a.b.D"], "x.Browser", "x.Browser"), "a.b.C")
        for declaring, choices, asker, browser in (
                (one, ["a.b.C"], "x.Other", "x.Browser"), (one, ["a.b.C"], "", None), (one, ["a.b.D"], "x", "x"),
                (two, ["a.b.C", "a.b.D"], "x", "x"), (system, ["a.b.C"], "x", "x"), ({"error": "no"}, ["a.b.C"], "x", "x")):
            self.assertIsNone(guest.chosen(declaring, choices, asker, browser), (declaring, choices, asker, browser))


class Rows(unittest.TestCase):
    def test_a_place_to_press_is_clear_of_the_other_window(self):
        app, other = [320, 250, 640, 300], [490, 80, 300, 640]
        for rect, clear_of in ((app, other), (other, app)):
            x, y = integrity_links.free_point(rect, clear_of)
            self.assertTrue(rect[0] < x < rect[0] + rect[2] and rect[1] < y < rect[1] + rect[3])
            self.assertFalse(clear_of[0] <= x <= clear_of[0] + clear_of[2] and clear_of[1] <= y <= clear_of[1] + clear_of[3])
        self.assertIsNone(integrity_links.free_point([10, 10, 100, 100], [0, 0, 500, 500]))

    def test_a_start_counts_only_as_it_should_be(self):
        link = integrity_links.LINK.format(1)
        good = [integrity_links.FIRST, link, "yes", "no", "0::/user.slice/app.slice/x.scope"]
        is_right = lambda opened: integrity_links.opened_is(opened, integrity_links.FIRST, link)  # noqa: E731
        self.assertTrue(is_right([good]))
        for bad in ([], [good, good], [[integrity_links.SECOND, *good[1:]]], [[good[0], link + "x", *good[2:]]],
                    [[*good[:2], "no", *good[3:]]], [[*good[:3], "yes", good[4]]],
                    [[*good[:4], f"0::/app-flatpak-{integrity_links.APP}-1.scope"]]):
            self.assertFalse(is_right(bad), bad)
        self.assertTrue(integrity_links.opened_is([], None, link))
        self.assertFalse(integrity_links.opened_is([good], None, link))


if __name__ == "__main__":
    unittest.main()
