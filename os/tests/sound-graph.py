"""Integrity G24 (integrity_session.py): what each recording hears while it runs, from `pw-dump` on the standard input.

One line for each node that records, and one for g24-null and the test's player: the node, whose client it is, and
what is linked into it, two steps back."""
import json
import sys

dump = json.load(sys.stdin)
of = {kind: {o["id"]: o["info"] for o in dump if o["type"].endswith(f":{kind}") and o.get("info")} for kind in ("Node", "Client", "Link")}


def said(node):
    info = of["Node"].get(node, {})
    p = info.get("props") or {}
    client = p.get("client.id")
    c = (of["Client"].get(client) or {}).get("props") or {}
    whose = "no client" if client is None else (
        f"client {client} " + (f"{c.get('application.name')} {c.get('pipewire.access.portal.app_id') or ''}".strip() if c else "GONE"))
    return f"{node} {p.get('node.name')} ({p.get('media.class')}, {info.get('state')}, {whose})"


def into(node):
    return [(link["output-node-id"], link.get("state")) for link in of["Link"].values() if link["input-node-id"] == node]


for node, info in of["Node"].items():
    p = info.get("props") or {}
    if p.get("media.class") == "Stream/Input/Audio" or p.get("node.name") in ("g24-null", "g24-sound"):
        heard = [f"{said(a)} [{state}]" + "".join(f" <- {said(b)} [{s}]" for b, s in into(a)) for a, state in into(node)]
        print(f"{said(node)} hears: {'; '.join(heard) or 'NOTHING'}")
