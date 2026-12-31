// The empty state's parts (src/emptyState.tsx, T951): what it draws and names for what it is given,
// and what it keeps back while the answer is not known. The sources are compiled as an app is
// built and rendered with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const pkg = fileURLToPath(new URL("..", import.meta.url));
// Inside the package (gitignored by node_modules), so `react` resolves from kit's node_modules.
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { EmptyState } from "./src/emptyState.tsx";
      export { Button } from "./src/button.tsx";
      export { folderOpen } from "@rouge-kit/icons";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "emptyState.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "emptyState.mjs")).href);

const host = (tree, testID) => tree.root.findAll((n) => typeof n.type === "string" && n.props.testID === testID)[0];
const named = (tree, role) => tree.root.findAll((n) => typeof n.type === "string" && n.props.role === role);
const written = (n) => n.children.filter((c) => typeof c === "string").join("");

function rendered(props, ...children) {
  let tree;
  act(() => {
    tree = create(h(m.EmptyState, props, ...children));
  });
  return tree;
}

const button = (label) => h(m.Button, { key: label, testID: label, onPress: () => {} }, label);

test("a status named by the title and described by the sentence, its parts in order", () => {
  const tree = rendered({ title: "No Notes Yet", description: "Kept on this device.", icon: m.folderOpen }, button("one"), button("two"));
  const [status] = named(tree, "status");
  assert.equal(status.props["aria-label"], "No Notes Yet");
  assert.equal(status.props["aria-description"], "Kept on this device.");
  assert.equal(written(host(tree, "empty-state-title")), "No Notes Yet");
  assert.equal(written(host(tree, "empty-state-description")), "Kept on this device.");
  const order = status.findAll((n) => typeof n.type === "string" && typeof n.props.testID === "string" && n !== status).map((n) => n.props.testID);
  assert.deepEqual(order.filter((id) => !id.startsWith("one-") && !id.startsWith("two-")),
    ["empty-state-icon", "empty-state-title", "empty-state-description", "empty-state-actions", "one", "two"]);
});

test("a title alone draws nothing else", () => {
  const tree = rendered({ title: "This Folder Is Empty", testID: "es" });
  assert.equal(written(host(tree, "es-title")), "This Folder Is Empty");
  for (const part of ["es-icon", "es-description", "es-actions"]) {
    assert.ok(!host(tree, part), part);
  }
});

test("while loading there is the spinner and no text of the answer", () => {
  const tree = rendered({ title: "No Notes Yet", description: "Kept.", icon: m.folderOpen, isLoading: true }, button("one"));
  assert.ok(host(tree, "empty-state-loading"));
  for (const part of ["empty-state", "empty-state-title", "empty-state-description", "empty-state-icon", "one"]) {
    assert.ok(!host(tree, part), part);
  }
  const [status, ...others] = named(tree, "status");
  assert.equal(others.length, 0);
  assert.notEqual(status.props["aria-label"], "No Notes Yet");
});
