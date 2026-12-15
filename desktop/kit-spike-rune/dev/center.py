#!/usr/bin/env python3
"""Print the centre (logical px) of the node with the given key: center.py SOCKET KEY [WINDOW]"""
import json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rune_inspect import call  # noqa: E402

params = {"window": sys.argv[3]} if len(sys.argv) > 3 else {}
tree = call(sys.argv[1], "tree", params)[0]


def find(n):
    if isinstance(n, dict):
        if n.get("key") == sys.argv[2]:
            return n
        n = list(n.values())
    if isinstance(n, list):
        for v in n:
            r = find(v)
            if r:
                return r


b = find(tree)["bounds"]
print(int(b[0] + b[2] / 2), int(b[1] + b[3] / 2))
