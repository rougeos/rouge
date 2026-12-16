"""A small Language Server Protocol client (from the earlier editor-support checks),
with the language id and the answers to
workspace/configuration as parameters, for the Tailwind CSS language server and our own.

Only what the checks need: initialize, open/change/save documents, requests with
timeouts, and a log of every notification with its arrival time.
"""
import json
import os
import subprocess
import threading
import time
import queue


def uri(path):
    return "file://" + os.path.abspath(path)


class Client:
    def __init__(self, cmd, root, init_options=None, env=None, log_path=None, config=None, language="typescriptreact"):
        self.config = config or {}
        self.language = language
        self.proc = subprocess.Popen(
            cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=open(log_path or os.devnull, "wb"), env=env, cwd=root)
        self.root = root
        self.next_id = 1
        self.pending = {}
        self.lock = threading.Lock()
        self.notes = []          # (time, method, params)
        self.note_cv = threading.Condition()
        self.progress = {}       # token -> (title, begin_time, end_time)
        self.versions = {}
        self.texts = {}
        threading.Thread(target=self._reader, daemon=True).start()
        self.t0 = time.monotonic()
        caps = {
            "textDocument": {
                "completion": {"completionItem": {"snippetSupport": True,
                    "resolveSupport": {"properties": ["documentation", "detail", "additionalTextEdits"]},
                    "labelDetailsSupport": True}},
                "hover": {"contentFormat": ["markdown", "plaintext"]},
                "definition": {"linkSupport": True},
                "rename": {"prepareSupport": True},
                "publishDiagnostics": {"relatedInformation": True},
                "formatting": {},
                "synchronization": {"didSave": True},
            },
            "window": {"workDoneProgress": True},
            "workspace": {"configuration": True, "workspaceEdit": {"documentChanges": True}},
            "experimental": {"serverStatusNotification": True},
        }
        self.init_options = init_options or {}
        self.request("initialize", {
            "processId": os.getpid(), "rootUri": uri(root), "capabilities": caps,
            "initializationOptions": self.init_options,
            "workspaceFolders": [{"uri": uri(root), "name": "ws"}],
        }, timeout=60)
        self.notify("initialized", {})

    # transport
    def _send(self, msg):
        data = json.dumps(msg).encode()
        self.proc.stdin.write(b"Content-Length: %d\r\n\r\n" % len(data) + data)
        self.proc.stdin.flush()

    def _reader(self):
        f = self.proc.stdout
        while True:
            headers = {}
            while True:
                line = f.readline()
                if not line:
                    return
                line = line.strip()
                if not line:
                    break
                k, v = line.decode().split(":", 1)
                headers[k.lower()] = v.strip()
            body = f.read(int(headers["content-length"]))
            msg = json.loads(body)
            now = time.monotonic()
            if "id" in msg and "method" in msg:      # server -> client request
                self._server_request(msg)
            elif "id" in msg:
                q = self.pending.pop(msg["id"], None)
                if q:
                    q.put(msg)
            else:
                m, p = msg.get("method"), msg.get("params")
                if m == "$/progress":
                    tok = str(p["token"]); v = p["value"]
                    if v.get("kind") == "begin":
                        self.progress[tok] = [v.get("title"), now, None]
                    elif v.get("kind") == "end" and tok in self.progress:
                        self.progress[tok][2] = now
                with self.note_cv:
                    self.notes.append((now, m, p))
                    self.note_cv.notify_all()

    def _server_request(self, msg):
        m = msg["method"]
        result = None
        if m == "workspace/configuration":
            result = [self.config.get(i.get("section"), self.init_options) for i in msg["params"]["items"]]
        self._send({"jsonrpc": "2.0", "id": msg["id"], "result": result})

    def request(self, method, params, timeout=30):
        with self.lock:
            rid = self.next_id; self.next_id += 1
        q = queue.Queue()
        self.pending[rid] = q
        t = time.monotonic()
        self._send({"jsonrpc": "2.0", "id": rid, "method": method, "params": params})
        try:
            msg = q.get(timeout=timeout)
        except queue.Empty:
            self._send({"jsonrpc": "2.0", "method": "$/cancelRequest", "params": {"id": rid}})
            return {"timeout": True, "elapsed": timeout}
        msg["elapsed"] = round(time.monotonic() - t, 3)
        return msg

    def notify(self, method, params):
        self._send({"jsonrpc": "2.0", "method": method, "params": params})

    # documents
    def open(self, path):
        text = open(path, encoding="utf-8").read()
        self.versions[path] = 1
        self.texts[path] = text
        lang = "rust" if path.endswith(".rs") else self.language
        self.notify("textDocument/didOpen", {"textDocument": {
            "uri": uri(path), "languageId": lang, "version": 1, "text": text}})
        return text

    def change(self, path, text):
        self.versions[path] += 1
        self.texts[path] = text
        self.notify("textDocument/didChange", {
            "textDocument": {"uri": uri(path), "version": self.versions[path]},
            "contentChanges": [{"text": text}]})

    def save(self, path):
        with open(path, "w", encoding="utf-8") as f:
            f.write(self.texts[path])
        self.notify("textDocument/didSave", {"textDocument": {"uri": uri(path)}})

    def wait_note(self, pred, since, timeout):
        """Wait for a notification after `since` that satisfies pred; return (t, params) or None."""
        end = time.monotonic() + timeout
        with self.note_cv:
            while True:
                for (t, m, p) in self.notes:
                    if t >= since and pred(m, p):
                        return t, p
                left = end - time.monotonic()
                if left <= 0:
                    return None
                self.note_cv.wait(left)

    def quiescent(self, timeout):
        """Wait for rust-analyzer's serverStatus to report quiescent (indexing done)."""
        def pred(m, p):
            return m == "experimental/serverStatus" and p.get("quiescent")
        return self.wait_note(pred, 0, timeout)

    def shutdown(self):
        try:
            self.request("shutdown", None, timeout=10)
            self.notify("exit", None)
            self.proc.wait(timeout=10)
        except Exception:
            self.proc.kill()


def pos_of(text, needle, offset_in_needle=0, nth=0):
    """LSP position (line, UTF-16 character) of needle's nth occurrence plus an offset."""
    i = -1
    for _ in range(nth + 1):
        i = text.index(needle, i + 1)
    i += offset_in_needle
    line = text.count("\n", 0, i)
    col_start = text.rfind("\n", 0, i) + 1
    ch = len(text[col_start:i].encode("utf-16-le")) // 2
    return {"line": line, "character": ch}
