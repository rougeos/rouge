// Whether the locked screen knows of another account (T2595), by what the accounts service's list says of it.
// The list is a stand-in; the hook is compiled as the app is built, and rendered with react-test-renderer.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const app = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(app, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(app, "node_modules", ".test-person-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

const STANDINS = {
  "@rouge-kit/system": `
    export const accounts = { list: "list" };
    export let read = { kind: "unknown" };
    export const reads = next => { read = next; };
    export const useSystemValue = source => (source ? read : { kind: "unknown" });`,
  "@rouge-kit/lock-look": `export const personColor = () => "#000000";`,
  "./lockLine.ts": `export const nameOf = (name, user) => name ?? user;`,
};
await build({
  stdin: { contents: `export { usePerson } from "./src/usePerson.ts"; export { reads } from "@rouge-kit/system";`, resolveDir: app, loader: "ts" },
  outfile: join(dir, "person.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [{
    name: "stand-ins",
    setup: b => {
      b.onResolve({ filter: /^(@rouge-kit\/(system|lock-look)|\.\/lockLine\.ts)$/ }, args => ({ path: args.path, namespace: "stand-in" }));
      b.onLoad({ filter: /.*/, namespace: "stand-in" }, args => ({ contents: STANDINS[args.path], loader: "js" }));
    },
  }],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "person.mjs")).href);

/** A list as it is read for one who is an administrator or not, with so many others. */
const list = (isAdministrator, others, isComplete = true) => ({
  kind: "value",
  value: { own: { signInName: "ada", isAdministrator }, others: Array.from({ length: others }, () => ({})), isComplete },
});

test("another account is known only once the list says so, and follows the list", () => {
  let person;
  const Probe = () => { person = m.usePerson(undefined); return null; };
  let r;
  act(() => { r = create(h(Probe)); });
  const after = read => {
    m.reads(read);
    act(() => r.update(h(Probe)));
    return person.hasOtherAccount;
  };
  assert.equal(person.hasOtherAccount, false, "not read yet");
  assert.equal(after({ kind: "noService" }), false, "no service");
  assert.equal(after(list(true, 0)), false, "one account");
  assert.equal(after(list(true, 0, false)), true, "somebody may be missing, nobody else listed");
  assert.equal(after(list(true, 0)), false, "the list is whole again, with one account");
  assert.equal(after(list(true, 1)), true, "a second one is added");
  assert.equal(after({ kind: "unknown" }), true, "what was last read holds");
  assert.equal(after(list(true, 0)), false, "the second one is removed");
  assert.equal(after(list(true, 1, false)), true, "somebody is listed, others may be missing");
  assert.equal(after(list(false, 0)), true, "who is no administrator is not the only one");
  act(() => r.unmount());
});
