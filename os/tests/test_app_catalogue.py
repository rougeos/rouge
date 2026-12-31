#!/usr/bin/env python3
"""os/tools/app-catalogue (task T669): what it writes, that the same input
gives the same bytes, and what it refuses. The drawing of the PNGs is tried
where rsvg-convert is."""
import gzip
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import unittest

TOOL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../tools/app-catalogue")
ID = "com.example.App"
SVG = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><defs><path id="a" d="M0 0h16v16z"/></defs><use href="#a"/>'
       '<rect fill="url(&quot;#a&quot;)"/><style>rect { fill: url(#a) }</style></svg>')
METAINFO = f"""<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application"><id>{ID}</id><name>App</name><summary>Does a thing</summary>
<description><p>A longer text.</p></description></component>
"""


def png(size, width=None):
    return b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR" + struct.pack(">II", width or size, size)


class Catalogue(unittest.TestCase):
    def setUp(self):
        self.app = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.app)
        self.out = os.path.join(self.app, "entry.xml.gz")
        self.write(f"export/share/icons/hicolor/scalable/apps/{ID}.svg", SVG)
        self.write(f"export/share/metainfo/{ID}.metainfo.xml", METAINFO)
        for n in (64, 128):
            self.write(f"files/share/app-info/icons/flatpak/{n}x{n}/{ID}.png", png(n))

    def write(self, path, data):
        path = os.path.join(self.app, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(data.encode() if isinstance(data, str) else data)

    def run_tool(self, *args):
        return subprocess.run([sys.executable, "-I", TOOL, *args], capture_output=True, text=True)

    def entry(self, version="1.2.0", date="2026-01-31"):
        return self.run_tool("entry", self.app, ID, version, date, self.out)

    def refused(self, words):
        r = self.entry()
        self.assertEqual(r.returncode, 1, r.stderr)
        self.assertIn(words, r.stderr)
        self.assertEqual(len(r.stderr.strip().splitlines()), 1, r.stderr)
        self.assertFalse(os.path.exists(self.out))

    def test_entry(self):
        r = self.entry()
        self.assertEqual(r.returncode, 0, r.stderr)
        with gzip.open(self.out) as f:
            xml = f.read().decode()
        for said in (f"<id>{ID}</id>", "<name>App</name>", "A longer text.", f'<icon type="cached" width="128" height="128">{ID}.png</icon>',
                     '<release version="1.2.0" date="2026-01-31" />'):
            self.assertIn(said, xml)
        self.assertEqual(self.run_tool("released", self.out).stdout, "1.2.0 2026-01-31\n")

    @unittest.skipUnless(shutil.which("rsvg-convert"), "no rsvg-convert here")
    def test_pack(self):
        r = self.run_tool("pack", self.app, ID)
        self.assertEqual(r.returncode, 0, r.stderr)
        path = os.path.join(self.app, f"files/share/app-info/xmls/{ID}.xml.gz")
        with open(path, "rb") as f:
            packed = f.read()
        xml = gzip.decompress(packed).decode()
        self.assertIn("<name>App</name>", xml)
        self.assertNotIn("release", xml)
        # The published entry is the packed one with the release added.
        self.assertEqual(self.entry().returncode, 0)
        with gzip.open(self.out) as f:
            published = f.read().decode()
        self.assertEqual(published.replace('<releases><release version="1.2.0" date="2026-01-31" /></releases>', ""), xml)

    def test_same_bytes(self):
        self.entry()
        with open(self.out, "rb") as f:
            first = f.read()
        time.sleep(1.1)  # a time in the compressed file would differ
        self.entry()
        with open(self.out, "rb") as f:
            self.assertEqual(f.read(), first)

    def test_no_icon(self):
        os.unlink(os.path.join(self.app, f"export/share/icons/hicolor/scalable/apps/{ID}.svg"))
        self.refused("has no icon")

    def test_no_png(self):
        os.unlink(os.path.join(self.app, f"files/share/app-info/icons/flatpak/64x64/{ID}.png"))
        self.refused("has no icon of 64 pixels")

    def test_png_of_another_size(self):
        self.write(f"files/share/app-info/icons/flatpak/128x128/{ID}.png", png(128, 256))
        self.refused("not a PNG of 128 by 128")

    def test_not_square(self):
        for said in ('viewBox="0 0 16 8"', 'width="16" height="8"', ""):
            self.write(f"export/share/icons/hicolor/scalable/apps/{ID}.svg", f'<svg xmlns="http://www.w3.org/2000/svg" {said}/>')
            self.refused("not square")

    def test_outside_file(self):
        for inside in ('<image href="/etc/passwd"/>', '<image xmlns:x="http://www.w3.org/1999/xlink" x:href="a.png"/>',
                       '<rect fill="url(other.svg#a)"/>', "<style>@import 'a.css';</style>",
                       "<style>rect { fill: url('https://example.invalid/a') }</style>"):
            self.write(f"export/share/icons/hicolor/scalable/apps/{ID}.svg",
                       f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">{inside}</svg>')
            self.refused("names an outside file")

    def test_document_type(self):
        self.write(f"export/share/icons/hicolor/scalable/apps/{ID}.svg",
                   '<!DOCTYPE svg [<!ENTITY a SYSTEM "file:///etc/passwd">]><svg viewBox="0 0 1 1">&a;</svg>')
        self.refused("declares a document type")

    def test_another_apps_id(self):
        self.write(f"export/share/metainfo/{ID}.metainfo.xml", METAINFO.replace(f"<id>{ID}</id>", "<id>com.example.Other</id>"))
        self.refused("another app's id: com.example.Other")

    def test_version_and_date(self):
        for version, date, words in (("", "2026-01-31", "version"), ("1 2", "2026-01-31", "version"), ("1", "31/01/2026", "date")):
            r = self.entry(version, date)
            self.assertEqual(r.returncode, 1)
            self.assertIn(words, r.stderr)

    @unittest.skipUnless(shutil.which("rsvg-convert"), "no rsvg-convert here")
    def test_icons_same_bytes(self):
        drawn = []
        for _ in range(2):
            r = self.run_tool("pack", self.app, ID)
            self.assertEqual(r.returncode, 0, r.stderr)
            with open(os.path.join(self.app, f"files/share/app-info/icons/flatpak/128x128/{ID}.png"), "rb") as f:
                drawn.append(f.read())
        self.assertEqual(drawn[0], drawn[1])


if __name__ == "__main__":
    unittest.main()
