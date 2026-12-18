// A client of the framework's inspect interface (docs/backend.md): one JSON request per line on
// a Unix socket, answered in order. One connection is kept open and requests are queued on it.
import { createConnection } from "node:net";
import { existsSync } from "node:fs";

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export function inspectClient(path) {
  let sock = null, buf = "", queue = [], connecting = null;
  const fail = (e) => { for (const q of queue) q.reject(e); queue = []; sock = null; };
  async function connect() {
    for (let i = 0; i < 200 && !existsSync(path); i++) await sleep(50);
    await new Promise((resolve, reject) => {
      const s = createConnection(path);
      s.setEncoding("utf8");
      s.on("connect", () => { sock = s; resolve(); });
      s.on("data", (d) => {
        buf += d;
        let i;
        while ((i = buf.indexOf("\n")) >= 0) {
          const line = buf.slice(0, i);
          buf = buf.slice(i + 1);
          const q = queue.shift();
          if (!q) continue;
          clearTimeout(q.timer);
          try {
            const r = JSON.parse(line);
            if ("error" in r) q.reject(new Error(`${q.op}: ${r.error}`));
            else q.resolve(r.ok);
          } catch (e) { q.reject(e); }
        }
      });
      s.on("error", (e) => { reject(e); fail(e); });
      s.on("close", () => fail(new Error("the inspect socket closed")));
    });
  }
  return {
    async call(req, timeoutMs = 30000) {
      if (!sock) await (connecting ??= connect().finally(() => { connecting = null; }));
      return new Promise((resolve, reject) => {
        const q = { op: req.op, resolve, reject };
        q.timer = setTimeout(() => { reject(new Error(`${req.op}: no answer in ${timeoutMs} ms`)); sock?.destroy(); }, timeoutMs);
        queue.push(q);
        sock.write(JSON.stringify(req) + "\n");
      });
    },
    close() { sock?.end(); sock = null; },
  };
}
