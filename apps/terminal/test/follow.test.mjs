// A change made elsewhere shows in a Terminal that stays open and is not come back to (T3128). The
// whole app on Kit's renderer, with its own client and Kit's list, over the system's stand-in, as its
// sandbox sees the service: a runtime folder with the socket alone, so that the service's `Watch` is
// the one thing that tells.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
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
const dir = await mkdtemp(join(root, "terminal-follow-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "terminal.mjs");
await build({
  stdin: {
    contents: `
      export { Terminal } from "./terminal.tsx";
      export { connectTerminal, followEnvironments, listEnvironments, newSession } from "./sessions.ts";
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

// The app's runtime folder, known before the client is loaded. Short, as a socket's path must be.
const runtime = await mkdtemp(join(tmpdir(), "tf-"));
after(() => rm(runtime, { recursive: true, force: true }));
await mkdir(join(runtime, "rouge-environments"));
process.env.XDG_RUNTIME_DIR = runtime;

const nodes = new Map([[0, { kids: [] }]]);
const words = (id = 0) => {
  const node = nodes.get(id);
  return [node.text, ...node.kids.map(words)].filter(Boolean).join("\n").replaceAll(/[\u2068\u2069]/g, "");
};
const detach = child => nodes.forEach(node => { node.kids = node.kids.filter(kid => kid !== child); });
globalThis.__kitHost = {
  connect() {},
  apply(batch) {
    for (const [op, id, value, before] of JSON.parse(batch).ops) {
      if (op === "c") {
        nodes.set(id, { kids: [], text: before?.text });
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
  },
  request: () => "null",
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";
const { Terminal, connectTerminal, followEnvironments, listEnvironments, newSession, render } = await import(pathToFileURL(bundle).href);

async function until(isSo) {
  const end = performance.now() + 10_000;
  while (!isSo()) {
    assert.ok(performance.now() < end, words());
    await act(async () => sleep(20));
  }
}

const ID = "0123456789ab";

test("a rename, a new environment and a removal show with nothing pressed and no return to the window", async t => {
  const fake = await startFakeEnvironments({ environments: [{ id: ID, name: "Web", setup: { kind: "waiting" } }] });
  await symlink(fake.path, join(runtime, "rouge-environments/sessions.sock"));
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  const service = { list: listEnvironments, create: newSession, connect: connectTerminal, follow: followEnvironments };
  await act(async () => render(createElement(Terminal, { service })));
  await until(() => words().includes("Web") && fake.calls.includes("Watch"));
  fake.set({ environments: [{ id: ID, name: "Website", setup: { kind: "waiting" } }] });
  await until(() => words().includes("Website"));
  fake.set({ environments: [
    { id: ID, name: "Website", setup: { kind: "waiting" } }, { id: "ba9876543210", name: "Rust", state: "running" },
  ] });
  await until(() => words().includes("Rust"));
  fake.set({ environments: [{ id: "ba9876543210", name: "Rust", state: "running" }] });
  await until(() => !words().includes("Website"));
  assert.equal(fake.calls.filter(call => call === "Watch").length, 1);
  assert.equal(fake.calls.includes("NewSession"), false);
});
