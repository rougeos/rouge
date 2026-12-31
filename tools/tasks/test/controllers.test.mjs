// The app's controllers are the only way its window reaches the folder (kit/docs/app-structure.md):
// the window drawn over the fixture with its real controllers, and drawn again over an empty
// database with every controller replaced by a fake that returns what the real one returned, are
// the same tree. A component that read the database, or ran the writer, around its controller
// would draw something else the second time. The sources are compiled with esbuild and the style
// compiler, as the app is built, and rendered with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../../kit/packages/style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(app, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(app, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { TasksWindow } from "./src/tasksWindow.tsx";
      export { useTaskFolder } from "./src/useTaskFolder.ts";
      export { useTaskList } from "./src/useTaskList.ts";
      export { useTaskDetails } from "./src/useTaskDetails.ts";
      export { useTaskAnswer } from "./src/useTaskAnswer.ts";
      export { useNewTask } from "./src/useNewTask.ts";
      export { useCopyText } from "./src/useCopyText.ts";
      export { createSchema, loadFiles } from "./src/store.ts";
      export { FIXTURE_FILES } from "./src/fixture-files.ts";
      export { fake, realOf, Fakes } from "@rouge-kit/react";
      export { LiveDb, setDb } from "@rouge-kit/live-query";
      export { openSqliteSync } from "@rouge-kit/react/platform";`,
    resolveDir: app,
    loader: "ts",
  },
  outfile: join(dir, "app.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild({ css: join(app, "src", "app.css") })],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "app.mjs")).href);

const CONTROLLERS = { useTaskFolder: m.useTaskFolder, useTaskList: m.useTaskList, useTaskDetails: m.useTaskDetails, useTaskAnswer: m.useTaskAnswer, useNewTask: m.useNewTask, useCopyText: m.useCopyText };
const NOW = new Date("2026-12-16T18:00:00Z");
const refuse = () => Promise.reject(new Error("the test does not write"));

function database(files) {
  const db = new m.LiveDb(m.openSqliteSync(":memory:"));
  if (files) m.loadFiles(db, "fixture", files);
  else m.createSchema(db);
  return db;
}

// Functions are compared by their place, not their identity: handlers are made in each render.
const plain = (tree) => JSON.parse(JSON.stringify(tree, (_k, v) => (typeof v === "function" ? "[function]" : v)));
const keyOf = (name, args) => `${name}${JSON.stringify(args, (_k, v) => (typeof v === "function" ? "[function]" : v))}`;

function draw(props, fakes, db) {
  m.setDb(db);
  let r;
  // Not the active window: an active one publishes its commands to the native host, which a
  // render with react-test-renderer does not have (CommandWindow; both draws alike).
  act(() => { r = create(h(m.Fakes, { fakes }, h(m.TasksWindow, { folder: "fixture", now: NOW, offset: 0, isActive: false, testID: "tasks", onAnswer: refuse, onCreate: refuse, ...props }))); });
  const tree = plain(r.toJSON());
  act(() => r.unmount());
  return tree;
}

/** The window over the fixture with the real controllers; the values each controller returned. */
function real(props) {
  const values = new Map();
  const recording = Object.entries(CONTROLLERS).map(([name, c]) => m.fake(c, (...args) => {
    const value = m.realOf(c)(...args);
    values.set(keyOf(name, args), value);
    return value;
  }));
  const tree = draw(props, [], database(m.FIXTURE_FILES));
  draw(props, recording, database(m.FIXTURE_FILES));
  return { tree, values };
}

/** The window over an empty database, every controller returning what the real one did. */
function faked(props, values) {
  const replaying = Object.entries(CONTROLLERS).map(([name, c]) => m.fake(c, (...args) => {
    const key = keyOf(name, args);
    if (!values.has(key)) throw new Error(`no value recorded for ${key.slice(0, 200)}`);
    return values.get(key);
  }));
  return draw(props, replaying, database(undefined));
}

// Each state, and words it must show: the trees compared are the window, not an empty one.
const STATES = {
  "the inbox, a choice waiting on the owner": { props: { initialView: "inbox", start: "T010-choose-the-default-text-size.md" }, shows: ["Which size is body text?", "Send Answer"] },
  "all tasks, a task with a parent": { props: { initialView: "all", start: "T008-shell-the-clock-and-the-status-area.md" }, shows: ["Shell: the clock and the status area", "T006 Desktop shell prototype"] },
  "all tasks, a file that cannot be read": { props: { initialView: "all", start: "T015-notes-from-the-review.md" }, shows: ["T015-notes-from-the-review.md"] },
  "an area, a choice answered": { props: { initialView: "area:kit", start: "T007-shell-the-dock.md" }, shows: ["Where does the dock sit?", "Change Answer"] },
  "a search with no matches": { props: { initialView: "all", initialSearch: "zebra" }, shows: ["No Matches"] },
};

const texts = (node, out = []) => {
  if (typeof node === "string") out.push(node);
  else if (Array.isArray(node)) node.forEach((n) => texts(n, out));
  else if (node) texts(node.children, out);
  return out;
};

for (const [name, { props, shows }] of Object.entries(STATES)) {
  test(`the same tree with fakes as with the real controllers: ${name}`, () => {
    const r = real(props);
    const words = texts(r.tree).join("\n");
    for (const w of shows) assert.ok(words.includes(w), `the window shows "${w}"`);
    assert.deepStrictEqual(faked(props, r.values), r.tree);
  });
}

test("a priority task is said with its row's name and marked in its details (T2285)", () => {
  const file = "T004-scroll-bar-that-stays-inside-the-edge.md";
  const flagged = { ...m.FIXTURE_FILES, [file]: m.FIXTURE_FILES[file].replace("\n---\n", "\npriority: high\n---\n") };
  const tree = draw({ initialView: "all", start: file }, [], database(flagged));
  const found = [];
  const walk = (v) => {
    if (Array.isArray(v)) v.forEach(walk);
    else if (v && typeof v === "object") {
      found.push(v);
      Object.values(v).forEach(walk);
    }
  };
  walk(tree);
  const rows = found.filter((v) => v.isTask === true);
  assert.deepEqual(rows.filter((r) => r.isPriority).map((r) => r.tid), ["T004"]);
  assert.match(rows.find((r) => r.tid === "T004").label, /^Scroll bar that stays inside the edge, priority, T004, In Progress/);
  assert.doesNotMatch(rows.find((r) => r.tid === "T016").label, /priority/);
  const props = found.map((v) => v.props).filter(Boolean);
  assert.equal(props.find((p) => p.testID === "tasks-details-status")["aria-label"], "In Progress, Priority");
  assert.ok(props.some((p) => p.testID === "tasks-details-priority"), "the details' mark");
});
