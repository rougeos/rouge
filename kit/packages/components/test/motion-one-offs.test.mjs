// The product moves on the standard motion (D229; kit/docs/motion.md): a component names a purpose
// (`motion-resize`, or `enter-scale` and `exit-scale` on their defaults), never a curve or a
// duration of its own. This reads the sources and names every one-off that is left; each is listed
// below with its reason, and a new one fails.
//
// What is a one-off, in the `.ts` and `.tsx` files of kit/ and of apps/:
//
// - a class, in a Tiwi template or a `className`, that names a curve or a time: `transition` and
//   `transition-*` (0.15 s of its own), `duration-*`, `ease-*`, `spring` and `spring-*`, `delay-*`,
//   `enter-delay-*`, whatever variant is before it;
// - a `spring` given as a prop, or in a `drag` prop: its numbers are the caller's;
// - a spring written in numbers: an object's `bounce: 0.15`;
// - in a style sheet other than the framework's own: `cubic-bezier(…)`, a `--ui-spring`, an
//   `animation` or a `transition`.
//
// Not seen: a motion computed frame by frame or timed by a timer without any of the above. The
// framework's own numbers (design/theme.css, packages/style/utilities.css, crates/core/src/theme.rs)
// are where the set is written, so they are not judged here. No Rust app has a style yet.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { parseSync } from "oxc-parser";
import { componentFiles, kit } from "./component-structure.mjs";

const root = join(kit, "..");

