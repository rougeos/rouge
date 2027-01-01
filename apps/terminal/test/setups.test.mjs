// T2987. The controller that follows downloads, in a real window: the sandbox has no service file, so a
// return to the window is what reads again what does not move by itself.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { startFakeEnvironments } from "@rouge-kit/system/testing";
import { build } from "esbuild";
import { act, createElement } from "react";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "terminal-setups-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "setups.mjs");
await build({
  stdin: {
    contents: `
      export { useEnvironmentSetups } from "./useEnvironmentSetups.ts";
      export { Window, render } from "@rouge-kit/react";
      export { environmentsAt } from "@rouge-kit/system/environments";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

let send;
let windowId;
globalThis.__kitHost = {
  connect(hear) {
    send = event => hear(JSON.stringify(event));
  },
  apply(batch) {
    for (const [op, id, tag] of JSON.parse(batch).ops) {
      if (op === "c" && tag === "window") {
        windowId = id;
      }
    }
  },
  request: () => "null",
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { useEnvironmentSetups, environmentsAt, render, Window } = await import(pathToFileURL(bundle).href);

test("a return to the window reads a held download again, and reads nothing where every image is there", async t => {
  const id = "0123456789ab";
  const fake = await startFakeEnvironments({ environments: [{ id, name: "Development", setup: { kind: "waiting" } }] });
  const source = environmentsAt({ file: "/nonexistent/requests", socket: { path: fake.path } }).developmentEnvironments;
  let listed = [{ id, needsDownload: true }];
  let seen;
  function Read() {
    seen = useEnvironmentSetups(source, listed, undefined).environments;
    return null;
  }
  const show = () => act(async () => render(createElement(Window, { title: "Test", onClose() {} }, createElement(Read))));
  const focus = on => act(async () => {
    send({ t: "windowfocus", root: windowId, on, ms: 1 });
    await sleep(300);
  });
  t.after(async () => {
    await act(async () => render(null));
    await fake.stop();
  });
  await show();
  await focus(true);
  await act(async () => sleep(300));
  assert.equal(seen[0].setup.kind, "waiting");
  // Downloaded from Settings meanwhile: nothing here is told.
  fake.setSetup(id, { kind: "fetching", received: 5 });
  await focus(false);
  let before = fake.calls.length;
  await act(async () => sleep(2500));
  assert.equal(fake.calls.length, before);
  assert.equal(seen[0].setup.kind, "waiting");
  await focus(true);
  assert.equal(seen[0].setup.received, 5);

  listed = [{ id }];
  await show();
  await focus(false);
  before = fake.calls.length;
  await focus(true);
  await act(async () => sleep(1500));
  assert.equal(fake.calls.length, before);
});
