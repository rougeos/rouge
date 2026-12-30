// The sound item of the bar (src/soundStatus.tsx, T2762): its speaker is the filled one at every
// level, as its neighbours are, and the same speaker at each, so that nothing moves between levels.
// The sources are compiled as an app is built and rendered with react-test-renderer: no native host.
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { createElement as h } from "react";
import { act, create } from "react-test-renderer";
import { styleCompilerEsbuild } from "../../../../kit/packages/style/src/plugins.mjs";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const app = fileURLToPath(new URL("..", import.meta.url));
const kit = join(app, "..", "..", "..", "kit");
// Inside the components' package (gitignored by node_modules), so `react` resolves.
mkdirSync(join(kit, "packages/components/node_modules"), { recursive: true });
const dir = mkdtempSync(join(kit, "packages/components/node_modules", ".test-"));
process.on("exit", () => rmSync(dir, { recursive: true, force: true }));
await build({
  stdin: {
    contents: `
      export { SoundStatus } from "./src/soundStatus.tsx";
      export { useSound } from "@rouge-kit/shell-controls/useSound";
      export { soundFixture, fixtureOutput } from "@rouge-kit/shell-controls/soundFixture";
      export { fake, Fakes } from "@rouge-kit/react";`,
    resolveDir: app,
    loader: "ts",
  },
  outfile: join(dir, "soundStatus.mjs"),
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
const m = await import(pathToFileURL(join(dir, "soundStatus.mjs")).href);

/** The speaker the item draws for a volume. */
function drawn(level, isMuted = false) {
  const controller = m.soundFixture({ level: isMuted ? 0 : level, output: { ...m.fixtureOutput, isMuted } });
  let tree;
  act(() => {
    tree = create(h(m.Fakes, { fakes: [m.fake(m.useSound, () => controller)] }, h(m.SoundStatus)));
  });
  const [icon] = tree.root.findAll((n) => typeof n.type === "string" && n.props.glyph !== undefined);
  return icon.props;
}

test("the bar's speaker is filled when muted and at every level, on one body", () => {
  const cases = [drawn(0.5, true), drawn(0), drawn(0.25), drawn(0.8)];
  assert.deepEqual(cases.map((c) => c.glyph.name), ["volume-x", "volume", "volume-1", "volume-2"]);
  assert.deepEqual(cases.map((c) => c.filled), [true, true, true, true]);
  // The speaker alone is the start of each of the others: nothing moves between levels.
  const speaker = cases[1].glyph.f;
  assert.ok(speaker, "the level of nothing has a filled speaker");
  for (const { glyph } of cases) {
    assert.ok(glyph.f.startsWith(speaker), glyph.name);
  }
});