// Not the product: tests; the canvas's entries, which put curves beside each other to be compared;
// and the two demos, which show each thing the framework can draw, its springs among them.
const OUT_OF_SCOPE = [/\/test\//, /^kit\/tests\//, /\.canvas\.tsx$/, /^kit\/apps\/canvas\/entries\//, /^kit\/apps\/(demo|web-demo)\//];
// The framework's own sheets: the tokens, the utilities, and Tailwind's stock theme under them.
const SHEETS = ["kit/design/theme.css", "kit/packages/style/utilities.css", "kit/crates/style-resolve/assets/tailwind-theme.css"];

// The one-offs that stay, each with its reason, and exactly what each file holds: another one in the
// same file fails, and so does one that is gone. A piece the owner settled in a round of its own
// keeps what was settled (D229: "places the owner has settled in their own rounds are left").
const KEPT = {
  // The one exception of the set itself. The owner, 2026-12-23: "Don't update the current switch
  // animation, I like it as-is." (T147, D229)
  "kit/packages/components/src/switch.tsx": ["duration-250", "duration-250", "ease-out", "ease-overshoot", "transition", "transition"],
  // The number's roll, settled in T283. On Resize the leaving digit is seen for too small a part of
  // the roll (test/animated_number.py, exit-visible).
  "kit/packages/components/src/animatedNumber.tsx": ["spring-settle", "spring-settle"],
  // The fade's time, a prop of the control, settled with its queue in T342; its box is on Resize.
  // 600 ms is for a whole screen's background, as the lock screen's was settled in T310.
  "kit/packages/components/src/crossFade.tsx": ["duration-200", "duration-250", "duration-300", "duration-600", "ease-out"],

  // Not a motion's time: the spinner's wait before it shows, so that something quick shows none
  // (T1609, the owner's round).
  "kit/packages/components/src/spinner.tsx": ["enter-delay-300"],

  // The bar's overlay, on the now-playing motion (T344). The owner, 2026-12-21: "0.3s is the right
  // duration, with bounce 0.15 and 50% overlap".
  "kit/apps/shell-menubar/src/overlay.ts": ["bounce: 0.15"],
  "kit/apps/shell-menubar/src/barCenter.tsx": ["duration-200", "ease-out", "spring={…}", "spring={…}", "transition"],

  // The now-playing panel and its notch version, settled in T313, with the choices its entries offer.
  "kit/apps/prototypes/desktop/nowPlaying.ts": ["bounce: 0", "bounce: 0", "bounce: 0.15"],
  "kit/apps/prototypes/desktop/nowPlayingMover.tsx": [
    "duration-200", "duration-300", "duration-[400ms]",
    "ease-[cubic-bezier(0.22,0.61,0.36,1)]", "ease-[cubic-bezier(0.65,-0.001,0.35,1)]", "ease-[cubic-bezier(0.8,-0.001,0.2,1)]", "ease-[cubic-bezier(0.9,-0.001,0.1,1)]",
    "spring={…}", "transition",
  ],
  "kit/apps/prototypes/desktop/nowPlayingFade.tsx": [
    "duration-100", "duration-200", "duration-[120ms]", "duration-[140ms]", "duration-[180ms]",
    "ease-out", "ease-out", "ease-out", "ease-out", "ease-out",
    "transition", "transition", "transition", "transition", "transition",
  ],
  // The album art's flip, seen by the owner in the same round.
  "kit/apps/prototypes/desktop/nowPlayingArtwork.tsx": ["duration-150", "ease-in-out", "transition"],
  // Not a motion of its own: each bar takes as long as the time between two readings of the sound.
  "kit/apps/prototypes/desktop/nowPlayingLevel.tsx": ["spring={…}"],
  // The notch's title pill and the corners that go with it, in 0.15 s. They were written on
  // `spring-smooth`, which the `transition` beside it overrode until T614; the owner judged them as
  // they moved, so that is kept until they have seen the choice (T614).
  "kit/apps/prototypes/desktop/nowPlayingNotch.tsx": ["duration-200", "ease-out", "transition", "transition"],
  "kit/apps/prototypes/desktop/barFillet.tsx": ["transition"],

  // The notification column: T203's round puts it on Move and Appear, and its landing changes this line.
  "kit/apps/prototypes/desktop/desktop.tsx": ["spring={…}", "spring={…}"],
  // The liquid pill of T226, set aside for the now-playing motion (T344) and kept as a prototype.
  "kit/apps/prototypes/desktop/liquidOverlay.tsx": ["duration-100", "ease-out", "transition"],
  // The lock screen's leaving at sign-in and its coming back at a lock, as long as its page's knob
  // says (T232, T310): one spring, given to the screen, its clock and its interface, which move as
  // one. It plays only where no curve is chosen; the curves the owner settled are the entry's.
  "kit/apps/prototypes/lock-screen/lockScreen.tsx": ["spring={…}", "spring={…}", "spring={…}"],
  // "Signed in" under the field comes and goes with the person above it, whose CrossFade takes 300 ms;
  // the owner judged the two together (T310).
  "kit/apps/prototypes/lock-screen/secretField.tsx": ["duration-300", "ease-out"],
  // The window animations, a page of kinds and curves to choose from (T146, T183).
  "kit/apps/prototypes/windows/motion.ts": ["bounce: 0", "bounce: 0.1", "bounce: 0.15", "bounce: 0.3"],
};

const ONE_OFF = /^(transition(-.+)?|duration-.+|ease-.+|spring(-.+)?|(enter-)?delay-.+)$/;

function walk(node, fn, parent) {
  if (!node || typeof node.type !== "string") return;
  fn(node, parent);
  for (const k in node) {
    const v = node[k];
    if (Array.isArray(v)) for (const c of v) { if (c && typeof c.type === "string") walk(c, fn, node); }
    else if (v && typeof v.type === "string") walk(v, fn, node);
  }
}

const isTiwiTag = (t) => (t.type === "MemberExpression" ? t.object : t.type === "CallExpression" ? t.callee : undefined)?.name === "tiwi";
const nameOf = (key) => key.name ?? key.value;

/** Every one-off in a `.ts` or `.tsx` file, in order: a class as written, `spring={…}`, `bounce: 0.15`. */
function oneOffs(path, src) {
  const { program, errors } = parseSync(path, src, { lang: path.endsWith("x") ? "tsx" : "ts", sourceType: "module" });
  if (errors?.length) return [`parse: ${errors[0].message}`];
  const found = [];
  const classes = (n) => walk(n, (v, parent) => {
    if (parent?.type === "Property" && parent.key === v) return;
    const text = v.type === "TemplateElement" ? v.value.cooked : v.type === "Literal" && typeof v.value === "string" ? v.value : "";
    // The class after its variants (`dark:hover:duration-100`), whose arbitrary values may hold a colon.
    for (const c of text.split(/\s+/)) if (ONE_OFF.test(c.replace(/^(?:[a-z@*-][^:[\]]*(?:\[[^\]]*\])?:)+/, ""))) found.push(c);
  });
  walk(program, (n, parent) => {
    if (n.type === "TaggedTemplateExpression" && isTiwiTag(n.tag)) classes(n.quasi);
    if (n.type === "JSXAttribute" && n.name.name === "className") classes(n.value);
    if (n.type === "JSXAttribute" && n.name.name === "spring") found.push("spring={…}");
    if (n.type === "JSXAttribute" && n.name.name === "drag") walk(n.value, (p) => { if (p.type === "Property" && nameOf(p.key) === "spring") found.push("drag={{ spring }}"); });
    if (n.type === "Property" && nameOf(n.key) === "bounce" && typeof n.value.value === "number" && parent?.type === "ObjectExpression") found.push(`bounce: ${n.value.value}`);
  });
  return found;
}

