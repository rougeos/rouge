// How many off-screen pictures are due (src/picturesAsked.ts, T2523), as the canvas's snapshots read it: none only
// once who asked for the last one has done what they do with it. The package is compiled with esbuild and runs
// against a fake native host, as in accent.test.mjs.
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

globalThis.__kitHost = {
  connect() {},
  apply() {},
  request: () => "null",
  dropBytes() {},
  async renderPicture(spec) {
    await new Promise((r) => setTimeout(r, 5));
    if (JSON.parse(spec).width > 100) throw new Error("tooLarge: over 100");
    return { width: 1, height: 1, pixels: new Uint8Array(4) };
  },
};
const src = (name) => JSON.stringify(fileURLToPath(new URL(`../src/${name}`, import.meta.url)));
await build({
  stdin: { contents: `export { renderPicture } from ${src("index.ts")}; export * from ${src("picturesAsked.ts")};`, resolveDir: dir, loader: "ts" },
  outfile: join(dir, "kit.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  logLevel: "error",
});
const { renderPicture, picturesAsked, followPictures } = await import(pathToFileURL(join(dir, "kit.mjs")).href);

const picture = (width) => renderPicture(h("view", {}), { width, height: 1, scale: 1 });
/** Runs `ask` with a follower: what was due at each change, and what `ask` had noted by then. */
async function followed(ask) {
  const seen = [], noted = [];
  let end;
  const none = new Promise((r) => { end = r; });
  const leave = followPictures(() => {
    seen.push([picturesAsked().due, noted.length]);
    if (picturesAsked().due === 0) end();
  });
  await Promise.all([ask(noted), none]);
  leave();
  return seen;
}

test("a picture is due from the call on, and none is only after its asker went on", async () => {
  const seen = await followed(async (noted) => {
    const asked = picture(1);
    assert.equal(picturesAsked().due, 1);
    await asked;
    noted.push("shown");
  });
  assert.deepEqual(seen, [[1, 0], [0, 1]]);
});

test("pictures asked for one after the other are never none in between", async () => {
  const seen = await followed(async (noted) => {
    for (const width of [1, 2, 3]) {
      await picture(width);
      await null;
      noted.push(width);
    }
  });
  assert.deepEqual(seen.filter(([due]) => due === 0), [[0, 3]]);
});

test("one that could not be drawn is counted, with what it said, and its asker is told", async () => {
  const before = picturesAsked().failures;
  await followed(async () => {
    await assert.rejects(picture(200), /tooLarge: over 100/);
  });
  assert.deepEqual([picturesAsked().failures - before, picturesAsked().failure, picturesAsked().due], [1, "tooLarge: over 100", 0]);
});

test("with nobody following, the count is right at once", async () => {
  await picture(1);
  assert.equal(picturesAsked().due, 0);
});
