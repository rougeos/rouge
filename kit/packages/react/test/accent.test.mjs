// The accent the person chose, for what an app draws in code (`useAccent`, T1530; src/accent.ts): the
// module's answer, asked again when the backend says that it changed; the theme's own from a module
// that has none; an off-screen picture's own in a picture. The package is compiled with esbuild and
// runs against a fake native host, as in display-scale.test.mjs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

let say;
const pictures = [];
globalThis.__kitHost = {
  connect(onEvent) { say = () => onEvent(JSON.stringify({ t: "accent" })); },
  apply() {},
  request: () => "null",
  dropBytes() {},
  async renderPicture(spec, batch) {
    pictures.push({ accent: JSON.parse(spec).accent, batch });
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
const { render, renderPicture, useAccent } = await import(pathToFileURL(join(dir, "kit.mjs")).href);

const settled = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };
const seen = [];
function Reader() {
  const accent = useAccent();
  seen.push(accent);
  return h("text", {}, `in ${accent}`);
}

test("the theme's own from a module that has none, then the module's, asked again at each change", async () => {
  const theme = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");
  render(h("view", {}, h(Reader)));
  await settled();
  assert.deepEqual(seen, [theme.match(/--color-accent:[^;]*?light-dark\((#[0-9a-f]{6}),/)[1]]);
  for (const chosen of ["#2b7fff", "#2b7fff", "#e7000b"]) {
    globalThis.__kitHost.accent = () => chosen;
    say();
    await settled();
  }
  assert.deepEqual(seen.slice(1), ["#2b7fff", "#e7000b"], "once for each change, none for the same again");
});

test("a picture has the accent it was asked with, else the person's", async () => {
  await renderPicture(h(Reader), { width: 10, height: 10, scale: 1, accent: "#00a63e" });
  await renderPicture(h(Reader), { width: 10, height: 10, scale: 1 });
  assert.deepEqual(pictures.map(({ accent, batch }) => [accent, batch.match(/in (#[0-9a-f]{6})/)[1]]), [["#00a63e", "#00a63e"], [undefined, "#e7000b"]]);
});
