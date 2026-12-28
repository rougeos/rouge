import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";

// Keep Kit's reconciler, window, command and input handlers, the Files
// session, the real folder read and the choice checks in a single bundle.
test("a Files session serves the chooser without a browser or a saved window", { timeout: 10000 }, async t => {
  const app = fileURLToPath(new URL("..", import.meta.url));
  const root = join(app, "../../build");
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "files-dialog-"));
  const home = join(dir, "Home");
  await mkdir(join(home, "Documents"), { recursive: true });
  await mkdir(join(home, "Projects/Documents"), { recursive: true });
  await writeFile(join(home, "note.txt"), "note");
  await writeFile(join(home, "Documents/Card.pdf"), "card");
  t.after(() => rm(dir, { recursive: true, force: true }));
  const bundle = join(dir, "dialogs.mjs");
  await build({
    stdin: {
      contents: `export { startFiles } from "./src/startFiles.tsx";
        export { FilesWindows } from "./src/windowState.ts";
        export { LiveDb } from "@rouge-kit/live-query";`,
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
      name: "standard-folders",
      setup(b) {
        b.onResolve({ filter: /^@rouge-kit\/system$/ }, ({ importer }) =>
          importer.endsWith("/useStandardFolders.ts") ? { path: "roles", namespace: "test" } : undefined);
        b.onLoad({ filter: /.*/, namespace: "test" }, () => ({
          contents: `export const folders = { standard: {} };
            export const useSystemValue = () => ({ kind: "value", value: { documents: "Projects/Documents" } });`,
        }));
      },
    }],
  });
  const { startFiles, FilesWindows, LiveDb } = await import(pathToFileURL(bundle).href);
  const ops = [];
  let send, server, stopped = false;
  const previous = globalThis.__kitHost, windowless = process.env.KIT_WINDOWLESS;
  process.env.KIT_WINDOWLESS = "1";
  globalThis.__kitHost = {
    isCommandLogo() { return true; },
    connect(listener) { send = event => listener(JSON.stringify(event)); },
    apply(batch) { ops.push(...JSON.parse(batch).ops); },
    request() { return "null"; },
    dropBytes() {},
  };
  t.after(() => {
    if (!stopped) send?.({ t: "closing", reason: "quit" });
    globalThis.__kitHost = previous;
    if (windowless === undefined) delete process.env.KIT_WINDOWLESS;
    else process.env.KIT_WINDOWLESS = windowless;
  });
  const db = await LiveDb.open(":memory:");
  const windows = new FilesWindows(db);
  const identified = byte => ({ kind: "identified", identity: Buffer.of(byte) });
  const identify = async (_, names) => ({ directory: identified(1), entries: names.map(() => identified(2)) });
  await startFiles(home, db, undefined, identify, undefined, undefined, adapter => {
    assert.equal(ops.length, 0);
    server = adapter;
    return () => { stopped = true; };
  });
  assert.deepEqual(server.serves, ["openFiles", "openSeveralFiles", "save", "filters"]);
  assert.deepEqual(windows.keys(), []);
  const until = async ready => {
    for (let i = 0; !ready() && i < 150; i++) await delay(10);
    assert.ok(ready());
  };
  const control = suffix => ops.findLast(op => op[0] === "c" && op[3].id === "file-dialog-" + suffix)?.[1];
  const roots = () => ops.filter(op => op[0] === "c" && op[2] === "window");
  const parent = { handle: "asking-window" };
  const base = { app: { name: "Mail" }, parent, isModal: true, filters: [] };
  const pins = [];
  const choice = {};
  const turn = {
    signal: new AbortController().signal,
    pinChoice: async picked => { pins.push(picked); return { kind: "pinned", choice }; },
    releaseChoice: () => {},
  };
  const save = server.choose({ ...base, id: "one", kind: "save", folder: join(home, "Documents"), name: "Card.pdf" }, turn);

  const enabled = suffix => {
    const id = control(suffix);
    const latest = ops.findLast(op => op[1] === id && (op[0] === "c" || (op[0] === "u" && "disabled" in op[2])));
    return latest && !(latest[0] === "c" ? latest[3] : latest[2]).disabled;
  };
  const text = string => ops.some(op => {
    const props = op[0] === "u" ? op[2] : op[0] === "c" ? op[3] : undefined;
    return props?.text?.replace(/[\u2066-\u2069]/gu, "") === string;
  });
  const shown = root => send({ t: "windowshown", root, ms: 1, shown: "display" });
  const press = (root, id, early) => send({ t: "press", root, id, early });
  await until(() => enabled("save"));
  const [saveWindow] = roots();
  const saveRoot = saveWindow[1], saveID = control("save");
  const details = saveWindow[3].window;
  assert.deepEqual(details.first_size, [440, 175]);
  assert.equal(details.parent, parent.handle);
  assert.equal(details.modal, true);
  assert.equal(details.restorable, false);
  assert.ok(text("Home / Documents"), "the current Documents is distinct from the redirected shortcut");
  press(saveRoot, saveID);
  shown(saveRoot);
  press(saveRoot, saveID, "focus");
  await delay(15);
  assert.equal(control("replace"), undefined);
  assert.deepEqual(pins, []);
  const open = server.choose({ ...base, id: "two", kind: "open", picks: "files", allowsSeveral: true }, turn);
  const row = name => ops.findLast(op => op[0] === "rd" && op[4].some(item => item.key === name));
  await until(() => row("note.txt"));
  const openWindow = roots()[1];
  const openRoot = openWindow[1];
  assert.deepEqual(openWindow[3].window.first_size, [980, 600]);
  assert.notEqual(openWindow[3].window.id, details.id);
  assert.deepEqual(server.active(), [
    { id: "one", isWaitingForPerson: true }, { id: "two", isWaitingForPerson: false },
  ]);
  shown(openRoot);
  send({ t: "row", root: openRoot, id: row("note.txt")[1], key: "note.txt", action: 0 });
  await until(() => enabled("open"));
  press(saveRoot, saveID);
  await until(() => control("replace-confirm"));
  assert.ok(text("“Card.pdf” already exists in Home / Documents. Replacing it will erase its current contents."));
  const replace = control("replace-confirm");
  press(saveRoot, replace, "repeat");
  assert.deepEqual(pins, []);
  press(saveRoot, replace);
  assert.deepEqual(await save, { kind: "chosen", choice, filter: undefined });
  assert.deepEqual(server.active(), [{ id: "two", isWaitingForPerson: true }]);
  assert.equal(Buffer.from(pins[0].folder).toString(), join(home, "Documents"));
  assert.equal(Buffer.from(pins[0].items[0].name).toString(), "Card.pdf");
  press(openRoot, control("open"));
  assert.deepEqual(await open, { kind: "chosen", choice, filter: undefined });
  assert.equal(Buffer.from(pins[1].items[0].name).toString(), "note.txt");
  assert.deepEqual(windows.keys(), []);

  // Browse and simplify on the same native surface, with a live folder
  // selection. Saving after collapse must still refer to the visible name.
  const folderSave = server.choose({ ...base, kind: "save", id: "three", name: "note.txt" }, turn);
  await until(() => roots().length === 3 && enabled("save"));
  const third = roots()[2][1];
  shown(third);
  const browse = control("browse");
  press(third, browse);
  await until(() => control("toolbar-simplify") && row("Documents"));
  send({ t: "row", root: third, id: row("Documents")[1], key: "Documents", action: 0 });
  await until(() => row("Documents")[4].some(item => item.key === "Documents" && item.isSelected));
  assert.ok(text("Open Folder"));
  press(third, control("toolbar-simplify"));
  await until(() => control("browse") !== browse);
  assert.equal(roots().length, 3);
  assert.equal(server.active()[0].isWaitingForPerson, true);
  press(third, control("save"));
  await until(() => control("replace-confirm") !== replace);
  press(third, control("replace-confirm"));
  assert.deepEqual(await folderSave, { kind: "chosen", choice, filter: undefined });
  assert.equal(Buffer.from(pins[2].folder).toString(), home);
  assert.equal(Buffer.from(pins[2].items[0].name).toString(), "note.txt");

  const canceled = server.choose({ ...base, kind: "save", id: "four", folder: join(home, "Projects/Documents") }, turn);
  await until(() => roots().length === 4 && control("destination"));
  assert.ok(text("Home / Projects / Documents"));
  press(roots()[3][1], control("cancel"), "focus");
  assert.deepEqual(await canceled, { kind: "canceled" });
  assert.equal(pins.length, 3);
  assert.deepEqual(server.active(), []);
  assert.deepEqual(windows.keys(), []);

  send({ t: "closing", reason: "quit" });
  assert.equal(stopped, true);
});
