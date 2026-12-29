// The colors that libadwaita's apps are given while the person has asked for ours (T482, D223):
// desktop/portal/src/gtk-colors.css is made from the design's tokens, here, and never by hand.
// After a change of a token: node packages/components/test/gtk-colors.test.mjs --write
//
// They are set as libadwaita's named colors, from which it makes its variables: an app that sets such a
// variable itself, its own accent for one, keeps it. What libadwaita makes from another color (the accent
// as text) is left to it.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { createResolver } from "../../style/src/resolve.mjs";

const FILE = new URL("../../../../desktop/portal/src/gtk-colors.css", import.meta.url);

/** A token, or one for light and one for dark, for each of libadwaita's colors. */
const PLANES = {
  "accent-bg": "accent",
  "accent-fg": "accent-ink",
  "window-bg": "window-content",
  "view-bg": "window-content",
  "headerbar-bg": "chrome",
  "headerbar-backdrop": "chrome",
  "headerbar-shade": "line-0",
  "sidebar-bg": "chrome",
  "sidebar-backdrop": "chrome",
  "sidebar-shade": "line-0",
  "sidebar-border": "line-0",
  "secondary-sidebar-bg": "chrome",
  "secondary-sidebar-backdrop": "chrome",
  "secondary-sidebar-shade": "line-0",
  "secondary-sidebar-border": "line-0",
  "card-bg": "fill-1",
  "card-shade": "line-0",
  "dialog-bg": ["surface-1", "surface-2"],
  "popover-bg": ["surface-1", "surface-2"],
  "popover-shade": "line-0",
  "thumbnail-bg": ["surface-1", "surface-2"],
};
const TEXTS = ["window", "view", "headerbar", "sidebar", "secondary-sidebar", "card", "dialog", "popover", "thumbnail"];
const STATES = { destructive: "danger", error: "danger", success: "positive", warning: "warning" };
/** Words on those four: white in light, the dark ink in dark. The least is 4.6:1, on positive in light. */
const STATE_INK = ["#ffffff", "#1a1a1a"];

async function made() {
  const design = await createResolver();
  const token = (utility, look) => {
    const { style, issues } = design.resolveClasses([utility]);
    assert.deepEqual(issues, [], utility);
    return (style.fill ?? style.color)[look];
  };
  const block = (scheme, look, at) => {
    const colors = {};
    for (const [name, plane] of Object.entries(PLANES)) colors[name] = token(`bg-${Array.isArray(plane) ? plane[at] : plane}`, look);
    for (const name of TEXTS) colors[`${name}-fg`] = token("text-primary", look);
    for (const [name, state] of Object.entries(STATES)) {
      colors[`${name}-bg`] = token(`bg-${state}`, look);
      colors[`${name}-fg`] = STATE_INK[at];
    }
    return [
      `@media (prefers-color-scheme: ${scheme}) and (prefers-contrast: no-preference) {`,
      ...Object.keys(colors).sort().map(name => `  @define-color ${name.replaceAll("-", "_")}_color ${colors[name]};`),
      "}",
      "",
    ].join("\n");
  };
  return block("light", "l", 0) + block("dark", "d", 1);
}

if (process.argv.includes("--write")) writeFileSync(FILE, await made());
else test("the colors given to libadwaita's apps are the design's", async () => assert.equal(readFileSync(FILE, "utf8"), await made()));
