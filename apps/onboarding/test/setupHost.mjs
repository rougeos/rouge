// Real subscriptions and password handle with a generated host. A Window exercises the
// confirmation guard until T2956 also supports it on the setup program’s shell surface.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after } from "node:test";
import { pathToFileURL } from "node:url";
import { build } from "esbuild";

const root = join(import.meta.dirname, "../../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "setup-host-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "setup.mjs");
await build({
  stdin: {
    contents: `export { useSetupNetwork } from "./useSetupNetwork.ts";
      export { usePersonalSetup } from "./usePersonalSetup.ts";
      export { Window, render } from "@rouge-kit/react";`,
    resolveDir: join(import.meta.dirname, "../src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

export let send;
export const ids = new Map();
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) {
    for (const [op, id, type, props] of JSON.parse(batch).ops) {
      if (op === "c") {
        ids.set(props.id, id);
        if (type === "input") {
          assert.equal(props.secure, true);
        }
      } else if (op === "cp") {
        queueMicrotask(() => send({ t: "password", id, empty: true, same: false }));
      }
    }
  },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
export const { Window, render, useSetupNetwork, usePersonalSetup } = await import(pathToFileURL(bundle).href);
