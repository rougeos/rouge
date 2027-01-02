// The product moves on the standard motion (D229; kit/docs/motion.md): a component names a purpose
// (`motion-resize`), and what appears or leaves takes the standard entrance and exit by their names
// (`enter-standard` and `exit-standard`, each with `-blur`: T1596), never a curve, a duration or an
// entrance of its own. This reads the sources and names every one-off that is left; each is listed
// below with its reason, and a new one fails.
//
// What is a one-off, in the `.ts` and `.tsx` files of kit/ and of apps/, and in a `tiwi!` block of
// their `.rs` files:
//
// - a class, in a Tiwi template or a `className`, that names a curve or a time: `transition` and
//   `transition-*` (0.15 s of its own), `duration-*`, `ease-*`, `spring` and `spring-*`, `delay-*`,
//   `enter-delay-*`, whatever variant is before it;
// - a class that puts an entrance or an exit together by hand: any `enter-*` or `exit-*` but the
//   standard's names, and any `blur-fade` or `blur-trail`;
// - on one element, its variants included: a standard name without the blur beside one with it (the
//   blur is one value for the element, so both ways would blur), and a standard name beside a spring
//   or a time (the element's own spring would play it, not 0.25 s in and 0.2 s out);
// - a `spring` given as a prop, or in a `drag` prop: its numbers are the caller's;
// - a spring written in numbers: an object's `bounce: 0.15`;
// - in a style sheet other than the framework's own: `cubic-bezier(…)`, a `--ui-spring`, an
//   `animation` or a `transition`.
//
// Not seen: a motion computed frame by frame or timed by a timer without any of the above; what a
// component takes from the one it extends (`tiwi(Base)`), beside its own; and something that appears
// or leaves with no motion at all, which is right for some (D70). The framework's own numbers (design/theme.css, packages/style/utilities.css, crates/core/src/theme.rs)
// are where the set is written, so they are not judged here. No Rust app has a style yet: the Rust half
// is held by its cases below.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { parseSync } from "oxc-parser";
import { componentFiles, kit } from "./component-structure.mjs";

const root = join(kit, "..");

