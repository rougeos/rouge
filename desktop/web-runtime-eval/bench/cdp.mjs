// A tiny DevTools-protocol bridge for the Python harness: one JSON command per line on stdin, one
// JSON reply per line on stdout.
//   node cdp.mjs PORT
// Commands: {"id", "match": "substring of the page URL", "method", "params"}
//           {"id", "browser": true, "method", "params"}     (the browser target)
//           {"id", "op": "list"}
import { createInterface } from "node:readline";

const port = process.argv[2];
const base = `http://127.0.0.1:${port}`;
const socks = new Map();
let seq = 0;

function connect(url) {
  if (socks.has(url)) return socks.get(url);
  const p = new Promise((resolve, reject) => {
    const ws = new WebSocket(url);
    const pending = new Map();
    ws.onopen = () => resolve({
      send: (method, params = {}) => new Promise((res, rej) => {
        const id = ++seq;
        pending.set(id, { res, rej });
        ws.send(JSON.stringify({ id, method, params }));
      }),
    });
    ws.onerror = (e) => reject(new Error(String(e.message ?? e)));
    ws.onmessage = (m) => {
      const msg = JSON.parse(m.data);
      const w = pending.get(msg.id);
      if (!w) return;
      pending.delete(msg.id);
      msg.error ? w.rej(new Error(msg.error.message)) : w.res(msg.result);
    };
    ws.onclose = () => socks.delete(url);
  });
  socks.set(url, p);
  return p;
}

async function list() {
  return (await fetch(`${base}/json/list`)).json();
}

async function handle(c) {
  if (c.op === "list") return list();
  let url;
  if (c.browser) url = (await (await fetch(`${base}/json/version`)).json()).webSocketDebuggerUrl;
  else {
    const t = (await list()).find((t) => t.type === "page" && t.url.includes(c.match ?? ""));
    if (!t) throw new Error(`no page matching ${c.match}`);
    url = t.webSocketDebuggerUrl;
  }
  const s = await connect(url);
  return s.send(c.method, c.params);
}

const rl = createInterface({ input: process.stdin });
rl.on("line", async (line) => {
  const c = JSON.parse(line);
  try {
    const result = await handle(c);
    process.stdout.write(JSON.stringify({ id: c.id, result }) + "\n");
  } catch (e) {
    process.stdout.write(JSON.stringify({ id: c.id, error: String(e.message ?? e) }) + "\n");
  }
});
