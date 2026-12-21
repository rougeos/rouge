// T042, temporary (removed before landing): the canvas window's size and the controls'
// rectangles that cap-centring measures, at scale 1 and 2, as the canvas fits its window.
import { Canvas, startHeadless, stopHeadless } from "../packages/canvas/node/control/client.mjs";
import { join } from "node:path";

const rec = await startHeadless({ folders: [join(import.meta.dirname, "../packages/components")], size: "1600x900" });
const c = new Canvas(rec);
console.log("SESSION_DIR", rec.dir);
const ids = ["size-small-button", "size-small-select", "size-small-checkbox", "size-small-radio", "size-small-switch", "size-small-field", "size-large-checkbox"];
try {
  for (const scale of [1]) {
    await c.open("Control sizes", { scale });
    for (let k = 0; k < 1; k++) {
      const tree = await c.tree();
      const lay = { stage: await c.request("stage").catch((e) => e.message), status: await c.request("status").catch((e) => e.message) };
      console.log(`scale ${scale} layout`, JSON.stringify(lay).slice(0, 1200));
      for (const id of ids) {
        try { const f = await c.find(`#${id}`); console.log(`scale ${scale} ${id}`, JSON.stringify(f).slice(0, 260)); }
        catch (e) { console.log(`scale ${scale} ${id} find error`, e.message); }
      }
      await new Promise((r) => setTimeout(r, 1500));
    }
  }
} finally {
  try { (await import("node:fs")).copyFileSync(join(rec.dir, "canvas.log"), "/tmp/canvas.log"); } catch (e) { console.log("no log", e.message); }
  c.close();
  await stopHeadless(rec);
}
