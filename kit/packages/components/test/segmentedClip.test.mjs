// A segmented control whose labels cross-fade cuts them at the track and at each segment, and one
// whose labels do not cuts nothing, as with Reduce Motion (src/segmentedControl.tsx; T372), on the
// tree React renders: compiled with esbuild and the style compiler, no native host. What is drawn
// outside the track is looked at in test/tabs-clip.check.mjs.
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
mkdirSync(join(pkg, "node_modules"), { recursive: true });
const dir = mkdtempSync(join(pkg, "node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: { contents: `export { SegmentedControl } from "./src/segmentedControl.tsx";`, resolveDir: pkg, loader: "ts" },
  outfile: join(dir, "segmented.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "segmented.mjs")).href);

const options = [{ value: "a", label: "Usage" }, { value: "b", label: "Internationalization and Accessibility" }];

/** The track and the segments as drawn. */
function parts(props) {
  let r;
  act(() => { r = create(h(m.SegmentedControl, { label: "Pages", options, value: "a", testID: "tabs", ...props })); });
  const hosts = r.root.findAll((n) => typeof n.type === "string");
  return {
    track: hosts.find((n) => n.props.testID === "tabs"),
    segments: options.map((o) => hosts.find((n) => n.props.testID === `tabs-${o.value}`)),
  };
}

const clips = (node) => node.props.tw.clip === true;

test("cross-fading labels are cut at the track and at their segment", () => {
  const { track, segments } = parts({ isCrossFading: true });
  assert.ok(clips(track), "the track cuts");
  for (const s of segments) assert.ok(clips(s), "each segment cuts");
});

test("labels that do not cross-fade are not cut", () => {
  for (const props of [{}, { isCrossFading: true, hasEqualSegments: true }]) {
    const { track, segments } = parts(props);
    assert.ok(!clips(track));
    for (const s of segments) assert.ok(!clips(s));
  }
});