/** Every one-off in a style sheet that is not one of the framework's two. */
const sheetOneOffs = (src) => src.replace(/\/\*[\s\S]*?\*\//g, "").match(/cubic-bezier\(|--ui-spring|(?<![\w-])(animation|transition)(-[\w-]+)?\s*:/g) ?? [];

test("the product moves on the standard motion", () => {
  const bad = [];
  const seen = new Set();
  let files = 0;
  for (const dir of ["kit", "apps"]) {
    for (const f of componentFiles(join(root, dir), [], [".ts", ".tsx", ".css"])) {
      const path = relative(root, join(kit, f));
      if (OUT_OF_SCOPE.some((r) => r.test(path)) || SHEETS.includes(path)) continue;
      files++;
      const src = readFileSync(join(root, path), "utf8");
      const found = (path.endsWith(".css") ? sheetOneOffs(src) : oneOffs(path, src)).sort();
      const kept = KEPT[path] ?? [];
      if (kept.length) seen.add(path);
      if (found.join("\n") !== [...kept].sort().join("\n")) bad.push(`${path}\n  holds:  ${found.join(", ") || "none"}\n  listed: ${kept.join(", ") || "none"}`);
    }
  }
  for (const path of Object.keys(KEPT)) if (!seen.has(path)) bad.push(`${path}\n  listed in KEPT, and not a file that is read`);
  // Both trees were read: a folder that moved would otherwise pass by being empty.
  assert.ok(files > 200, `${files} files read`);
  assert.deepEqual(bad, [], `curves or durations of their own (kit/docs/motion.md; use a purpose's class, or list the reason in KEPT):\n${bad.join("\n")}`);
});

// The rule itself, on small files.
const one = (classes) => `const A = tiwi.view\`\n${classes.split(" ").map((c) => `  ${c}\n`).join("")}\`;`;

test("a class that names a curve or a time is found, whatever is before it", () => {
  const classes = ["transition", "transition-colors", "duration-150", "duration-[120ms]", "ease-in-out", "ease-[cubic-bezier(0.8,0,0.2,1)]", "spring", "spring-snappy", "delay-100", "enter-delay-40", "dark:duration-100", "group-hover:ease-out", "data-[side=top]:spring-slow"];
  for (const c of classes) assert.deepEqual(oneOffs("a.tsx", one(`flex ${c} p-2`)), [c]);
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi(Row)`\n  flex\n  ${{ look: { on: `duration-100`, off: 'ease-in' } }}\n`;"), ["duration-100", "ease-in"]);
  assert.deepEqual(oneOffs("a.tsx", 'const a = <Icon className="duration-100" />;'), ["duration-100"]);
});

test("the set's classes, and words that only look like a curve, are not", () => {
  assert.deepEqual(oneOffs("a.tsx", one("motion-appear motion-move-out enter-scale exit-scale enter-slide-up bounce-always-y blur-fade")), []);
  // A variant's key, a value in the code, a comment and prose are not classes.
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi.view`\n  ${{ spring: { transition: `p-2` } }}\n`;"), []);
  assert.deepEqual(oneOffs("a.ts", 'const kind = "spring"; // duration-100\nconst title = "the spring launch";'), []);
});

test("a spring in numbers is found, in a prop and in an object", () => {
  assert.deepEqual(oneOffs("a.tsx", "const a = <Box spring={[0.3, 0]} />;"), ["spring={…}"]);
  assert.deepEqual(oneOffs("a.tsx", 'const a = <Box drag={{ axis: "x", spring: [0.5, 0.4] }} />;'), ["drag={{ spring }}"]);
  assert.deepEqual(oneOffs("a.tsx", 'const a = <Box drag={{ axis: "x" }} />;'), []);
  assert.deepEqual(oneOffs("a.ts", "export const GROW = { duration: 300, bounce: 0.15 };"), ["bounce: 0.15"]);
});

test("a style sheet's own curves are found", () => {
  assert.equal(sheetOneOffs("@utility pop { --ui-spring: 0.2 0.3; }").length, 1);
  assert.equal(sheetOneOffs(".a { transition: opacity 1s cubic-bezier(0, 0, 1, 1); animation-name: b; }").length, 3);
  assert.equal(sheetOneOffs("/* transition: 1s */ .a { color: red; --my-transition: 1; }").length, 0);
});
