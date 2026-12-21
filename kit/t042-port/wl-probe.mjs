// T042, temporary (removed before landing): the canvas window's size under sway, asked
// 1600x900, at scale 1 and 2, and where the controls cap-centring measures land.
import { Canvas, startHeadless, stopHeadless } from "../packages/canvas/node/control/client.mjs";
import { execFileSync } from "node:child_process";
import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const rec = await startHeadless({ folders: [join(import.meta.dirname, "../packages/components")], size: "1600x900" });
console.log("session keys", Object.keys(rec).join(","));
const findSock = (d, depth = 0) => {
  if (depth > 3) return undefined;
  for (const f of readdirSync(d)) {
    const p = join(d, f);
    if (/sway-ipc\..*\.sock$/.test(f)) return p;
    try { if (statSync(p).isDirectory()) { const r = findSock(p, depth + 1); if (r) return r; } } catch {}
  }
};
const sock = rec.dir ? findSock(rec.dir) : undefined;
const tree = () => {
  if (!sock) return "no sway socket";
  const t = JSON.parse(execFileSync("swaymsg", ["-s", sock, "-t", "get_tree", "-r"], { encoding: "utf8" }));
  const out = [];
  const walk = (n) => { if (n.pid) out.push({ app: n.app_id, rect: n.rect, window_rect: n.window_rect, geometry: n.geometry }); (n.nodes || []).concat(n.floating_nodes || []).forEach(walk); };
  walk(t);
  return JSON.stringify(out);
};
const c = new Canvas(rec);
try {
  for (const scale of [1, 2]) {
    await c.open("Control sizes", { scale });
    console.log(`scale ${scale} sway`, tree());
    for (const id of ["size-large-segments", "size-large-checkbox", "size-large-switch"]) {
      try { const m = await c.measure(`#${id}`, { scale }); console.log(`scale ${scale} ${id}`, JSON.stringify(m).slice(0, 300)); }
      catch (e) { console.log(`scale ${scale} ${id} error`, e.message); }
    }
  }
} finally {
  await stopHeadless(rec);
}
