// The order of names and the dates of the list follow a change of language while Files is open
// (T3130).
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, utimes, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { drawOwnSvg } from "./iconHost.mjs";

test("names are sorted and dates written in the language chosen while Files is open", { timeout: 60000 }, async t => {
  const app = fileURLToPath(new URL("..", import.meta.url));
  const root = join(app, "../../build");
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "files-order-"));
  const home = join(dir, "Home");
  const catalogs = join(dir, "catalogs");
  await mkdir(home);
  await mkdir(catalogs);
  await writeFile(join(catalogs, "sv.json"), JSON.stringify({ language: "sv", isDeclared: true, messages: {} }));
  // Swedish sorts \u00d6 after Z, and writes May as "maj".
  for (const name of ["Zebra", "\u00d6l"]) {
    await writeFile(join(home, name), "");
    await utimes(join(home, name), new Date(2001, 4, 17, 12), new Date(2001, 4, 17, 12));
  }
  const bundle = join(dir, "order.mjs");
  await build({
    stdin: {
      contents: `export { startFiles } from "./src/startFiles.tsx";
        export { LiveDb } from "@rouge-kit/live-query";
        export { setLanguage } from "@rouge-kit/intl";`,
      resolveDir: app,
    },
    outfile: bundle,
    platform: "node",
    format: "esm",
    jsx: "automatic",
    jsxImportSource: "@rouge-kit/react",
    bundle: true,
    external: ["react", "react/*", "bun:*"],
    banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
    plugins: [styleCompilerEsbuild()],
  });
  const previousWindow = globalThis.__kitWindow;
  delete globalThis.__kitWindow;
  const { startFiles, LiveDb, setLanguage } = await import(pathToFileURL(bundle).href);
  const ops = [];
  let send;
  const previous = globalThis.__kitHost;
  globalThis.__kitHost = {
    drawOwnSvg,
    isCommandLogo() { return true; },
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    apply(batch) { ops.push(...JSON.parse(batch).ops); },
    request() { return "null"; },
    dropBytes() {},
  };
  t.after(async () => {
    setLanguage("en");
    send?.({ t: "closing", reason: "quit" });
    globalThis.__kitWindow = previousWindow;
    globalThis.__kitHost = previous;
    await rm(dir, { recursive: true, force: true });
  });
  const identified = { kind: "identified", identity: Buffer.of(1) };
  const identify = async (_, names) => ({ directory: identified, entries: names.map(() => identified) });
  const session = await startFiles(home, await LiveDb.open(":memory:"), undefined, identify);
  await session.open();

  // The rows of the list that holds the files, as the texts of each.
  const rows = () => {
    const lists = new Map();
    for (const op of ops) {
      if (op[0] !== "rd") continue;
      const list = lists.get(op[1]) ?? [];
      list.splice(op[2], op[3], ...op[4]);
      lists.set(op[1], list);
    }
    const texts = value => typeof value === "string" ? [value.replace(/[\u2066-\u2069]/gu, "")]
      : value && typeof value === "object" ? Object.values(value).flatMap(texts) : [];
    return [...lists.values()].map(list => list.map(texts)).find(list => list.some(row => row.includes("Zebra"))) ?? [];
  };
  const order = () => rows().map(row => row.find(text => text === "Zebra" || text === "\u00d6l"));
  const until = async ready => {
    for (let i = 0; !ready() && i < 300; i++) await delay(10);
    assert.ok(ready(), JSON.stringify(rows()));
  };
  const dated = text => rows().length === 2 && rows().every(row => row.some(one => one.includes(text)));

  await until(() => dated("May 17, 2001"));
  assert.deepEqual(order(), ["\u00d6l", "Zebra"]);
  assert.equal(setLanguage("sv", catalogs), "sv");
  await until(() => dated("17 maj 2001"));
  assert.deepEqual(order(), ["Zebra", "\u00d6l"]);
});
