// When the tooltip of a cut text comes and goes (src/cutTextTooltip.tsx; T1124), with the clock in the
// test's hands: a timer can end after the pointer has left and before React has drawn that, a gap
// that a run in a real window meets once in hundreds of times. The sources are compiled with esbuild
// and the style compiler, as an app is built, and rendered with react-test-renderer: no native host.
// What the tooltip shows and where, with a real pointer: test/truncate_middle.py.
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
  stdin: {
    contents: `
      export { CutTextTooltip } from "./src/cutTextTooltip.tsx";
      export { TOOLTIP_DELAY_MS } from "./src/tooltip.tsx";
      export { native } from "@rouge-kit/react";`,
    resolveDir: pkg, loader: "ts",
  },
  outfile: join(dir, "cutTextTooltip.mjs"), bundle: true, platform: "node", format: "esm", jsx: "automatic", jsxImportSource: "@rouge-kit/react",
  define: { "process.env.NODE_ENV": '"development"' },
  external: ["react", "react/*", "react-test-renderer", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  plugins: [styleCompilerEsbuild()], logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "cutTextTooltip.mjs")).href);

/** Longer than the time between two looks at an open tooltip's text. */
const RECHECKED_MS = 1000;

/** Two cut names in a list, one under the other and 20 points tall, and what a test does with the
 *  pointer and the clock. `under.text` is the first. */
function list(t) {
  t.mock.timers.enable({ apis: ["setTimeout", "setInterval"] });
  const under = { text: "North coast survey 2026 rev 2.pdf" };
  t.mock.method(m.native, "cutText", async (_, [, y]) => {
    const row = Math.floor(y / 20), text = [under.text, "West coast survey 2026 rev 5.pdf"][row];
    return text && { text, rect: [0, row * 20, 100, 20] };
  });
  let r;
  act(() => { r = create(h(m.CutTextTooltip, { isEnabled: true, testID: "list" }), { createNodeMock: () => ({}) }); });
  const at = () => r.root.find((n) => typeof n.type === "string" && n.props.onHoverChange).props;
  return {
    under,
    /** Everything in `steps` happens before React draws any of it. */
    together: (steps) => act(async () => steps(at())),
    shown: () => r.root.findAll((n) => typeof n.type === "string" && n.props.testID === "list-tip").map((n) => n.props["aria-label"])[0],
    end: () => act(() => r.unmount()),
  };
}

const rest = async (t, l) => {
  await l.together((e) => e.onPointerMove({ x: 50, y: 10 }));
  await l.together(() => t.mock.timers.tick(m.TOOLTIP_DELAY_MS));
  assert.equal(l.shown(), "North coast survey 2026 rev 2.pdf", "shown once the pointer has rested");
};

test("an open tooltip follows what comes under a pointer that stays still, and closes when nothing cut is there", async (t) => {
  const l = list(t);
  await rest(t, l);
  l.under.text = "South coast survey 2026 sheet 11.pdf";
  await l.together(() => t.mock.timers.tick(RECHECKED_MS));
  assert.equal(l.shown(), "South coast survey 2026 sheet 11.pdf");
  l.under.text = undefined;
  await l.together(() => t.mock.timers.tick(RECHECKED_MS));
  assert.equal(l.shown(), undefined);
  l.end();
});

test("a pointer that leaves as the text is looked at again takes the tooltip with it", async (t) => {
  const l = list(t);
  await rest(t, l);
  await l.together((e) => {
    e.onHoverChange(false);
    t.mock.timers.tick(RECHECKED_MS);
  });
  assert.equal(l.shown(), undefined, "gone as the pointer left");
  await l.together(() => t.mock.timers.tick(RECHECKED_MS));
  assert.equal(l.shown(), undefined, "and not back");
  l.end();
});

test("a pointer that moves to another name as the text is looked at again waits for a rest there", async (t) => {
  const l = list(t);
  await rest(t, l);
  await l.together((e) => {
    e.onPointerMove({ x: 50, y: 30 });
    t.mock.timers.tick(m.TOOLTIP_DELAY_MS - 1);
  });
  assert.equal(l.shown(), undefined);
  await l.together(() => t.mock.timers.tick(1));
  assert.equal(l.shown(), "West coast survey 2026 rev 5.pdf");
  l.end();
});
