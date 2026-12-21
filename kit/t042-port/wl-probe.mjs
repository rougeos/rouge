// T042, temporary (removed before landing): the canvas window's size and the controls'
// rectangles that cap-centring measures, at scale 1 and 2, as the canvas fits its window.
import { Canvas, startHeadless, stopHeadless } from "../packages/canvas/node/control/client.mjs";
import { join } from "node:path";

const rec = await startHeadless({ folders: [join(import.meta.dirname, "../packages/components")], size: "1600x900" });
const c = new Canvas(rec);
const ids = ["size-small-button", "size-small-select", "size-small-checkbox", "size-small-radio", "size-small-switch", "size-small-field", "size-large-checkbox"];
try {
  for (const scale of [1, 2]) {
    await c.open("Control sizes", { scale });
    for (let k = 0; k < 2; k++) {
      const tree = await c.tree();
      const lay = tree.layout ?? tree;
      console.log(`scale ${scale} pass ${k} window`, JSON.stringify(lay.window), "scale", lay.scale, "frame", JSON.stringify(lay.frame ?? null));
      for (const id of ids) {
        try { const f = await c.find(`#${id}`); console.log(`scale ${scale} ${id}`, JSON.stringify(f).slice(0, 260)); }
        catch (e) { console.log(`scale ${scale} ${id} find error`, e.message); }
      }
      await new Promise((r) => setTimeout(r, 1500));
    }
  }
} finally {
  c.close();
  await stopHeadless(rec);
}
