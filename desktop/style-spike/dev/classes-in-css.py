#!/usr/bin/env python3
"""Print the utility class names that a stylesheet has a rule for, one per line.

  dev/classes-in-css.py FILE.css [CANDIDATES.txt]

With CANDIDATES, print only the candidate classes found (so the output of two generators
over the same candidate list can be compared with comm).
"""
import re
import sys

css = open(sys.argv[1]).read()
# A class selector: a dot followed by an identifier that may contain escapes.
names = set()
for m in re.finditer(r"\.((?:\\.|[A-Za-z0-9_-])+)", css):
    names.add(re.sub(r"\\(.)", r"\1", m.group(1)))
if len(sys.argv) > 2:
    cands = [l.strip() for l in open(sys.argv[2]) if l.strip()]
    for c in cands:
        if c in names:
            print(c)
else:
    for n in sorted(names):
        print(n)
