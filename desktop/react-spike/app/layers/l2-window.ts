// Layer 2: runtime + the native addon (Blitz: Stylo, Taffy, Parley, Vello CPU, winit) showing
// one window with a single text node, and no React.
import { loadNative } from "../../src/renderer/native.ts";

const native = loadNative();
let first = true;
native.start({ title: process.env.APP_TITLE ?? "window", width: 320, height: 200 }, (json) => {
  const e = JSON.parse(json);
  if (e.type !== "__frame" || !first) return;
  first = false;
  const startAt = Number(process.env.START_AT ?? NaN);
  console.log(JSON.stringify({ event: "first-frame", layer: "window", sinceExternalStartMs: Number.isFinite(startAt) ? Math.round(e.at - startAt) : null }));
});
native.apply(JSON.stringify({ seq: 1, ops: [["c", 1, "div"], ["t", 2, "Hello"], ["p", 1, 2], ["p", 0, 1]] }));
setInterval(() => {}, 1 << 30);
