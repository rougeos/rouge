// The class resolver: Tailwind classes to our style properties, and its diagnostics.
//   node --test test/
import { test, before } from "node:test";
import assert from "node:assert/strict";
import { createResolver, evalNum, parseColor, splitVariants } from "../src/resolve.mjs";

let r;
before(async () => {
  r = await createResolver({ cssFile: new URL("./fixture.css", import.meta.url).pathname });
});
const resolve = (s) => r.resolveClasses(s.split(" "));
const levels = (issues) => issues.map((i) => `${i.level} ${i.cls}`);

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

test("variants nest, outer conditions first", () => {
  const { style, issues } = resolve("dark:hover:bg-black hover:bg-raised active:scale-95 focus-visible:ring-2 ring-accent disabled:opacity-40 md:flex-row");
  assert.deepEqual(issues, []);
  assert.equal(style.dark.hover.fill, "#000000ff");
  assert.ok(style.hover.fill.l);
  assert.equal(style.press.scale, 0.95);
  assert.equal(style.focus.ring[0], 2);
  assert.equal(style.disabled.opacity, 0.4);
  assert.equal(style.md.dir, "row");
});

test("an interaction state carries only what is painted without a rebuild", () => {
  const { style, issues } = resolve("hover:px-4");
  assert.equal(style.hover?.pl, undefined);
  assert.ok(issues.length >= 1 && issues.every((i) => i.level === "warning" && i.cls === "hover:px-4"));
  assert.match(issues[0].message, /cannot change on hover/);
});

test("motion: transitions become springs, our utilities map", () => {
  assert.deepEqual(resolve("transition duration-300").style.motion, { d: 0.3, b: 0 });
  assert.deepEqual(resolve("spring-bouncy").style.motion, { d: 0.55, b: 0.45 });
  assert.equal(resolve("enter-slide-up exit-fade").style.enter, "slide-up");
  assert.deepEqual(resolve("loop-drift").style.loop, { k: "slide", p: 4, to: [1.2, 0.25] });
  assert.deepEqual(resolve("animate-spin").style.loop, { k: "spin", p: 1 });
  assert.equal(resolve("hover-group").style.group, true);
  assert.equal(resolve("group").style.group, true);
});

test("arbitrary values, gradients, shadows, insets", () => {
  assert.equal(resolve("w-[420px]").style.w, 420);
  assert.equal(resolve("w-full").style.w, "full");
  assert.equal(resolve("bg-[#f25966]").style.fill, "#f25966ff");
  const g = resolve("bg-linear-to-r from-pink-500 to-violet-500").style.grad;
  assert.equal(g.a, 90);
  assert.equal(g.s.length, 2);
  const sh = resolve("shadow-lg").style.shadow;
  assert.equal(sh.length, 3);
  assert.deepEqual(resolve("absolute left-4 top-2").style.abs, [16, 8]);
  assert.deepEqual(resolve("rounded-t-xl").style.corners, [12, 12, 0, 0]);
});

test("unknown classes are errors, unsupported ones warnings that say why", () => {
  const { issues } = resolve("bogus-class z-10 space-x-2 peer-checked:bg-red-500 uppercase");
  assert.deepEqual(levels(issues).sort(), ["error bogus-class", "warning peer-checked:bg-red-500", "warning space-x-2", "warning uppercase", "warning z-10"]);
  const why = (cls) => issues.find((i) => i.cls === cls).message;
  assert.match(why("z-10"), /tree order/);
  assert.match(why("space-x-2"), /children or siblings/);
});

test("value helpers", () => {
  assert.deepEqual(evalNum("calc(0.25rem * 4)"), { n: 16, unit: "px" });
  assert.deepEqual(evalNum("150ms"), { n: 0.15, unit: "s" });
  assert.equal(parseColor("#fff"), "#ffffffff");
  assert.equal(parseColor("oklch(100% 0 0)"), "#ffffffff");
  assert.deepEqual(parseColor("light-dark(#000, #fff)"), { l: "#000000ff", d: "#ffffffff" });
  assert.deepEqual(splitVariants("dark:hover:bg-[a:b]"), { variants: ["dark", "hover"], utility: "bg-[a:b]" });
});
