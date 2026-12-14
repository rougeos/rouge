#!/usr/bin/env python3
"""Which CSS constructs that utility-class generators (Tailwind v4 in particular) emit does
GTK 4's CSS parser accept? Loads each snippet into a Gtk.CssProvider and records parsing
errors. Needs a display (run inside the session: tools/run.sh -- python3 tools/gtk-css-probe.py)."""
import json, sys
import gi

gi.require_version("Gtk", "4.0")
from gi.repository import Gtk  # noqa: E402

Gtk.init()
SNIPPETS = {
    "custom property + var()": ".a { --x: 4px; padding: var(--x); }",
    "var() with fallback": ".a { padding: var(--missing, 4px); }",
    "calc(var() * n)": ".a { --spacing: 0.25rem; padding: calc(var(--spacing) * 4); }",
    "rem unit": ".a { padding: 1rem; }",
    "oklch() colour": ".a { color: oklch(0.63 0.26 27); }",
    "color-mix()": ".a { color: color-mix(in oklab, red 50%, transparent); }",
    "relative colour": ".a { color: rgb(from red r g b / 50%); }",
    "@layer": "@layer utilities { .a { color: red; } }",
    "@property": "@property --tw-shadow { syntax: '*'; inherits: false; initial-value: 0 0 #0000; }",
    ":where()": ":where(.a) { color: red; }",
    ":is()": ":is(.a, .b) { color: red; }",
    ":not() with class": ".a:not(.b) { color: red; }",
    "escaped class name (hover\\:bg-red)": ".hover\\:bg-red:hover { background: red; }",
    "escaped fraction (w-1\\/2)": ".w-1\\/2 { min-width: 50px; }",
    "box-shadow list built from vars": ".a { --s1: 0 1px 2px rgba(0,0,0,.1); --s2: 0 4px 8px rgba(0,0,0,.1); box-shadow: var(--s1), var(--s2); }",
    "transition with var() duration": ".a { --d: 150ms; transition: background var(--d) ease-out; }",
    "transform: translate + scale": ".a { transform: translateY(-4px) scale(1.02); }",
    "transform via var()": ".a { --tw-scale: 1.02; transform: scale(var(--tw-scale)); }",
    "@media (prefers-color-scheme)": "@media (prefers-color-scheme: dark) { .a { color: white; } }",
    "@media (min-width) breakpoint": "@media (min-width: 640px) { .a { color: red; } }",
    "display: flex": ".a { display: flex; }",
    "gap": ".a { gap: 8px; }",
    "width / height": ".a { width: 100px; height: 20px; }",
    "min-width / min-height": ".a { min-width: 100px; min-height: 20px; }",
    "border-radius": ".a { border-radius: 12px; }",
    "linear-gradient": ".a { background-image: linear-gradient(135deg, red, blue); }",
    "filter: blur()": ".a { filter: blur(4px); }",
    "backdrop-filter": ".a { backdrop-filter: blur(8px); }",
    "text-overflow / ellipsis": ".a { text-overflow: ellipsis; }",
    "font-variant-numeric": ".a { font-variant-numeric: tabular-nums; }",
    "@keyframes + animation": "@keyframes k { from { opacity: 0; } to { opacity: 1; } } .a { animation: k 1s infinite; }",
    "outline": ".a { outline: 2px solid red; outline-offset: 2px; }",
    "nesting (&)": ".a { & .b { color: red; } }",
}
out = {}
for name, css in SNIPPETS.items():
    errs = []
    p = Gtk.CssProvider()
    p.connect("parsing-error", lambda _p, _s, e, errs=errs: errs.append(e.message))
    p.load_from_string(css)
    out[name] = "ok" if not errs else "; ".join(errs)
print(json.dumps({"gtk": f"{Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}", "results": out}, indent=1))
