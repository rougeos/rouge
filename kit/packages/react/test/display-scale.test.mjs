// The scale a component is shown at (`useDisplayScale`, T762; src/displayScale.ts): the window's
// as the backend tells it, 1 before; only the components that read it render again, and only when
// it changes; an off-screen picture's own in a picture. The package is compiled with esbuild and
// runs against a fake native host, as in early-close.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let tell;
const pictures = [];
globalThis.__kitHost = {
  connect(onEvent) { tell = (scale) => onEvent(JSON.stringify({ t: "displayscale", scale })); },
  apply() {},
  request: () => "null",
  dropBytes() {},
  async renderPicture(spec, batch) {
    pictures.push({ spec: JSON.parse(spec), text: batch });
    return { width: 1, height: 1, pixels: new Uint8Array(4) };
  },
};
await build({
  entryPoints: [fileURLToPath(new URL("../src/index.ts", import.meta.url))],
  outfile: join(dir, "kit.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
const { fake, Fakes, render, renderPicture, useDisplayScale } = await import(pathToFileURL(join(dir, "kit.mjs")).href);

const settled = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const scales = [];
let others = 0;
function Reader() {
  const scale = useDisplayScale();
  scales.push(scale);
  return h("text", {}, `at ${scale}`);
}
function Other() {
  others++;
  return h("text", {}, "other");
}

test("1 until told, then what the display gives, and only its readers render again", async () => {
  render(h("view", {}, h(Reader), h(Other)));
  await settled();
  assert.deepEqual(scales, [1]);
  for (const scale of [1.5, 1.5, 2, 1]) {
    tell(scale);
    await settled();
  }
  assert.deepEqual(scales, [1, 1.5, 2, 1], "once for each change, none for the same again");
  assert.equal(others, 1);
});

test("a component mounted later has the last scale known at its first render", async () => {
  tell(1.25);
  await settled();
  scales.length = 0;
  render(h("view", { key: "again" }, h(Reader)));
  await settled();
  assert.deepEqual(scales, [1.25]);
});

test("in an off-screen picture, the picture's own", async () => {
  await renderPicture(h(Reader), { width: 10, height: 10, scale: 3 });
  assert.match(pictures.at(-1).text, /at 3/);
});

test("a fake stands in for it, as for any controller", async () => {
  scales.length = 0;
  render(h(Fakes, { fakes: [fake(useDisplayScale, () => 2)] }, h(Reader)));
  await settled();
  assert.deepEqual(scales, [2]);
});
