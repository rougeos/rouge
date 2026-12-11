// A Unix socket that serves the app's accessibility tree and acts on controls by id, for
// agents and tests. One JSON request per line, one JSON reply per line:
//   {"op":"tree"}  {"op":"act","id":"counter-inc","action":"click"}
// Built on node:net, which is the point of running in a Node-compatible runtime.
import { createServer } from "node:net";
import { unlinkSync } from "node:fs";
import { ui } from "../renderer/index.ts";

export function serveAgentSocket(name: string): string {
  const dir = process.env.XDG_RUNTIME_DIR ?? "/tmp";
  const path = `${dir}/${name}-${process.pid}.sock`;
  try {
    unlinkSync(path);
  } catch {}
  const server = createServer((sock) => {
    let buf = "";
    sock.on("data", (d) => {
      buf += d.toString();
      let nl: number;
      while ((nl = buf.indexOf("\n")) >= 0) {
        const line = buf.slice(0, nl);
        buf = buf.slice(nl + 1);
        let reply: unknown;
        try {
          const req = JSON.parse(line);
          reply = req.op === "tree" ? ui.tree() : req.op === "act" ? ui.act(req.id, req.action, req.value) : { error: "unknown op" };
        } catch (e) {
          reply = { error: String(e) };
        }
        sock.write(JSON.stringify(reply) + "\n");
      }
    });
  });
  server.listen(path);
  server.unref();
  process.on("exit", () => {
    try {
      unlinkSync(path);
    } catch {}
  });
  return path;
}
