// The class resolver: Tailwind classes to our style properties, and its diagnostics.
//   npm test
import { test, before } from "node:test";
import assert from "node:assert/strict";
import { bounceForOvershoot, createResolver, evalNum, len, parseColor, splitVariants, springForEase, timedEase } from "../src/resolve.mjs";

let r, design;
before(async () => {
  r = await createResolver({ cssFile: new URL("./fixture.css", import.meta.url).pathname });
  design = await createResolver(); // the default: Tailwind, our utilities and kit/design/theme.css
});
const resolve = (s) => r.resolveClasses(s.split(" "));
const levels = (issues) => issues.map((i) => `${i.level} ${i.cls}`);
const errorsOf = (s) => resolve(s).issues.map((i) => i.cls);

test("layout, spacing, type and colour", () => {
  const { style, issues } = resolve("flex items-center gap-2.5 px-4 py-2 rounded-lg text-sm font-semibold bg-red-500/50");
  assert.deepEqual(issues, []);
  assert.equal(style.dir, "row");
  assert.equal(style.items, "center");
  assert.equal(style.gap, 10);
  assert.deepEqual([style.pl, style.pr, style.pt, style.pb], [16, 16, 8, 8]);
  assert.equal(style.radius, 8);
  assert.equal(style.size, 14);
  assert.equal(style.weight, 600);
  assert.match(style.fill, /^#[0-9a-f]{6}80$/, "an opacity modifier halves alpha");
});

test("tokens with light and dark values stay pairs", () => {
  const { style } = resolve("bg-surface text-ink");
  assert.deepEqual(style.fill, { l: "#ffffffff", d: "#23242bff" });
  assert.deepEqual(style.color, { l: "#1c1d22ff", d: "#f2f3f5ff" });
});

test("variants nest in Tailwind's order: dark, breakpoints, component states, interaction", () => {
  const { style, issues } = resolve("dark:hover:bg-black hover:bg-raised active:scale-95 focus:ring-2 ring-accent disabled:opacity-40 md:flex-row dark:checked:bg-black");
  assert.deepEqual(issues, []);
  assert.equal(style.dark.hover.fill, "#000000ff");
  assert.ok(style.hover.fill.l);
  assert.equal(style.press.scale, 0.95);
  assert.equal(style.focus.ring[0], 2);
  assert.equal(style.disabled.opacity, 0.4);
  assert.equal(style.md.dir, "row");
  assert.equal(style.dark.checked.fill, "#000000ff");
});

test("focus-visible is its own state; focus-within is an error", () => {
  const { style, issues } = resolve("focus-visible:ring-2 ring-accent");
  assert.deepEqual(issues, []);
  assert.equal(style.focus, undefined);
  assert.equal(style.focus_visible.ring[0], 2);
  assert.equal(style.focus_visible.ring[2], "#6b5cf2ff", "the ring takes its colour from the base classes");
  assert.deepEqual(errorsOf("focus-within:bg-black"), ["focus-within:bg-black"]);
});

test("adjacent-active is a neighbour group's press: fill and border only; peer-* stays an error", () => {
  const { style, issues } = resolve("bg-black adjacent-active:bg-transparent dark:adjacent-active:border-white");
  assert.deepEqual(issues, []);
  assert.equal(style.fill, "#000000ff");
  assert.equal(style.adjacent_press.fill, "#00000000");
  assert.equal(style.dark.adjacent_press.bc, "#ffffffff");
  assert.equal(style.group_press, undefined);
  assert.deepEqual(errorsOf("adjacent-active:text-white"), ["adjacent-active:text-white"]);
  const peer = resolve("peer-active:bg-black").issues;
  assert.match(peer.map((i) => i.message ?? String(i)).join(" "), /adjacent-active:/);
});

test("component states", () => {
  const { style, issues } = resolve("open:bg-black checked:bg-black selected:bg-black highlighted:bg-black invalid:bg-black aria-expanded:opacity-50");
  assert.deepEqual(issues, []);
  for (const s of ["open", "checked", "selected", "highlighted", "invalid"]) assert.equal(style[s].fill, "#000000ff", s);
  assert.equal(style.open.opacity, 0.5);
});

test("an interaction state carries only what is painted without a rebuild", () => {
  const { style, issues } = resolve("hover:px-4");
  assert.equal(style.hover?.pl, undefined);
  assert.ok(issues.length >= 1 && issues.every((i) => i.level === "error" && i.cls === "hover:px-4"));
  assert.match(issues[0].message, /cannot change on hover/);
});

test("the standard motion: each purpose's class is its token's spring, with no bounce (D229)", async () => {
  const { readFileSync } = await import("node:fs");
  const css = readFileSync(new URL("../../../design/theme.css", import.meta.url), "utf8");
  const tokens = [...css.matchAll(/--motion-(appear|move|resize|state|follow|dismiss)(-out)?:\s*(\d+)ms;/g)];
  assert.deepEqual(tokens.map((m) => `${m[1]}${m[2] ?? ""}`), [
    "appear", "appear-out", "move", "move-out", "resize", "state", "follow", "dismiss", "dismiss-out",
  ]);
  for (const [, purpose, out = "", ms] of tokens) {
    const { style, issues } = design.resolveClasses([`motion-${purpose}${out}`]);
    assert.deepEqual(issues, [], `motion-${purpose}${out}`);
    // Move alone says that it is travel, which Reduce Motion fades (T1724).
    const travel = purpose === "move" ? { travel: true } : {};
    assert.deepEqual(style.motion, { d: Number(ms) / 1000, b: 0, ...travel }, `motion-${purpose}${out}`);
  }
  // The values the owner chose (set A, 2026-12-23), in seconds: in, and out where it differs.
  const value = (name) => Number(tokens.find((m) => `${m[1]}${m[2] ?? ""}` === name)[3]) / 1000;
  assert.deepEqual(
    ["appear", "appear-out", "move", "move-out", "resize", "state", "follow", "dismiss", "dismiss-out"].map(value),
    [0.25, 0.2, 0.4, 0.3, 0.3, 0.2, 0.3, 0.4, 0.25],
  );
  // The switch keeps its own motion: the owner, 2026-12-23: "Don't update the current switch animation".
  assert.match(css, /--motion-toggle: 250ms;/);
  assert.match(css, /--ease-overshoot: cubic-bezier\(0\.34, 1\.4, 0\.64, 1\);/);
});

test("motion: transitions become springs, our utilities map", () => {
  assert.deepEqual(resolve("transition duration-300").style.motion, { d: 0.3, b: 0 });
  assert.deepEqual(resolve("transition-all ease-out").style.motion, { d: 0.15, b: 0 });
  assert.deepEqual(resolve("transition-none").style.motion, { d: 0, b: 0 });
  assert.deepEqual(resolve("spring-bouncy").style.motion, { d: 0.55, b: 0.45 });
  assert.equal(resolve("enter-slide-up exit-fade").style.enter, "slide-up");
  assert.deepEqual(
    (({ enter, exit, child_exit }) => ({ enter, exit, child_exit }))(resolve("enter-roll-up exit-roll-down exit-children-roll-up").style),
    { enter: "roll-up", exit: "roll-down", child_exit: "roll-up" },
  );
  assert.equal(resolve("enter-fade blur-fade").style.blur_fade, "auto");
  assert.equal(resolve("enter-blur blur-fade-none").style.blur_fade, "none");
  assert.equal(resolve("enter-roll-up blur-fade-6").style.blur_fade, 6);
  assert.equal(resolve("enter-roll-up blur-fade-text").style.blur_fade, "text");
  assert.equal(resolve("exit-fade blur-fade blur-trail-3").style.blur_trail, 3);
  assert.equal(resolve("exit-fade blur-fade").style.blur_trail, undefined);
  assert.deepEqual(resolve("loop-drift").style.loop, { k: "slide", p: 4, to: [1.2, 0.25] });
  assert.deepEqual(resolve("loop-pulse").style.loop, { k: "pulse", p: 2 });
  assert.deepEqual(resolve("loop-turn").style.loop, { k: "turn", p: 0.96 });
  assert.deepEqual(resolve("animate-spin").style.loop, { k: "spin", p: 1 });
  assert.equal(resolve("hover-group").style.group, true);
  assert.equal(resolve("group").style.group, true);
});

test("the standard entrance and exit, without a blur and with one (D229, T1596)", () => {
  // No spring among them: the times are the core's own, 0.25 s in and 0.2 s out
  // (crates/core/tests/motion.rs, the_defaults_are_the_standard_motion).
  assert.deepEqual(resolve("enter-standard exit-standard"), { style: { enter: "scale", exit: "scale" }, issues: [] });
  assert.deepEqual(resolve("enter-standard-blur exit-standard-blur"), { style: { enter: "scale", exit: "scale", blur_fade: "auto" }, issues: [] });
  assert.deepEqual(resolve("enter-standard"), { style: { enter: "scale" }, issues: [] });
  assert.deepEqual(resolve("exit-standard-blur"), { style: { exit: "scale", blur_fade: "auto" }, issues: [] });
  assert.deepEqual(resolve("enter-standard-blur enter-delay-40"), { style: { enter: "scale", blur_fade: "auto", enter_delay: 0.04 }, issues: [] });
  for (const c of ["enter-standard-95", "exit-standard-blur-8", "-enter-standard"]) assert.deepEqual(errorsOf(c), [c]);
});

test("an entrance's delay is a time, in milliseconds or in brackets (T744)", () => {
  assert.deepEqual(resolve("motion-appear enter-scale enter-delay-40"), { style: { motion: { d: 0.25, b: 0 }, enter: "scale", enter_delay: 0.04 }, issues: [] });
  assert.equal(resolve("enter-delay-[40ms]").style.enter_delay, 0.04);
  assert.equal(resolve("enter-delay-[0.04s]").style.enter_delay, 0.04);
  assert.equal(resolve("enter-delay-40 enter-delay-0").style.enter_delay, 0, "the later one wins, and 0 is none");
  assert.equal(resolve("exit-delay-100").style.exit_delay, 0.1);
  for (const c of ["enter-delay", "enter-delay-1.5", "-enter-delay-40", "enter-delay-[-40ms]", "enter-delay-[40]", "enter-delay-[soon]", "exit-delay", "exit-delay-1.5"]) {
    assert.deepEqual(errorsOf(c), [c]);
  }
});

test("a curve that leaves 0..1 plays exactly, not as a spring (defect 3, T147)", () => {
  assert.deepEqual(resolve("transition ease-[cubic-bezier(0.34,1.4,0.64,1)]").style.motion, { d: 0.15, e: [0.34, 1.4, 0.64, 1] });
  // The design's token, as the switch's thumb writes it.
  assert.deepEqual(design.resolveClasses(["transition", "duration-250", "ease-overshoot"]).style.motion, { d: 0.25, e: [0.34, 1.4, 0.64, 1] });
  // A dip below the start is drawn exactly too, where no spring could draw it.
  assert.deepEqual(resolve("transition ease-[cubic-bezier(0.6,-0.28,0.735,0.045)]").style.motion, { d: 0.15, e: [0.6, -0.28, 0.735, 0.045] });
  // A curve inside 0..1 is still a spring, and a spring with bounce comes from its own class.
  assert.deepEqual(resolve("transition duration-250 ease-out").style.motion, { d: 0.25, b: 0 });
  assert.equal(timedEase("cubic-bezier(0, 0, 0.2, 1)"), null);
  assert.equal(timedEase("linear"), null);
  assert.equal(bounceForOvershoot(0), 0);
  assert.ok(bounceForOvershoot(0.1) > bounceForOvershoot(0.01));
  assert.ok(springForEase("cubic-bezier(0.4, 0, 1, 1)").no, "ease-in ends at speed");
  assert.ok(springForEase("linear").no);
});

test("curves and motion we cannot draw are errors", () => {
  assert.deepEqual(errorsOf("transition ease-in"), ["ease-in"]);
  assert.deepEqual(errorsOf("ease-linear transition"), ["ease-linear"]);
  assert.deepEqual(errorsOf("transition-colors"), ["transition-colors"]);
  assert.deepEqual(errorsOf("transition-opacity"), ["transition-opacity"]);
  assert.deepEqual(errorsOf("delay-100"), ["delay-100"]);
  assert.deepEqual(errorsOf("animate-pulse"), ["animate-pulse"]);
});

test("window-relative lengths stay window-relative (defect 1)", () => {
  assert.deepEqual(resolve("w-screen h-screen").style, { w: { vw: 1 }, h: { vh: 1 } });
  assert.deepEqual(resolve("max-w-[calc(100vw-2rem)]").style.max_w, { vw: 1, pt: -32 });
  assert.deepEqual(resolve("max-h-[50dvh]").style.max_h, { vh: 0.5 });
  assert.deepEqual(len("100vw"), { vw: 1 });
  assert.equal(len("calc(100% - 4px)"), null, "a share of the parent plus points has no equivalent");
});

test("insets keep every edge (defect 2), unset values are explicit", () => {
  assert.deepEqual(resolve("absolute inset-x-0 bottom-0").style.abs, [0, null, 0, 0]);
  assert.deepEqual(resolve("absolute inset-0").style.abs, [0, 0, 0, 0]);
  assert.deepEqual(resolve("absolute left-4 top-2").style.abs, [16, 8]);
  assert.deepEqual(resolve("absolute right-2 top-1/2").style.abs, [null, "50%", 8, null]);
  assert.deepEqual(resolve("absolute md:static").style, { abs: [null, null], md: { abs: false } });
  assert.deepEqual(resolve("absolute left-2 md:left-4").style.md.abs, [16, null]);
  assert.deepEqual(resolve("h-10 md:h-auto max-w-none").style, { h: 40, max_w: "auto", md: { h: "auto" } });
  assert.deepEqual(resolve("flex-auto").style, { grow: 1, shrink: 1, basisAuto: true });
  assert.deepEqual(resolve("flex-auto md:flex-1").style, { grow: 1, shrink: 1, basisAuto: true, md: { grow: 1, shrink: 1, basisAuto: false } });
  assert.deepEqual(resolve("hidden md:flex").style, { hidden: true, md: { dir: "row", hidden: false } });
  assert.deepEqual(errorsOf("left-2"), ["left-2"], "insets without absolute");
  // Inline-start and inline-end are left and right while text runs left to right (D75).
  assert.deepEqual(resolve("absolute inset-s-2 top-0").style.abs, [8, 0]);
  assert.deepEqual(resolve("absolute inset-e-1 top-0").style.abs, [null, 0, 4, null]);
});

test("shadows keep every part, inset ones included (defect 4)", () => {
  const sh = resolve("shadow-lg").style.shadow;
  assert.equal(sh.length, 2);
  assert.deepEqual(resolve("shadow-[0_24px_80px_rgb(0_0_0/0.32),0_8px_24px_rgb(0_0_0/0.18)]").style.shadow, [
    [0, 24, 80, 0, "#00000052"],
    [0, 8, 24, 0, "#0000002e"],
  ]);
  assert.deepEqual(resolve("inset-shadow-sm").style.shadow, [[0, 2, 4, 0, "#0000000d", true]]);
  // The colour is resolved with the base classes (a shared variable).
  assert.deepEqual(resolve("shadow-sm shadow-black/20").style.shadow.map((s) => s[4]), ["#00000033", "#00000033"]);
  // A ring in a state does not repeat the base's shadows into it.
  const s = resolve("shadow-sm focus:ring-2 ring-accent").style;
  assert.equal(s.shadow.length, 2);
  assert.equal(s.focus.shadow, undefined);
  assert.deepEqual(s.focus.ring, [2, 0, "#6b5cf2ff"]);
  assert.deepEqual(errorsOf("ring-2"), ["ring-2"], "a ring in currentColor");
});

const RED = "#fb2c36ff", BLUE = "#2b7fffff", GREEN = "#00c950ff";

test("a ring's color in a variant colors the ring of another, at its width (T679)", () => {
  // Refused before with no word: the dark color was dropped, and the ring stayed red in dark.
  assert.deepEqual(resolve("ring-2 ring-red-500 dark:ring-blue-500"), { style: { ring: [2, 0, RED], dark: { ring: [2, 0, BLUE] } }, issues: [] });
  // The width where a state draws it, the color where the appearance gives it.
  assert.deepEqual(resolve("focus-visible:ring-2 ring-red-500 dark:ring-blue-500"), {
    style: { focus_visible: { ring: [2, 0, RED] }, dark: { focus_visible: { ring: [2, 0, BLUE] } } }, issues: [],
  });
  assert.deepEqual(resolve("ring-2 ring-red-500 dark:ring-blue-500 focus:ring-4").style.dark, { ring: [2, 0, BLUE], focus: { ring: [4, 0, BLUE] } });
  assert.deepEqual(resolve("ring-red-500 dark:ring-blue-500 dark:focus:ring-2").style, { dark: { focus: { ring: [2, 0, BLUE] } } });
  assert.deepEqual(resolve("ring-2 ring-red-500 dark:ring-inset").style.dark, { ring: [2, -2, RED] });
  // No ring where one was.
  assert.deepEqual(resolve("ring-2 ring-red-500 dark:ring-0").style.dark, { ring: [0, 0, "#00000000"] });
  // A whole ring under the variant says nothing more than it did.
  assert.deepEqual(resolve("ring-2 ring-red-500 dark:ring-1 dark:ring-blue-500").style, { ring: [2, 0, RED], dark: { ring: [1, 0, BLUE] } });
});

test("a ring's color with no ring to color is an error that says why (T679)", () => {
  const why = (s) => resolve(s).issues.map((i) => `${i.cls}: ${i.message}`);
  // Painted without a rebuild, a hovered element cannot change its ring.
  assert.match(why("ring-2 ring-red-500 hover:ring-blue-500").join(), /^hover:ring-blue-500: "ring" cannot change on hover/);
  // Two interaction states at once are not a part of a style: the ring they would make together is refused.
  assert.match(why("ring-red-500 focus:ring-2 focus-visible:ring-blue-500").join(), /^focus-visible:ring-blue-500: .*focus_visible and focus at once/);
  assert.deepEqual(why("focus:ring-2 focus:ring-red-500 focus-visible:ring-1 focus-visible:ring-blue-500"), [], "each whole: nothing is made of both");
});

test("two component states written together are one part, whatever the order (T971)", () => {
  const both = { selected: { open: { fill: "#000000ff" } } };
  for (const s of ["open:selected:bg-black", "selected:open:bg-black"]) assert.deepEqual(resolve(s), { style: both, issues: [] });
  assert.deepEqual(resolve("dark:open:selected:bg-black").style, { dark: both });
  // Written before or after the single states, it is the same style: the core lays the pair over both.
  const one = { open: { fill: "#ffffffff" }, selected: { fill: RED, open: { fill: "#000000ff" } } };
  for (const s of ["open:selected:bg-black open:bg-white selected:bg-red-500", "selected:bg-red-500 open:bg-white open:selected:bg-black"]) assert.deepEqual(resolve(s).style, one);
  // And two under a state each make one thing where both hold.
  assert.deepEqual(resolve("ring-red-500 open:ring-2 selected:ring-blue-500").style, { open: { ring: [2, 0, RED] }, selected: { open: { ring: [2, 0, BLUE] } } });
});

test("a shadow's color in a variant colors the shadow of another", () => {
  const { style, issues } = resolve("shadow-sm shadow-black/20 dark:shadow-red-500 md:shadow-lg");
  assert.deepEqual(issues, []);
  assert.deepEqual(style.dark.shadow.map((s) => s[4]), [RED, RED]);
  assert.deepEqual(style.dark.md.shadow.map((s) => [s[1], s[4]]), [[10, RED], [4, RED]], "md's shadow, dark's color");
  assert.deepEqual(resolve("shadow-sm dark:shadow-none").style.dark, { shadow: [] });
});

test("a gradient's stops and its direction may be under different variants (T700)", () => {
  const base = "bg-linear-to-b from-red-500 via-green-500 to-blue-500";
  const grad = (from, via, to, a = 180) => ({ a, s: [[from, RED], [via, GREEN], [to, BLUE]] });
  for (const [cls, g] of [["from-10%", grad(0.1, 0.5, 1)], ["via-45%", grad(0, 0.45, 1)], ["to-90%", grad(0, 0.5, 0.9)]]) {
    // The position under a variant, the direction and the colors at rest.
    assert.deepEqual(resolve(`${base} dark:${cls}`), { style: { grad: grad(0, 0.5, 1), dark: { grad: g } }, issues: [] }, cls);
    assert.deepEqual(resolve(`${base} md:${cls}`).style.md, { grad: g }, cls);
    // The direction under one, the position under another.
    assert.deepEqual(resolve(`${base} dark:bg-linear-to-t md:${cls}`).style.dark.md, { grad: { ...g, a: 0 } }, cls);
    // The position at rest, the whole gradient under a variant: as it was.
    assert.deepEqual(resolve(`${cls} ${base.split(" ").map((c) => "dark:" + c).join(" ")}`).style, { dark: { grad: g } }, cls);
  }
  assert.deepEqual(resolve(`${base} dark:from-blue-500`).style.dark.grad.s[0], [0, BLUE], "a color as a position");
  assert.deepEqual(resolve(`${base} dark:bg-none md:from-10%`).style.dark, { grad: { a: 180, s: [] } }, "none is none, whatever its stops");
});

test("a class under one variant has its value from every variant that applies with it", () => {
  // Where the window is not the active one in dark, dark is on top of inactive (the core's order).
  assert.deepEqual(resolve("ring-2 ring-red-500 inactive:ring-green-500 dark:ring-blue-500").style.dark, { ring: [2, 0, BLUE] });
  assert.deepEqual(resolve("translate-x-2 dark:translate-x-4 active:translate-y-1").style, {
    off: [8, 0], press: { off: [8, 4] }, dark: { off: [16, 0], press: { off: [16, 4] } },
  });
  assert.deepEqual(resolve("inactive:dark:bg-black dark:bg-white").style, { dark: { fill: "#ffffffff", inactive: { fill: "#000000ff" } } }, "the written order of two variants says nothing");
});

test("a spring wins over a transition beside it, whatever the order (T614)", () => {
  const smooth = { d: 0.5, b: 0 };
  for (const s of ["transition spring-smooth", "spring-smooth transition", "transition-all spring-smooth"]) assert.deepEqual(resolve(s), { style: { motion: smooth }, issues: [] }, s);
  assert.deepEqual(resolve("transition motion-move").style.motion, { d: 0.4, b: 0, travel: true }, "a purpose's class is a spring");
  assert.deepEqual(resolve("motion-move-out").style.motion, { d: 0.3, b: 0, travel: true }, "the way back is travel too");
  // Under a variant as at rest.
  assert.deepEqual(resolve("spring-smooth dark:transition").style, { motion: smooth });
  assert.deepEqual(resolve("transition dark:spring-smooth").style, { motion: { d: 0.15, b: 0 }, dark: { motion: smooth } });
  // No motion is a motion too: of it and a spring, the later one.
  assert.deepEqual(resolve("spring-smooth transition-none").style.motion, { d: 0, b: 0 });
  assert.deepEqual(resolve("transition-none spring-smooth").style.motion, smooth);
  // A time or a curve beside a spring would do nothing: it is refused, by name.
  assert.deepEqual(errorsOf("transition spring-smooth duration-300 ease-out"), ["duration-300", "ease-out"]);
  assert.deepEqual(errorsOf("spring-smooth md:duration-300"), ["md:duration-300"]);
  assert.match(resolve("spring-smooth duration-300").issues[0].message, /does nothing beside a spring/);
  // But where it times the entrance and the exit alone, which are not the spring's.
  assert.deepEqual(resolve("spring-smooth enter-fade exit-fade duration-200 ease-in"), {
    style: { motion: smooth, enter: "fade", exit: "fade", presence: { d: 0.2, e: [0.4, 0, 1, 1] } }, issues: [],
  });
});

test("a duration under a variant keeps the curve at rest, and a curve the duration", () => {
  assert.deepEqual(design.resolveClasses(["transition", "ease-overshoot", "md:duration-300"]).style.md.motion, { d: 0.3, e: [0.34, 1.4, 0.64, 1] });
  assert.deepEqual(design.resolveClasses(["transition", "duration-300", "md:ease-overshoot"]).style.md.motion, { d: 0.3, e: [0.34, 1.4, 0.64, 1] });
});

test("borders: sides, hairlines, dashes; continuous corners", () => {
  assert.deepEqual(resolve("border-y-[0.5px]").style, { bws: [0.5, 0, 0.5, 0] });
  assert.deepEqual(resolve("border-b").style, { bws: [0, 0, 1, 0] });
  assert.deepEqual(resolve("border").style, { bw: 1 });
  assert.deepEqual(resolve("border border-dashed").style, { bw: 1, bstyle: "dashed" });
  assert.deepEqual(resolve("rounded-xl corner-continuous").style, { radius: 12, curve: "continuous" });
  // A pill's longer, smoother end: theme values only (T347).
  const smoothing = (s) => design.resolveClasses(s.split(" "));
  assert.deepEqual(smoothing("rounded-full corner-continuous corner-smoothing-bar-pill").style, { radius: 9999, curve: "continuous", cornerSmoothing: 0.25 });
  assert.deepEqual(smoothing("corner-smoothing-nope").issues.map((i) => i.cls), ["corner-smoothing-nope"]);
  assert.deepEqual(smoothing("corner-smoothing-[0.25]").issues.map((i) => i.cls), ["corner-smoothing-[0.25]"]);
  assert.deepEqual(resolve("rounded-t-xl").style.corners, [12, 12, 0, 0]);
  assert.deepEqual(resolve("scroll-bar-inset-t-[52px] scroll-bar-inset-b-2").style, { bar_top: 52, bar_bottom: 8 });
  assert.deepEqual(resolve("scroll-bar-inset-x-1 scroll-bar-edge-[2px]").style, { bar_start: 4, bar_end: 4, bar_edge: 2 });
  assert.deepEqual(resolve("scroll-bar-corners-none").style, { bar_corners: false });
  assert.deepEqual(resolve("bounce-always-y").style, { bounce_y: true });
  assert.deepEqual(resolve("bounce-always").style, { bounce_x: true, bounce_y: true });
  assert.deepEqual(errorsOf("border-dotted"), ["border-dotted"]);
});

test("borders and corners take start and end, as padding does; the renderer mirrors them", () => {
  assert.deepEqual(resolve("border-s").style, { bws: [0, 0, 0, 1] });
  assert.deepEqual(resolve("border-e-2").style, { bws: [0, 2, 0, 0] });
  assert.deepEqual(resolve("rounded-s-xl").style, resolve("rounded-l-xl").style);
  assert.deepEqual(resolve("rounded-e-xl").style, resolve("rounded-r-xl").style);
  const corners = { ss: [4, 0, 0, 0], se: [0, 4, 0, 0], ee: [0, 0, 4, 0], es: [0, 0, 0, 4] };
  for (const [name, want] of Object.entries(corners)) assert.deepEqual(resolve(`rounded-${name}-[4px]`).style.corners, want, name);
});

test("truncate is one clipped line with an ellipsis", () => {
  assert.deepEqual(resolve("truncate").style, { clip: true, truncate: true });
});

test("the design theme: Inter and Commit Mono without ligatures, tokens resolve", () => {
  const { style, issues } = design.resolveClasses(["font-mono", "bg-surface-1", "text-primary", "shadow-floating", "rounded-lg"]);
  assert.deepEqual(issues, []);
  assert.equal(style.mono, true);
  assert.equal(style.liga, false);
  assert.deepEqual(style.fill, { l: "#ffffffff", d: "#121212ff" });
  // The inset hairline, two light layers and three dark ones (T142: each transparent in the other appearance).
  assert.equal(style.shadow.length, 6);
  assert.equal(style.shadow[0][5], true, "the floating hairline is an inset shadow");
  assert.deepEqual(style.shadow[1][4], { l: "#00000047", d: "#00000000" }, "a light layer is transparent in dark");
  assert.deepEqual(style.shadow[3], [0, 0, 0, 1, { l: "#00000000", d: "#000000d9" }], "the dark outline is transparent in light");
  assert.equal(style.radius, 10);
  assert.equal(design.resolveClasses(["font-sans"]).style.liga, true);
  assert.match(design.themeVar("--font-sans"), /^"Inter"/);
  assert.match(design.themeVar("--font-mono"), /^"Commit Mono"/);
});

test("unknown and undrawable classes are errors that say why", () => {
  const { issues } = resolve("bogus-class z-10 space-x-2 peer-checked:bg-red-500 uppercase cursor-hand overflow-x-hidden invisible gap-x-2");
  assert.ok(issues.every((i) => i.level === "error"));
  assert.deepEqual(levels(issues).map((l) => l.split(" ")[1]).sort(), ["bogus-class", "cursor-hand", "gap-x-2", "invisible", "overflow-x-hidden", "peer-checked:bg-red-500", "space-x-2", "uppercase", "z-10"]);
  const why = (cls) => issues.find((i) => i.cls === cls).message;
  assert.match(why("z-10"), /tree order/);
  assert.match(why("space-x-2"), /children or siblings/);
});

test("cursor-* names a pointer shape; a name that is none lists them", () => {
  const one = resolve("cursor-grab disabled:cursor-not-allowed");
  assert.deepEqual(one.issues, []);
  assert.deepEqual(one.style, { cursor: "grab", disabled: { cursor: "not-allowed" } });
  for (const cls of ["cursor-hand", "cursor-auto", "cursor-n-resize"]) {
    const [issue, ...more] = resolve(cls).issues;
    assert.equal(more.length, 0);
    assert.match(issue.message, /no pointer shape of this name; the kinds are default, none, .*zoom-out$/);
  }
  assert.match(resolve("active:cursor-grabbing").issues[0].message, /"cursor" cannot change on press/);
});

test("value helpers", () => {
  assert.deepEqual(evalNum("calc(0.25rem * 4)"), { n: 16, unit: "px" });
  assert.deepEqual(evalNum("150ms"), { n: 0.15, unit: "s" });
  assert.equal(parseColor("#fff"), "#ffffffff");
  assert.equal(parseColor("oklch(100% 0 0)"), "#ffffffff");
  assert.deepEqual(parseColor("light-dark(#000, #fff)"), { l: "#000000ff", d: "#ffffffff" });
  assert.deepEqual(splitVariants("dark:hover:bg-[a:b]"), { variants: ["dark", "hover"], utility: "bg-[a:b]" });
});
