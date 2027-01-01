// The environment page's line about a download (T2987), with Kit's real views.
import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { styleCompilerEsbuild } from "@rouge-kit/style/plugins";
import { build } from "esbuild";
import { createElement } from "react";
import { act, create } from "react-test-renderer";

const app = join(import.meta.dirname, "..");
const root = join(app, "../../build");
await mkdir(root, { recursive: true });
const dir = await mkdtemp(join(root, "settings-download-"));
after(() => rm(dir, { recursive: true, force: true }));
const bundle = join(dir, "download.mjs");
await build({
  stdin: {
    contents: `
      export { EnvironmentDownload } from "./environmentDownload.tsx";
      export { SectionRow, Spinner } from "@rouge-kit/components";`,
    resolveDir: join(app, "src"),
  },
  outfile: bundle,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  jsxImportSource: "@rouge-kit/react",
  bundle: true,
  external: ["react", "react/*", "bun:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()],
});
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
process.env.KIT_LANG = "en";
const { EnvironmentDownload, SectionRow, Spinner } = await import(pathToFileURL(bundle).href);

test("a download that waits for the network keeps its amount, stops its ring and offers nothing", async t => {
  const page = isWaitingForNetwork => createElement(EnvironmentDownload, {
    name: "Development", testID: "environment", isDisabled: false, onDownload() {},
    setup: { kind: "fetching", received: 96_000_000, total: 320_000_000, isWaitingForNetwork },
  });
  let tree;
  await act(() => { tree = create(page()); });
  t.after(() => act(() => tree.unmount()));
  for (const [isWaiting, label] of [
    [true, "Waiting for the network…"], [undefined, "Downloading…"], [true, "Waiting for the network…"],
  ]) {
    await act(() => tree.update(page(isWaiting)));
    const row = tree.root.findByType(SectionRow).props;
    const ring = tree.root.findByType(Spinner).props;
    assert.equal(String(row.label), label);
    assert.match(String(row.value), /96\sMB.* of about .*320\sMB/);
    // The line is what a screen reader is told as it changes; the amount is not.
    assert.equal(row.isStatus, true);
    assert.equal(row.isWarning, undefined);
    assert.equal(ring.isStill, isWaiting);
    assert.equal(ring.value, 0.3);
    assert.match(String(ring.label), /^Downloading /);
    assert.equal(tree.root.findAll(node => typeof node.props.onPress === "function").length, 0);
  }
});
