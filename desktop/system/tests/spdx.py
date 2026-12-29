"""Which licenses pass with no decision of their own, read from an SPDX expression. The one rule of
both checks: the system helper's (licences.py) and the list of notices (kit/tests/ci/notices.py).
Another license is the owner's word each time (D477): it is not added here. The set is for what others
wrote; our own code is GPL-3.0-only outside kit/ (kit/tests/ci/license_border.py), and no package of
others under it passes by this rule."""
import re

ALLOWED = re.compile(r"^(MIT|MIT-0|Apache-2\.0|ISC|BSD-[0-9]-Clause|0BSD|Unicode-3\.0|Unicode-DFS-2016)$")


def has_allowed_choice(expr):
    """True when the SPDX expression can be taken under an allowed license: an OR offers a choice,
    an AND needs both, a WITH exception does not change the license it is on. "A/B" is the old
    way some crates write "A OR B"."""
    tokens = re.findall(r"\(|\)|[A-Za-z0-9.+-]+", expr.replace("/", " OR "))
    if not tokens:
        return False
    pos = 0

    def primary():
        nonlocal pos
        if tokens[pos] == "(":
            pos += 1
            v = disjunction()
            pos += 1  # ")"
            return v
        name = tokens[pos]
        pos += 1
        if pos < len(tokens) and tokens[pos] == "WITH":
            pos += 2
        return bool(ALLOWED.match(name.rstrip("+")))

    def conjunction():
        nonlocal pos
        v = primary()
        while pos < len(tokens) and tokens[pos] == "AND":
            pos += 1
            v = primary() and v
        return v

    def disjunction():
        nonlocal pos
        v = conjunction()
        while pos < len(tokens) and tokens[pos] == "OR":
            pos += 1
            v = conjunction() or v
        return v

    return disjunction()
