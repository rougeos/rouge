// A person can change the language while Files is open: text that was made once and kept must be
// made again.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { drawOwnSvg } from "./iconHost.mjs";

async function filesHost(t) {
  const app = fileURLToPath(new URL("..", import.meta.url));
  const root = join(app, "../../build");
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "files-language-"));
  const home = join(dir, "Home");
  await mkdir(join(home, "Documents"), { recursive: true });
  const bundle = join(dir, "language.mjs");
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
    plugins: [styleCompilerEsbuild(), {
      name: "test-services",
      setup(b) {
        b.onResolve({ filter: /^@rouge-kit\/system$/ }, ({ importer }) =>
          importer.endsWith("/useStandardFolders.ts") ? { path: "roles", namespace: "test" } : undefined);
        b.onLoad({ filter: /^roles$/, namespace: "test" }, () => ({
          // One answer, as the system's value stays the same object until it changes.
          contents: `export const folders = { standard: {} };
            const answer = { kind: "value", value: {} };
            export const useSystemValue = () => answer;`,
        }));
        // Two drives of one name, as the sidebar tells them apart. The answer stays the same object.
        b.onResolve({ filter: /useExternalDisks\.ts$/ }, () => ({ path: "disks", namespace: "test" }));
        b.onLoad({ filter: /^disks$/, namespace: "test" }, () => ({
          contents: `const page = {
              disks: [{ id: "d", status: "ready", number: 2, name: "Atlas", volumes: [{ id: "v", name: "Travel" }] }],
              active: undefined, open() {}, leave() {}, eject() {}, dismissProblem() {}, retryProblem() {},
            };
            export const useExternalDisks = () => page;`,
        }));
      },
    }],
  });
  const previousWindow = globalThis.__kitWindow;
  delete globalThis.__kitWindow;
  const { startFiles, LiveDb, setLanguage } = await import(pathToFileURL(bundle).href);
  const ops = [];
  let send, server;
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
  const db = await LiveDb.open(":memory:");
  const identified = { kind: "identified", identity: Buffer.of(1) };
  const identify = async (_, names) => ({ directory: identified, entries: names.map(() => identified) });
  const session = await startFiles(home, db, undefined, identify, undefined, undefined, adapter => {
    server = adapter;
    return () => {};
  });
  const until = async ready => {
    for (let i = 0; !ready() && i < 300; i++) await delay(10);
    assert.ok(ready(), String(ready));
  };
  // Every string on an element or in a list's rows now.
  const shown = () => {
    const elements = new Map(), lists = new Map();
    for (const op of ops) {
      if (op[0] === "c") elements.set(op[1], { ...op[3] });
      else if (op[0] === "u") Object.assign(elements.get(op[1]) ?? {}, op[2]);
      else if (op[0] === "d") elements.delete(op[2]);
      else if (op[0] === "rd") {
        const rows = lists.get(op[1]) ?? [];
        rows.splice(op[2], op[3], ...op[4]);
        lists.set(op[1], rows);
      }
    }
    const strings = [];
    const read = value => {
      if (typeof value === "string") strings.push(value.replace(/[\u2066-\u2069]/gu, ""));
      else if (value && typeof value === "object") Object.values(value).forEach(read);
    };
    read([...elements.values(), ...lists.entries()].filter(entry => !Array.isArray(entry) || elements.has(entry[0]))
      .map(entry => Array.isArray(entry) ? entry[1] : entry));
    return strings;
  };
  return { session, server, ops, until, shown, setLanguage };
}

test("a drive's number is said in the language chosen while Files is open", { timeout: 60000 }, async t => {
  const { session, until, shown, setLanguage } = await filesHost(t);
  await session.open();
  await until(() => shown().includes("Disk 2"));
  setLanguage("pseudo-long");
  await until(() => !shown().includes("External Disks"));
  assert.ok(!shown().includes("Disk 2"), shown().join(" | "));
});

test("the file dialog names the Files folder in the language chosen while it is open", { timeout: 60000 }, async t => {
  const { server, until, shown, ops, setLanguage } = await filesHost(t);
  const turn = { signal: new AbortController().signal, pinChoice: async () => ({ kind: "pinned", choice: {} }), releaseChoice: () => {} };
  void server.choose({
    kind: "open", id: "language", app: { name: "Mail" }, parent: { handle: "asking-window" }, isModal: true,
    filters: [], picks: "files", allowsSeveral: false,
  }, turn).catch(() => {});
  await until(() => ops.some(op => op[0] === "c" && op[3].id === "file-dialog-table") && shown().includes("Files"));
  setLanguage("pseudo-long");
  await until(() => !shown().includes("Favorites"));
  assert.ok(!shown().includes("Files"), shown().join(" | "));
});
