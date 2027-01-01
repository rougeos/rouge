// The generated host exercises the real confirmation guard on a setup surface and in a window.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { after } from "node:test";
import { pathToFileURL } from "node:url";
import { compileCatalogs, packagesOf, writeCatalogs } from "@rouge-kit/cli/catalogs";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";

const root = join(import.meta.dirname, "../../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "setup-host-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "setup.mjs");
const app = join(import.meta.dirname, "..");
const built = await build({
  stdin: {
    contents: `export { useSetupNetwork } from "./useSetupNetwork.ts";
      export { SetupPrivacy } from "./setupPrivacy.tsx";
      export { usePrivacyCities } from "./usePrivacyCities.ts";
      export { ZonePicker } from "./zonePicker.tsx";
      export { useZonePicker } from "./useZonePicker.ts";
      export { startFakeCities } from "@rouge-kit/system/testing";
      export { useSetupZone } from "./useSetupZone.ts";
      export { useSetupAppearance } from "./useSetupAppearance.ts";
      export { usePersonalSetup } from "./usePersonalSetup.ts";
      export { PersonalSetup } from "./personalSetup.tsx";
      export { usePersonalStatus } from "./usePersonalStatus.ts";
      export { ComputerSetup } from "./computerSetup.tsx";
      export { computerDraft } from "./computerAnswers.ts";
      export { useComputerSetup } from "./useComputerSetup.ts";
      export { currentLanguage, setLanguage } from "@rouge-kit/intl";
      export { computer, current, useSystemValue, watch } from "@rouge-kit/system";
      export { fake, Fakes, ShellSurface, Window, render } from "@rouge-kit/react";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle, platform: "node", format: "esm", bundle: true,
  jsx: "automatic", jsxImportSource: "@rouge-kit/react", metafile: true,
  plugins: [styleCompilerEsbuild({ css: join(app, "src/app.css") })],
  external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
});

const inputs = Object.keys(built.metafile.inputs).map(path => resolve(path));
writeCatalogs(bundle, compileCatalogs({ app, packages: packagesOf(inputs) }));

export let send;
export const nodes = new Map();
export const ids = new Map();
const parents = new Map();
/** The elements that the app gave the keyboard to, in order (`native.focusFirst`). */
export const focused = [];
export function under(id, root) {
  for (let node = id; node; node = parents.get(node)) {
    if (node === root) return true;
  }
  return false;
}
globalThis.__kitHost = {
  connect(listener) { send = event => listener(JSON.stringify(event)); },
  apply(batch) {
    for (const [op, id, type, props, records] of JSON.parse(batch).ops) {
      if (op === "c") {
        if (props.id) ids.set(props.id, id);
        nodes.set(id, props);
        if (type === "input" && !["setup-city", "setup-place", "setup-full-name",
          "setup-account-name", "setup-computer-name"].includes(props.id)) {
          assert.equal(props.secure, true);
        }
      } else if (op === "u") {
        Object.assign(nodes.get(id), type);
        if (type.follows_size) queueMicrotask(() => send({ t: "size", id, w: 1080, h: 680 }));
      } else if (op === "a") {
        parents.set(type, id);
      } else if (op === "hd") {
        queueMicrotask(() => send({ t: "handed", ask: id, handed: true }));
      } else if (op === "rd") {
        (nodes.get(id).items ??= []).splice(type, props, ...records);
      } else if (op === "t") {
        nodes.get(id).text = type;
      } else if (op === "d") {
        parents.delete(type);
        nodes.delete(type);
      } else if (op === "ff") {
        focused.push(id);
        queueMicrotask(() => send({ t: "focusedfirst", ask: type, found: true }));
      } else if (op === "fp") {
        queueMicrotask(() => send({ t: "focusplace", ask: type }));
      } else if (op === "cp") {
        queueMicrotask(() => send({ t: "password", id, empty: true, same: false }));
      }
    }
  },
  request() { return "null"; },
  dropBytes() {},
};
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
export const {
  PersonalSetup, usePersonalStatus, ComputerSetup, computer, current, useSystemValue, watch, computerDraft, currentLanguage, fake, Fakes, render, setLanguage,
  useComputerSetup, useSetupNetwork, SetupPrivacy, usePrivacyCities, ZonePicker, useZonePicker, startFakeCities, useSetupZone, useSetupAppearance, usePersonalSetup, ShellSurface, Window,
} = await import(pathToFileURL(bundle).href);
