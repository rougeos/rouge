// Agent CLI for the app's socket.
//   node tools/agent.mjs tree
//   node tools/agent.mjs act <id> [click|focus|setValue] [value]
// Uses the newest react-spike-*.sock in $XDG_RUNTIME_DIR unless AGENT_SOCK is set.
import { connect } from "node:net";
import { readdirSync, statSync } from "node:fs";

const dir = process.env.XDG_RUNTIME_DIR ?? "/tmp";
const sock =
  process.env.AGENT_SOCK ??
  readdirSync(dir)
    .filter((f) => /^react-spike-\d+\.sock$/.test(f))
    .map((f) => `${dir}/${f}`)
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs)[0];
if (!sock) throw new Error("no app socket found");

const [cmd, id, action = "click", value] = process.argv.slice(2);
const req = cmd === "tree" ? { op: "tree" } : { op: "act", id, action, value };
const t0 = performance.now();
const c = connect(sock, () => c.write(JSON.stringify(req) + "\n"));
c.on("error", (e) => {
  console.error(`agent: socket error: ${e.message}`);
  process.exit(1);
});
// Fail fast if the app does not answer (for example, its UI thread is stuck).
const timeoutMs = Number(process.env.AGENT_TIMEOUT_MS ?? 10000);
setTimeout(() => {
  console.error(`agent: no reply from ${sock} within ${timeoutMs} ms`);
  process.exit(1);
}, timeoutMs).unref();
let buf = "";
c.on("data", (d) => {
  buf += d;
  if (buf.includes("\n")) {
    const reply = JSON.parse(buf);
    if (process.env.AGENT_TIMING) console.error(`round trip ${(performance.now() - t0).toFixed(1)} ms`);
    console.log(JSON.stringify(reply, null, cmd === "tree" ? 1 : 0));
    c.end();
  }
});
