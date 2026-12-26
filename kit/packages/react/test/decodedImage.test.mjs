// Decoded pixels (src/decodedImage.ts, docs/images.md) as they reach the core: what an `image` prop
// and a record carry of a picture, what a refused one answers, what a released one is. The
// reconciler and the picture are bundled together against a fake native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { capture, when } from "../src/template.ts";
import { until } from "./commits.mjs";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
const at = (file) => JSON.stringify(fileURLToPath(new URL(`../src/${file}`, import.meta.url)));
await build({
  stdin: { contents: `export { render, toWire } from ${at("reconciler.ts")}; export { decodedImage } from ${at("decodedImage.ts")};`, resolveDir: dir },
  outfile: join(dir, "react.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const batches = [];
const puts = [];
globalThis.__kitHost = {
  connect() {},
  apply(batch) { batches.push(JSON.parse(batch)); },
  request() { return "null"; },
  dropBytes() {},
  putPixels(width, height, rgba) {
    if (width > 100) return "tooLarge";
    if (width * height * 4 !== rgba.length) return "corrupt";
    puts.push([width, height, rgba]);
    let id = puts.length;
    return { get id() { return id; }, release() { id = 0; } };
  },
};
const { render, toWire, decodedImage } = await import(pathToFileURL(join(dir, "react.mjs")).href);
/** What the next batch says. */
const ops = async () => {
  await until(() => batches.length > 0, "a batch");
  return batches.splice(0).flatMap((b) => b.ops);
};
const pixels = (width, height) => ({ width, height, rgba: new Uint8Array(width * height * 4) });
const image = (picture) => h("image", { image: { source: { pixels: picture } }, style: { w: 16, h: 16 } });

test("a refused picture answers its kind and gives no image", () => {
  assert.deepEqual(decodedImage({ ...pixels(2, 2), width: 3 }), { kind: "corrupt" });
  assert.deepEqual(decodedImage(pixels(101, 1)), { kind: "tooLarge" });
  assert.equal(puts.length, 0);
});

test("the pixels cross once; an element and a record carry their number", async () => {
  const made = decodedImage(pixels(2, 1));
  assert.equal(made.kind, "decoded");
  const picture = made.image;
  assert.deepEqual([picture.width, picture.height], [2, 1]);
  render(h("view", null, image(picture), h("tlist", { template: {}, keyField: "k", items: [{ k: 1, p: picture }, { k: 2, p: null }] })));
  const sent = await ops();
  assert.deepEqual(sent.find((o) => o[0] === "c" && o[2] === "image")[3].image, { source: { pixels: 1 } });
  assert.deepEqual(sent.find((o) => o[0] === "rd")[4], [{ k: 1, p: { pixels: 1 } }, { k: 2, p: null }]);
  // The same picture in another render: nothing is sent.
  render(h("view", null, image(picture), h("tlist", { template: {}, keyField: "k", items: [] })));
  assert.ok(!(await ops()).some((o) => o[0] === "u" && o[2].image), "the element's picture is unchanged");
  assert.equal(puts.length, 1);
  // Another of the same size is another picture.
  render(h("view", null, image(decodedImage(pixels(2, 1)).image), h("tlist", { template: {}, keyField: "k", items: [] })));
  assert.deepEqual((await ops()).filter((o) => o[0] === "u").map((o) => o[2].image), [{ source: { pixels: 2 } }]);
});

test("released, it is nothing", () => {
  const picture = decodedImage(pixels(1, 1)).image;
  picture.release();
  picture.release();
  assert.equal(JSON.stringify({ p: picture }), '{"p":null}');
  assert.deepEqual(toWire("image", { image: { source: { pixels: picture } } }).image, { source: { pixels: 0 } });
});

test("a development build says once that a released picture was drawn, a production one never", () => {
  const drawn = `
    globalThis.__kitHost = { putPixels: () => { let id = 1; return { get id() { return id; }, release() { id = 0; } }; } };
    const { decodedImage } = await import(${JSON.stringify(pathToFileURL(join(dir, "react.mjs")).href)});
    const { image } = decodedImage({ width: 3, height: 2, rgba: new Uint8Array(24) });
    JSON.stringify(image);
    image.release();
    JSON.stringify([image, image]);
    process.exit(0);`;
  const said = (env) => spawnSync(process.execPath, ["--input-type=module", "-e", drawn], { env: { ...process.env, NODE_ENV: env }, encoding: "utf8" }).stderr.split("\n").filter(Boolean);
  assert.deepEqual(said("development"), ["[react] a decoded image (3 by 2) is drawn after its release(): nothing is shown for it"]);
  assert.deepEqual(said("production"), []);
});

test("an image in a template row takes its pixels from a field", () => {
  const wire = (type, p) => toWire(type, p);
  const icon = { v: 24, o: "M0 0" };
  const { root } = capture((r) => h("view", null,
    when(r.p.not(), h("icon", { glyph: icon })),
    when(r.p, h("image", { image: { source: { pixels: r.p }, fit: "contain" }, style: { w: 16, h: 16 }, testID: `p-${r.k}` }))), wire);
  assert.deepEqual(root.children.map((c) => [c.kind, c.bind]), [
    ["icon", { shown: { not: { f: "p" } } }],
    ["image", { id: { cat: ["p-", { f: "k" }] }, pixels: { f: "p" }, shown: { f: "p" } }],
  ]);
  assert.deepEqual(root.children[1].props.image, { source: { pixels: 0 }, fit: "contain" });
  assert.throws(() => capture(() => h("image", { image: { source: { path: "/a.png" } } }), wire), /decoded pixels that a field names/);
});
