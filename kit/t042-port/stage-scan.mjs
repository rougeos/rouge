// T042, temporary (removed before landing): every canvas entry opened in agent mode, as the
// headless canvas fits its window; prints the ones whose content runs past the stage.
import { Canvas, startHeadless, stopHeadless } from "../packages/canvas/node/control/client.mjs";
import { join } from "node:path";

const kit = join(import.meta.dirname, "..");
const rec = await startHeadless({ folders: [join(kit, "packages/components"), join(kit, "apps/prototypes")], size: "1600x900" });
const c = new Canvas(rec);
const rectOf = (n) => {
  for (const k of ["rect", "bounds", "frame", "points"]) if (Array.isArray(n[k]) && n[k].length === 4) return n[k];
  return null;
};
try {
  const list = await c.entries();
  const entries = (list.entries ?? list).map((e) => (typeof e === "string" ? { title: e } : e));
  console.log("ENTRIES", entries.length, "keys", JSON.stringify(Object.keys(entries[0] ?? {})));
  let first = true, over = 0;
  for (const e of entries) {
    const name = e.title ?? e.name ?? e.id;
    try { await c.open(name, { scale: 1 }); } catch (err) { console.log("OPEN-FAIL", name, err.message); continue; }
    const st = await c.status();
    let right = -Infinity, bottom = -Infinity, deepest = null;
    for (const kind of ["view", "text", "image", "input", "scroll"]) {
      let f; try { f = await c.find(`entry >> kind=${kind}`); } catch { continue; }
      for (const a of f.all ?? []) { const [x, y, w, h] = a.points; if (!(w > 0 && h > 0)) continue; if (x + w > right) { right = x + w; deepest = a.id; } bottom = Math.max(bottom, y + h); }
    }
    const fr = [0, 0, ...(st.frameSize ?? [NaN, NaN])];
    const fx = fr ? fr[0] + fr[2] : NaN, fy = fr ? fr[1] + fr[3] : NaN;
    const past = [Math.round(right - fx), Math.round(bottom - fy)];
    const flag = past[0] > 1 || past[1] > 1;
    if (flag) over++;
    console.log(`${flag ? "OVER" : "fits"} ${JSON.stringify(name)} size=${JSON.stringify(e.size ?? null)} frameSize=${JSON.stringify(st.frameSize)} window=${JSON.stringify(st.window)} stage=${JSON.stringify(fr)} content=[${Math.round(right)},${Math.round(bottom)}] past=${JSON.stringify(past)} widest=${deepest}`);
  }
  console.log("OVER-COUNT", over);
} finally {
  c.close();
  await stopHeadless(rec);
}
