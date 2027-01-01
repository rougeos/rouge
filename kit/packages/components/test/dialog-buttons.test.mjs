// Cancel is no dialog's main button (owner, 2027-01-01, T3097; design/components.md, section 13):
// no source has a button that is both the cancel and the default button, and Dialog never makes one,
// whatever it is asked. The keys are held with real ones (dialog_choice.py, dialog_unasked.py).
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { parseSync } from "oxc-parser";
import { styleCompilerEsbuild } from "../../style/src/plugins.mjs";
import { componentFiles, kit } from "./component-structure.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

// A JSX element that is given both, whatever it is given them as, but a written `false`.
function cancelDefaults(path, source) {
  const found = [];
  const isOn = (attribute) => !(attribute.value?.type === "JSXExpressionContainer" && attribute.value.expression.value === false);
  const walk = (node) => {
    if (!node || typeof node !== "object") return;
    if (Array.isArray(node)) return node.forEach(walk);
    if (node.type === "JSXOpeningElement") {
      const on = new Set(node.attributes.filter((a) => a.type === "JSXAttribute" && isOn(a)).map((a) => a.name.name));
      if (on.has("isCancel") && on.has("isDefault")) found.push(`${path}:${source.slice(0, node.start).split("\n").length}`);
    }
    Object.values(node).forEach(walk);
  };
  walk(parseSync(path, source).program);
  return found;
}

test("the check sees a button that is both", () => {
  assert.equal(cancelDefaults("a.tsx", "<Button isCancel isDefault={isRisky} />;").length, 1);
  assert.equal(cancelDefaults("a.tsx", "<><Button isCancel isDefault={false} /><Button isDefault /></>;").length, 0);
});

test("no source has a button that is both Cancel and the default", () => {
  const files = [...componentFiles(), ...componentFiles(join(kit, "../apps"))];
  assert.ok(files.some((f) => f.endsWith("src/dialog.tsx")) && files.some((f) => f.includes("apps/files/")), "the sources are read");
  assert.deepEqual(files.flatMap((f) => cancelDefaults(f, readFileSync(join(kit, f), "utf8"))), []);
});

const pkg = fileURLToPath(new URL("..", import.meta.url));
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { Dialog } from "./src/dialog.tsx";
      export { Button } from "./src/button.tsx";
      export { Preview } from "./src/preview.tsx";`,
    resolveDir: pkg,
    loader: "ts",
  },
  outfile: join(dir, "dialog.mjs"),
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
const m = await import(pathToFileURL(join(dir, "dialog.mjs")).href);

// Drawn in a preview, which asks nothing of a window.
function buttonsOf(props) {
  let tree;
  act(() => { tree = create(h(m.Preview, null, h(m.Dialog, { title: "Title", onConfirm: () => {}, testID: "d", ...props }))); });
  const byId = Object.fromEntries(tree.root.findAllByType(m.Button).map((b) => [b.props.testID, b.props]));
  act(() => tree.unmount());
  return { cancel: byId["d-cancel"], confirm: byId["d-confirm"] };
}

const onCancel = () => {};

test("Dialog never makes Cancel its default, and never draws it as the main button", () => {
  for (const loss of [undefined, "chosen", "warned"]) {
    for (const hasNoDefaultButton of [false, true]) {
      const { cancel } = buttonsOf({ loss, hasNoDefaultButton, onCancel });
      assert.deepEqual([!!cancel.isDefault, cancel.variant], [false, undefined], `${loss}, ${hasNoDefaultButton}`);
    }
  }
});

test("the main button: the default unless the loss is only warned of, and held at a first click when something is lost", () => {
  const of = (props) => {
    const { confirm } = buttonsOf(props);
    return [!!confirm.isDefault, confirm.variant, !!confirm.isDestructive];
  };
  assert.deepEqual(of({ onCancel }), [true, "primary", false]);
  assert.deepEqual(of({ loss: "chosen", onCancel }), [true, "primary", true]);
  assert.deepEqual(of({ loss: "warned", onCancel }), [false, "danger", true]);
  // One button: the same.
  assert.deepEqual(of({ loss: "chosen" }), [true, "primary", true]);
  assert.deepEqual(of({ loss: "warned" }), [false, "danger", true]);
});
