// With no environment, what the window says follows Developer Mode, and a return to the window reads
// it again (T3044). The whole app on Kit's renderer, its own client, and the system's stand-in.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { startFakeEnvironments } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "terminal-mode-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "terminal.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { connectTerminal, listEnvironments, newSession } from "./sessions.ts";
      export { render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});

// What the window holds, as the host is told of it.
const nodes = new Map([[0, { kids: [] }]]);
const batches = [];
let send;
let windowId;
const words = (id = 0) => {
  const node = nodes.get(id);
  return [node.text, ...node.kids.map(words)].filter(Boolean).join("\n");
};
const detach = child => nodes.forEach(node => { node.kids = node.kids.filter(kid => kid !== child); });
globalThis.__kitHost = {
  connect(hear) {
    send = event => hear(JSON.stringify(event));
  },
  apply(batch) {
    for (const [op, id, value, before] of JSON.parse(batch).ops) {
      if (op === "c") {
        nodes.set(id, { kids: [], text: before?.text });
        if (value === "window") windowId = id;
      } else if (op === "t") {
        nodes.get(id).text = value;
      } else if (op === "u" && "text" in value) {
        nodes.get(id).text = value.text;
      } else if (op === "a") {
        detach(value);
        const { kids } = nodes.get(id);
        const at = kids.indexOf(before);
        kids.splice(at < 0 ? kids.length : at, 0, value);
      } else if (op === "d") {
        detach(value);
      }
    }
    batches.push(words());
  },
  request: () => "null",
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";
const { Terminal, connectTerminal, listEnvironments, newSession, render } = await import(pathToFileURL(bundle).href);

const OLD = "You need an administrator account. In Settings → Account, check that Developer Mode is on for your account.";
const NEW = "Add one in Settings → Environments.";
const NONE = "No development environments found.";

const settle = () => act(async () => sleep(300));
const focus = on => act(async () => {
  send({ t: "windowfocus", root: windowId, on, ms: 1 });
  await sleep(300);
});
async function comeBack() {
  await focus(false);
  await focus(true);
}

async function open(t, start) {
  const fake = await startFakeEnvironments(start);
  const previous = process.env.XDG_RUNTIME_DIR;
  process.env.XDG_RUNTIME_DIR = fake.folder;
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
    process.env.XDG_RUNTIME_DIR = previous;
  });
  batches.length = 0;
  const service = { list: listEnvironments, create: newSession, connect: connectTerminal };
  await act(async () => render(createElement(Terminal, { service })));
  await focus(true);
  await settle();
  return fake;
}

const shows = (detail) => {
  assert.ok(words().includes(NONE), words());
  assert.equal(words().includes(NEW), detail === NEW, words());
  assert.equal(words().includes(OLD), detail === OLD, words());
};
const neverSaid = sentence => assert.equal(batches.some(text => text.includes(sentence)), false);

test("with Developer Mode on and none, it says where one is added, and never the other words", async t => {
  await open(t, { isDeveloperModeOn: true });
  shows(NEW);
  neverSaid(OLD);
});

test("with Developer Mode off, today's words", async t => {
  await open(t, { isDeveloperModeOn: false });
  shows(OLD);
  neverSaid(NEW);
});

test("where the system does not say, today's words", async t => {
  await open(t, {});
  shows(OLD);
  neverSaid(NEW);
});

test("an environment added elsewhere is there on the way back, with nothing pressed", async t => {
  const fake = await open(t, { isDeveloperModeOn: true });
  fake.set({ environments: [{ id: "0123456789ab", name: "Website", setup: { kind: "ready" } }] });
  await settle();
  shows(NEW);
  batches.length = 0;
  await comeBack();
  assert.ok(words().includes("Website") && !words().includes(NONE), words());
  assert.ok(words().includes("Start and Open Shell"), words());
  neverSaid("Checking development environments…");
  assert.equal(fake.calls.includes("NewSession"), false);
});

test("Developer Mode turned on elsewhere changes the words on the way back, and nothing else shows between", async t => {
  const fake = await open(t, { isDeveloperModeOn: false });
  fake.set({ isDeveloperModeOn: true });
  await settle();
  shows(OLD);
  batches.length = 0;
  await comeBack();
  shows(NEW);
  neverSaid("Checking development environments…");
});
