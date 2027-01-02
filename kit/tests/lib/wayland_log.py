"""An app's own requests to the compositor, read from its log (WAYLAND_DEBUG=client)."""
import re

# A request as either of the libraries' own tracing writes it: `wl_surface#23.commit()`, `wl_surface@23.commit()`.
REQUEST = re.compile(r"->\s+(\w+)[@#](\d+)\.(\w+)\s*\(([^\n]*)\)")
OBJECT = re.compile(r"(\w+)[@#](\d+)")


def requests(log, since=0):
    """An app's own requests (WAYLAND_DEBUG=client) from a place in its log, in order."""
    with open(log, errors="replace") as f:
        f.seek(since)
        return [m.groups() for m in map(REQUEST.search, f) if m]
