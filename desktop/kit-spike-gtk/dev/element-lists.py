#!/usr/bin/env python3
"""Desk check: which of GTK 4's run-time libraries have elements in freedesktop-sdk (release
26.08) and in GNOME's BuildStream project (gnome-build-meta, elements/sdk). Reads the public
repository trees over the forges' APIs and prints the matches.
    dev/element-lists.py OUTDIR"""
import json, os, sys, urllib.request

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
SRC = {
    "fdo": "https://gitlab.com/api/v4/projects/freedesktop-sdk%2Ffreedesktop-sdk/repository/tree?path=elements/components&ref=release/26.08",
    "gbm": "https://gitlab.gnome.org/api/v4/projects/GNOME%2Fgnome-build-meta/repository/tree?path=elements/sdk&ref=master",
}
lists = {}
for k, url in SRC.items():
    names = []
    for page in range(1, 15):
        with urllib.request.urlopen(f"{url}&per_page=100&page={page}", timeout=30) as r:
            items = json.load(r)
        if not items:
            break
        names += [i["name"] for i in items]
    lists[k] = names
    open(os.path.join(out, f"{k}.txt"), "w").write("\n".join(names) + "\n")
    print(k, len(names))
want = ["glib", "cairo", "pango", "harfbuzz", "fribidi", "fontconfig", "freetype", "pixman", "libpng", "libjpeg",
        "libtiff", "gdk-pixbuf", "graphene", "libepoxy", "libxkbcommon", "wayland", "vulkan", "mesa", "at-spi2-core",
        "gtk", "gtk4", "gtk3", "libadwaita", "gtk4-layer-shell", "gtk-layer-shell", "librsvg", "libcloudproviders",
        "sqlite", "fcitx", "ibus", "libdrm", "appstream", "colord", "cups", "tracker", "gstreamer", "libsass", "sassc"]
for w in want:
    hit = {k: [n for n in v if n.removesuffix(".bst") == w or n.startswith(w + "-") or n.startswith(w + ".")] for k, v in lists.items()}
    print(f"{w:20} fdo: {', '.join(hit['fdo']) or '-':40} gnome: {', '.join(hit['gbm']) or '-'}")
