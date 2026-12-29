"""Where a key's frame spends its time on the interface thread, from the renderer's own interaction
timing, which posts each key's phases to a local collector: here, a small one. For the typing
measurements: ../tools/tasks/test/key_delay.py and tests/bench/key_cost.py."""
import http.server, json, threading

# What an app is started with to have every key sent. The renderer sends the interactions longer than
# RUNE_PERF_SLOW_MS alone and takes 0 as unset, so the least time stands here (T297).
SEND_EVERY_KEY = {"RUNE_PERF": "1", "RUNE_PERF_SLOW_MS": "0.001"}


class Collector:
    """The renderer's interaction timing (OTLP/HTTP JSON on 127.0.0.1:27686): one record per key
    edit, from its `ui.interaction` span and the `update` and `queue_wait` spans under it."""

    PORT = 27686

    def __init__(self):
        self.spans, lock = [], threading.Lock()
        self.lock = lock
        outer = self

        class H(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
                try:
                    d = json.loads(body)
                    for rs in d.get("resourceSpans", []):
                        for ss in rs.get("scopeSpans", []):
                            with lock:
                                outer.spans.extend(ss.get("spans", []))
                except ValueError:
                    pass
                self.send_response(200)
                self.send_header("Content-Length", "2")
                self.end_headers()
                self.wfile.write(b"{}")

            def log_message(self, *a):
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", self.PORT), H)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    @staticmethod
    def attrs(span):
        out = {}
        for kv in span.get("attributes", []):
            v = kv["value"]
            out[kv["key"]] = float(v["intValue"]) if "intValue" in v else v.get("doubleValue", v.get("stringValue", v.get("boolValue")))
        return out

    def take(self, since_ms):
        """The key edits since `since_ms` (wall clock), each with its phases."""
        with self.lock:
            spans = list(self.spans)
        by_trace = {}
        for sp in spans:
            by_trace.setdefault(sp["traceId"], []).append(sp)
        out = []
        for sps in by_trace.values():
            root = next((x for x in sps if x["name"] == "ui.interaction"), None)
            if not root or int(root["startTimeUnixNano"]) / 1e6 < since_ms:
                continue
            a = self.attrs(root)
            if a.get("rune.action") != "key_edit":
                continue
            rec = {"at": int(root["startTimeUnixNano"]) / 1e6, "input_to_present": a.get("rune.input_to_present_ms"),
                   "work": a.get("rune.work_ms"), "nodes": a.get("rune.nodes"), "reused": a.get("rune.reused_nodes"),
                   "shaped": a.get("rune.shaped"), "rebuilt": a.get("rune.rebuilt.0"), "cause": a.get("rune.cause")}
            for x in sps:
                if x["name"] == "queue_wait":
                    rec["queue_wait"] = (int(x["endTimeUnixNano"]) - int(x["startTimeUnixNano"])) / 1e6
                if x["name"] == "update":
                    for k, v in self.attrs(x).items():
                        rec[k.replace("rune.", "")] = v
            out.append(rec)
        return out

    def close(self):
        self.server.shutdown()


def phases(recs):
    """The spread of each part of a key's frame, from the renderer's records."""
    keys = ["input_to_present", "queue_wait", "work", "handler_ms", "view_ms", "commit_ms", "layout_ms", "text_ms", "paint_ms",
            "apply_ms", "nodes", "reused", "shaped"]
    out = {"n": len(recs)}
    for k in keys:
        out[k] = spread([r.get(k, 0.0) for r in recs])
    rebuilt = {}
    for r in recs:
        if r.get("rebuilt"):
            rebuilt[r["rebuilt"]] = rebuilt.get(r["rebuilt"], 0) + 1
    out["rebuilt_most"] = sorted(rebuilt.items(), key=lambda kv: -kv[1])[:3]
    return out


def seen(coll):
    """What the collector got, by span name and action: to tell no timing from no key edits."""
    with coll.lock:
        spans = list(coll.spans)
    names = {}
    for sp in spans:
        k = sp["name"] + ":" + str(Collector.attrs(sp).get("rune.action", ""))
        names[k] = names.get(k, 0) + 1
    return names


def spread(xs):
    xs = sorted(x for x in xs if x is not None)
    if not xs:
        return None
    return {"n": len(xs), "median": round(xs[len(xs) // 2], 1), "p95": round(xs[min(len(xs) - 1, int(len(xs) * 0.95))], 1),
            "worst": round(xs[-1], 1)}