// Not the product: tests; the canvas's entries, which put curves beside each other to be compared;
// and the two demos, which show each thing the framework can draw, its springs among them.
const OUT_OF_SCOPE = [/\/tests?\//, /^kit\/crates\/[^/]+\/examples\//, /\.canvas\.tsx$/, /^kit\/apps\/canvas\/entries\//, /^kit\/apps\/(demo|web-demo)\//];
// The framework's own sheets: the tokens, the utilities, and Tailwind's stock theme under them.
const SHEETS = ["kit/design/theme.css", "kit/packages/style/utilities.css", "kit/crates/style-resolve/assets/tailwind-theme.css"];

// The blurs CrossFade and the animated number offer their caller.
const BLURS = ["blur-fade", "blur-fade-1", "blur-fade-12", "blur-fade-2", "blur-fade-3", "blur-fade-4", "blur-fade-6", "blur-fade-8", "blur-fade-none"];

// The one-offs that stay, each with its reason, and exactly what each file holds: another one in the
// same file fails, and so does one that is gone. A piece the owner settled in a round of its own
// keeps what was settled (D229: "places the owner has settled in their own rounds are left").
const KEPT = {
  // Quick Look opens and closes from three quarters, as its design round has it (T650).
  "kit/packages/components/src/quickLook.tsx": ["enter-scale-75", "exit-scale-85"],
  // The one exception of the set itself. The owner, 2026-12-23: "Don't update the current switch
  // animation, I like it as-is." (T147, D229)
  "kit/packages/components/src/switch.tsx": ["duration-250", "duration-250", "ease-out", "ease-overshoot", "transition", "transition"],
  // The number's roll, settled in T283. On Resize the leaving digit is seen for too small a part of
  // the roll (test/animated_number.py, exit-visible).
  // Its digits come and go on the roll, with a blur its caller may choose (T283).
  "kit/packages/components/src/animatedNumber.tsx": [
    "enter-roll-down", "enter-roll-up", "exit-children-roll-down", "exit-children-roll-up", "spring-settle", "spring-settle",
    ...BLURS, ...BLURS, "blur-fade-text", "blur-fade-text", "blur-trail-3", "blur-trail-3",
  ],
  // The fade's time, a prop of the control, settled with its queue in T342; its box is on Resize.
  // 600 ms is for a whole screen's background, as the lock screen's was settled in T310.
  // It leaves in 0.25 s, as long as it takes to come, where the standard's exit is 0.2 s (T1596): the
  // two layers cross, and a shorter exit takes the more opaque of them under half (to 0.44 by
  // calculation, against 0.50), below what test/cross_fade.py asks (D214). It fades in place, with no
  // change of size, so it does not take the standard's names.
  "kit/packages/components/src/crossFade.tsx": ["duration-200", "duration-250", "duration-300", "duration-600", "ease-out", "enter-fade", "exit-fade", ...BLURS, "blur-trail-3"],

  // Not a motion's time: the spinner's wait before it shows, so that something quick shows none
  // (T1609, the owner's round).
  "kit/packages/components/src/spinner.tsx": ["enter-delay-300"],

  // Not a motion's time: a new tab's name waits until the tab has grown enough to hold it, and then
  // takes the usual fade (T2814).
  "kit/packages/components/src/tabs.tsx": ["enter-delay-200", "enter-fade"],

  // The bar's overlay, on the now-playing motion (T344). The owner, 2026-12-21: "0.3s is the right
  // duration, with bounce 0.15 and 50% overlap".
  "desktop/apps/shell-menubar/src/overlay.ts": ["bounce: 0.15"],
  "desktop/apps/shell-menubar/src/overlayPill.tsx": ["duration-200", "ease-out", "spring={…}", "spring={…}", "transition"],

  // The bar's now playing (T555): the prototype's motion (T313, below) as the owner settled it
  // again on the real bar. The owner, 2026-12-27, of its last round: "Yes. Good."
  "desktop/apps/shell-menubar/src/barFillet.tsx": ["spring-smooth", "transition"],
  "desktop/apps/shell-menubar/src/nowPlaying.ts": ["bounce: 0.15"],
  // The flip, of the gradient and of the song's own picture (T677).
  "desktop/apps/shell-menubar/src/nowPlayingArtwork.tsx": ["duration-150", "duration-150", "ease-in-out", "ease-in-out", "transition", "transition"],
  "desktop/apps/shell-menubar/src/nowPlayingExpanded.tsx": ["duration-200", "ease-out", "spring={…}", "spring={…}", "transition"],
  "desktop/apps/shell-menubar/src/nowPlayingItem.tsx": ["blur-fade", "duration-200", "ease-out", "enter-fade", "exit-fade", "spring={…}", "transition"],
  "desktop/apps/shell-menubar/src/nowPlayingNewSong.tsx": ["blur-fade", "duration-200", "ease-out", "enter-fade", "exit-fade", "spring-smooth", "spring-smooth", "transition", "transition"],

  // The now-playing panel and its notch version, settled in T313, with the choices its entries offer.
  // A wallpaper that changes: the new picture fades in whole over the old, which stays under it, on
  // State's curve, as the lock screen's blur fades (owner, 2026-12-31, T372). The standard entrance
  // also grows, which a picture that fills its frame must not.
  "kit/apps/prototypes/settings/fadingWallpaper.tsx": ["enter-fade"],
  "apps/settings/src/fadingWallpaper.tsx": ["enter-fade"],
  "kit/apps/prototypes/desktop/nowPlaying.ts": ["bounce: 0", "bounce: 0", "bounce: 0.15"],
  "kit/apps/prototypes/desktop/nowPlayingMover.tsx": [
    "duration-150",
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
  // Its content fades with a blur and does not change size, as the owner saw it (T313).
  "kit/apps/prototypes/desktop/nowPlayingNotch.tsx": ["duration-200", "ease-out", "transition", "transition", "enter-fade", "exit-fade", "blur-fade"],
  "kit/apps/prototypes/desktop/barFillet.tsx": ["transition"],
  // The bar's now playing item fades with a blur, on the standard's times, and does not change size:
  // the 4% would be new to the owner, whose round on the item is open (T338).
  "kit/apps/prototypes/desktop/nowPlayingIndicator.tsx": ["enter-fade", "exit-fade", "blur-fade"],

  // The notification column's content, behind the column's edge; the motions are the set's. The
  // owner, 2026-12-23: "Let's move the delay to 40ms." (T203)
  "kit/apps/prototypes/desktop/desktop.tsx": ["enter-delay-40"],
  // The same wait in the product: the Control Center's content, behind the desktop's edge, which
  // the compositor moves (T1732; design/notifications.md, section 15).
  "desktop/apps/shell-controls/src/columnPlace.tsx": ["enter-delay-40"],
  // The liquid pill of T226, set aside for the now-playing motion (T344) and kept as a prototype.
  "kit/apps/prototypes/desktop/liquidOverlay.tsx": ["duration-100", "ease-out", "transition"],
  // The lock screen's leaving at sign-in and its coming back at a lock, as long as its page's knob
  // says (T232, T310): one spring, given to the screen, its clock, its interface and the desktop
  // behind, which move as one. It plays only where no curve is chosen; the curve the owner settled is
  // the package's (SIGN_IN). The date is an element of its own beside the time, with the
  // same spring (T2220).
  "kit/packages/lock-look/src/leavingScreen.tsx": ["spring={…}", "spring={…}", "spring={…}", "spring={…}"],
  "kit/packages/lock-look/src/desktopTransition.tsx": ["spring={…}"],
  // "Signed in" under the field comes and goes with the person above it, whose CrossFade takes 300 ms;
  // the owner judged the two together (T310). As it does, the note fades with a blur, at its size.
  "kit/packages/lock-look/src/lockPrompt.tsx": ["duration-300", "ease-out", "enter-fade", "exit-fade", "blur-fade"],
  // A minimized window's picture in the dock's prototype, which comes as the window reaches its place
  // (T780). The owner, 2026-12-26: "Minimizing works great." Its motion has a round of its own (T1941).
  "kit/apps/prototypes/dock/windowMiniature.tsx": ["enter-delay-250", "enter-scale"],
  // The time and the date as somebody sees the locked screen again: a fade where they are, in the 300 ms
  // that the gold's scene brings them in (T2220; design/lock-screen.md, section 4).
  "desktop/apps/lock/src/lockScreen.tsx": ["duration-300", "enter-fade"],
  // The window animations, a page of kinds and curves to choose from (T146, T183).
  "kit/apps/prototypes/windows/motion.ts": ["bounce: 0", "bounce: 0.1", "bounce: 0.15", "bounce: 0.3"],
};

const ONE_OFF = /^(transition(-.+)?|duration-.+|ease-.+|spring(-.+)?|(enter-)?delay-.+)$/;
const STANDARD = /^(enter|exit)-standard(-blur)?$/;
const BY_HAND = /^((enter|exit)-(?!delay-).+|blur-(fade|trail)(-.+)?)$/;
// What gives an element a spring or a time of its own.
const TIMED = /^(motion-.+|transition(-.+)?|duration-.+|ease-.+|spring(-.+)?)$/;

/** The class after its variants (`dark:hover:duration-100`), whose arbitrary values may hold a colon. */
const bare = (c) => c.replace(/^(?:[a-z@*-][^:[\]]*(?:\[[^\]]*\])?:)+/, "");
const split = (text) => text.split(/\s+/).filter(Boolean);

/** The one-offs of one element. `parts`: its class lists, each with the variant group it is of
 *  (none for the base). Two lists of one group are never on the element together. */
function judged(parts) {
  const found = parts.flatMap((p) => p.classes.filter((c) => ONE_OFF.test(bare(c)) || (BY_HAND.test(bare(c)) && !STANDARD.test(bare(c)))));
  const beside = new Set();
  parts.forEach((p, i) => parts.slice(i).forEach((q, j) => {
    if (j > 0 && p.group !== undefined && p.group === q.group) return;
    for (const [a, b] of p.classes.flatMap((a) => q.classes.flatMap((b) => [[a, b], [b, a]]))) {
      const [x, y] = [bare(a), bare(b)];
      if (!STANDARD.test(x)) continue;
      if (TIMED.test(y)) beside.add(`${a} beside ${b}`);
      if (STANDARD.test(y) && x.endsWith("-blur") && !y.endsWith("-blur")) beside.add(`${a} beside ${b}`);
    }
  }));
  return [...found, ...beside];
}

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

/** Every one-off in a `.ts` or `.tsx` file, in order: a class as written, `spring={…}`, `bounce: 0.15`,
 *  and `exit-standard beside motion-resize` for two that do not go together. */
function oneOffs(path, src) {
  const { program, errors } = parseSync(path, src, { lang: path.endsWith("x") ? "tsx" : "ts", sourceType: "module" });
  if (errors?.length) return [`parse: ${errors[0].message}`];
  const found = [];
  // An element's class lists. In a Tiwi template a variant group is a property of the object put in it.
  const lists = (n) => {
    const parts = [];
    const read = (from, group) => walk(from, (v, parent) => {
      if (parent?.type === "Property" && parent.key === v) return;
      const text = v.type === "TemplateElement" ? v.value.cooked : v.type === "Literal" && typeof v.value === "string" ? v.value : "";
      if (split(text).length) parts.push({ group, classes: split(text) });
    });
    if (n.type !== "TemplateLiteral") read(n);
    else {
      for (const q of n.quasis) read(q);
      for (const e of n.expressions) {
        if (e.type === "ObjectExpression") e.properties.forEach((p) => read(p.value ?? p, nameOf(p.key ?? {}) ?? p));
        else read(e);
      }
    }
    return parts;
  };
  walk(program, (n, parent) => {
    if (n.type === "TaggedTemplateExpression" && isTiwiTag(n.tag)) found.push(...judged(lists(n.quasi)));
    if (n.type === "JSXAttribute" && n.name.name === "className" && n.value) found.push(...judged(lists(n.value)));
    if (n.type === "JSXAttribute" && n.name.name === "spring") found.push("spring={…}");
    if (n.type === "JSXAttribute" && n.name.name === "drag") walk(n.value, (p) => { if (p.type === "Property" && nameOf(p.key) === "spring") found.push("drag={{ spring }}"); });
    if (n.type === "Property" && nameOf(n.key) === "bounce" && typeof n.value.value === "number" && parent?.type === "ObjectExpression") found.push(`bounce: ${n.value.value}`);
  });
  return found;
}

/** Every one-off in the `tiwi!` blocks of a `.rs` file. A component is `Name = base "classes"`, then
 *  its variants in braces: `flag: "classes"` or `group: { value: "classes" }`. */
function rustOneOffs(src) {
  const found = [];
  // Without the comments, the raw strings and the characters ('"' would open a string); a string is
  // kept whole, as a `//` in it is not a comment.
  const code = src.replace(/\br(#*)"[\s\S]*?"\1|"(?:[^"\\]|\\[\s\S])*"|'(?:[^'\\\n]|\\.)'|\/\/.*|\/\*[\s\S]*?\*\//g, (m) => (m[0] === '"' ? m : ""));
  for (const block of code.matchAll(/\btiwi!\s*[{([]/g)) {
    let depth = 1;
    let group;
    let parts = [];
    for (const [t] of code.slice(block.index + block[0].length).matchAll(/"(?:[^"\\]|\\[\s\S])*"|[{}()[\]=]|\w+(?=\s*:(?!:))/g)) {
      if ("{([".includes(t)) depth++;
      else if ("})]".includes(t)) { if (--depth === 0) break; }
      else if (t === "=" && depth === 1) { found.push(...judged(parts)); parts = []; }
      else if (t[0] === '"') parts.push({ group: depth === 1 ? undefined : group, classes: split(t.slice(1, -1)) });
      else if (depth === 2) group = t;
    }
    found.push(...judged(parts));
  }
  return found;
}

/** Every one-off in a style sheet that is not one of the framework's two. */
const sheetOneOffs = (src) => src.replace(/\/\*[\s\S]*?\*\//g, "").match(/cubic-bezier\(|--ui-spring|(?<![\w-])(animation|transition)(-[\w-]+)?\s*:/g) ?? [];

test("the product moves on the standard motion", () => {
  const bad = [];
  const seen = new Set();
  let files = 0;
  for (const dir of ["kit", "apps"]) {
    for (const f of componentFiles(join(root, dir), [], [".ts", ".tsx", ".css", ".rs"])) {
      const path = relative(root, join(kit, f));
      if (OUT_OF_SCOPE.some((r) => r.test(path)) || SHEETS.includes(path)) continue;
      files++;
      const src = readFileSync(join(root, path), "utf8");
      const found = (path.endsWith(".css") ? sheetOneOffs(src) : path.endsWith(".rs") ? rustOneOffs(src) : oneOffs(path, src)).sort();
      const kept = KEPT[path] ?? [];
      if (kept.length) seen.add(path);
      if (found.join("\n") !== [...kept].sort().join("\n")) bad.push(`${path}\n  holds:  ${found.join(", ") || "none"}\n  listed: ${kept.join(", ") || "none"}`);
    }
  }
  for (const path of Object.keys(KEPT)) if (!seen.has(path)) bad.push(`${path}\n  listed in KEPT, and not a file that is read`);
  // Both trees were read: a folder that moved would otherwise pass by being empty.
  assert.ok(files > 200, `${files} files read`);
  assert.deepEqual(bad, [], `curves, durations or entrances of their own (kit/docs/motion.md; use a purpose's class, or the standard entrance and exit by name, or list the reason in KEPT):\n${bad.join("\n")}`);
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
  assert.deepEqual(oneOffs("a.tsx", one("motion-appear motion-move-out bounce-always-y blur-sm backdrop-blur-lg")), []);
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

test("an entrance or an exit put together by hand is found, and the standard's names are not", () => {
  for (const c of ["enter-scale", "exit-scale", "enter-fade", "exit-fade", "enter-scale-94", "enter-slide-up", "exit-children-roll-up", "blur-fade", "blur-fade-8", "blur-trail-3", "open:enter-scale"]) {
    assert.deepEqual(oneOffs("a.tsx", one(`flex ${c} p-2`)), [c]);
  }
  assert.deepEqual(oneOffs("a.tsx", one("enter-standard exit-standard")), []);
  assert.deepEqual(oneOffs("a.tsx", one("enter-standard-blur exit-standard-blur")), []);
  // As the notices have it: there from the start it only leaves, later it does both.
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi(Column)`\n  gap-2\n  ${{ motion: { leaves: `exit-standard-blur`, both: `enter-standard-blur exit-standard-blur` } }}\n`;"), []);
  assert.deepEqual(oneOffs("a.tsx", 'const a = <Card className="exit-scale" />;'), ["exit-scale"]);
});

test("a blurred name beside a plain one is found, unless the two are never together", () => {
  const mixed = ["exit-standard-blur beside enter-standard"];
  assert.deepEqual(oneOffs("a.tsx", one("enter-standard exit-standard-blur")), mixed);
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi.view`\n  exit-standard-blur\n  ${{ comes: `enter-standard` }}\n`;"), mixed);
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi.view`${{ comes: `enter-standard`, goes: `exit-standard-blur` }}`;"), mixed);
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi.view`${{ look: { plain: `enter-standard exit-standard`, blur: `enter-standard-blur exit-standard-blur` } }}`;"), []);
});

test("a standard name beside a spring or a time is found", () => {
  assert.deepEqual(oneOffs("a.tsx", one("motion-resize exit-standard")), ["exit-standard beside motion-resize"]);
  assert.deepEqual(oneOffs("a.tsx", "const A = tiwi.view`\n  enter-standard-blur\n  ${{ moves: `motion-resize` }}\n`;"), ["enter-standard-blur beside motion-resize"]);
  assert.deepEqual(oneOffs("a.tsx", one("enter-standard duration-300")), ["duration-300", "enter-standard beside duration-300"]);
  // The wait before an entrance is no time of the entrance itself; it is a one-off of its own.
  assert.deepEqual(oneOffs("a.tsx", one("enter-standard enter-delay-40")), ["enter-delay-40"]);
});

test("the same holds in Rust's tiwi!", () => {
  const rust = (body) => rustOneOffs(`use kit_macros::tiwi;\nconst Q: char = '"';\nconst R: &str = r#"a "quote"#;\n// "enter-scale" in prose\ntiwi! {\n${body}\n}\nconst B: &str = "exit-scale";`);
  assert.deepEqual(rust('  A = view "p-2 enter-scale exit-scale blur-fade"'), ["enter-scale", "exit-scale", "blur-fade"]);
  assert.deepEqual(rust('  A = view "p-2 duration-100"'), ["duration-100"]);
  assert.deepEqual(rust('  A = view "enter-standard" { goes: "exit-standard-blur" }'), ["exit-standard-blur beside enter-standard"]);
  assert.deepEqual(rust('  A = view "exit-standard" { moves: { no: "", yes: "motion-resize" } }'), ["exit-standard beside motion-resize"]);
  // Two components, and two values of one group, are never one element.
  assert.deepEqual(rust('  A = view "motion-resize"\n  // the notice\n  pub B = A "exit-standard" {\n    look: { plain: "enter-standard", none: "" },\n    defaults: { look: plain },\n  }\n  C = view "enter-standard-blur"'), []);
  assert.deepEqual(rust('  A = view "p-2" { look: { plain: "enter-standard exit-standard", blur: "enter-standard-blur exit-standard-blur" } }'), []);
});
