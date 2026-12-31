// The source transform: className in TSX becomes hoisted constants and a run-time merge.
import { test, before } from "node:test";
import assert from "node:assert/strict";
import { createResolver } from "../src/resolve.mjs";
import { transformSource } from "../src/transform.mjs";
import { twm, twreg } from "../src/runtime.mjs";

let r;
before(async () => {
  r = await createResolver({ cssFile: new URL("./fixture.css", import.meta.url).pathname });
});

const SRC = `import { cn } from "./cn";
export function Row({ done, title, className }: any) {
  const card = tw\`rounded-xl p-4\`;
  return (
    <view className="flex items-center gap-2 px-3 h-10 rounded-lg hover:bg-raised">
      <view className={cn("size-4 rounded border", done && "bg-accent border-accent")} />
      <text className={\`text-sm \${done ? "text-muted" : "text-ink"} truncate\`}>{title}</text>
      <view className={className} />
      <view className={\`px-\${3}\`} />
      <Button className="mt-2" />
    </view>
  );
}`;

test("host elements get tw, components keep className, constants are hoisted", () => {
  const out = transformSource(SRC, "/app/src/Row.tsx", r);
  assert.match(out.code, /import \{ twm as __twm, twreg as __twreg \} from "@rouge-kit\/style\/runtime";/);
  assert.match(out.code, /<view tw=\{__tw1\}>/);
  assert.match(out.code, /<view tw=\{__twm\(__tw2, \(done && __tw3\)\)\} \/>/);
  assert.match(out.code, /<view tw=\{__twm\(className\)\} \/>/, "a class string known only at run time is looked up");
  assert.match(out.code, /<Button className=\{__tw\d+\} \/>/);
  assert.match(out.code, /const card = __tw0;/);
  assert.match(out.code, /^const __tw1 = \{"dir":"row"/m);
  assert.match(out.code, /__twreg\(/, "a module with dynamic classes registers its class table");
});

test("diagnostics carry file, line and column", () => {
  const out = transformSource(SRC, "/app/src/Row.tsx", r);
  const warn = out.diagnostics.find((d) => d.level === "warning");
  assert.equal(warn.file, "/app/src/Row.tsx");
  assert.equal(warn.line, 9);
  assert.match(warn.message, /built from pieces/);
  const bad = transformSource(`export const A = () => <view className="px-" />;`, "/a.tsx", r);
  assert.deepEqual(bad.diagnostics.map((d) => [d.level, d.line, d.column]), [["error", 1, 40]]);
});

test("files without classes are left alone", () => {
  assert.equal(transformSource("export const x = 1;", "/x.ts", r), null);
});

const STYLED = `import { tiwi } from "@rouge-kit/style";
export const Card = tiwi.view\`
  p-2 shadow-md shadow-neutral-200
  \${{ isUrgent: "shadow-red-200", size: { small: "p-1", large: "p-4 h-auto" }, $defaultVariants: { size: "small" } }}
\`;
export const Bad = tiwi.text\`text-sm
    cursor-hand\`;
export function Use() { return <Card $isUrgent className="mt-2" />; }
`;

test("styled templates: tokens in place, styles in context, one registration", () => {
  const out = transformSource(STYLED, "/app/src/Card.tsx", r);
  assert.match(out.code, /^import \{ __tiwiReg \} from "@rouge-kit\/style";/);
  const reg = JSON.parse(out.code.match(/__tiwiReg\((.*)\);/)[1]);
  const toks = Object.keys(reg);
  assert.ok(toks.every((t) => t.startsWith("\u0000")));
  assert.deepEqual(Object.values(reg)[0].pt, 8);
  // The variant's shadow colour is resolved with the base's shadow: two parts, both red.
  const urgent = Object.values(reg)[1];
  assert.equal(urgent.shadow.length, 2);
  assert.equal(urgent.shadow[0][4], urgent.shadow[1][4]);
  assert.equal(Object.values(reg)[3].h, "auto", "an explicit unset value");
  assert.match(out.code, /<Card \$isUrgent className=\{__tw0\} \/>/, "className on a component is compiled too");
  assert.match(out.code, /\$defaultVariants: \{ size: "small" \}/, "defaults are left alone");
});

test("styled templates: an undrawable class is an error at its own line and column", () => {
  const out = transformSource(STYLED, "/app/src/Card.tsx", r);
  const errs = out.diagnostics.filter((d) => d.level === "error");
  assert.deepEqual(errs.map((d) => [d.cls, d.line, d.column]), [["cursor-hand", 7, 5]]);
});

test("styled templates: a class whose other half is in another variant of the component is an error", () => {
  const compile = (body) => transformSource(`import { tiwi } from "@rouge-kit/style";\nexport const A = tiwi.view\`${body}\`;\n`, "/app/src/A.tsx", r);
  const errors = (body) => compile(body).diagnostics.map((d) => `${d.line}:${d.column} ${d.cls}`);
  const grad = "bg-linear-to-b from-red-500 via-green-500 to-blue-500";
  for (const pos of ["from-10%", "via-45%", "to-90%"]) {
    // Two variants are compiled apart and laid over each other when the app runs: nothing could
    // bring this position to that gradient.
    assert.deepEqual(errors(`p-2\n  \${{ isLow: "${pos}", isLit: "${grad}" }}`), [`3:15 ${pos}`], pos);
    // With the gradient in the base, or in the same variant, it is drawn.
    assert.deepEqual(errors(`${grad}\n  \${{ isLow: "${pos}" }}`), [], pos);
    assert.deepEqual(errors(`p-2 \${{ isLit: "${pos} ${grad}" }}`), [], pos);
    // In the base, for a variant's gradient.
    assert.deepEqual(errors(`${pos}\n  \${{ isLit: "${grad}" }}`), [], pos);
  }
  assert.match(compile("p-2 \${{ isA: `ring-red-500`, isB: `ring-2 ring-blue-500` }}").diagnostics[0].message, /^ring-red-500: has no effect/);
  // Under a CSS variant as without one (T679).
  assert.deepEqual(errors("p-2 dark:ring-red-500"), ["2:32 dark:ring-red-500"]);
});

test("styled templates: what a state cannot change is an error in a variant, whatever the base says of that state", () => {
  const src = 'import { tiwi } from "@rouge-kit/style";\nexport const A = tiwi.view`hover:bg-red-500 ${{ isWide: "hover:px-4 hover:border hover:bg-black" }}`;\n';
  assert.deepEqual([...new Set(transformSource(src, "/app/src/A.tsx", r).diagnostics.map((d) => d.cls))], ["hover:px-4", "hover:border"]);
});

test("a class of a plain string that does nothing in it is an error too", () => {
  const errors = (cls) => transformSource(`export const A = () => <view className="${cls}" />;`, "/a.tsx", r).diagnostics.map((d) => [d.level, d.cls]);
  assert.deepEqual(errors("p-2 dark:ring-red-500"), [["error", "dark:ring-red-500"]]);
  assert.deepEqual(errors("p-2 from-50%"), [["error", "from-50%"]]);
  assert.deepEqual(errors("p-2 ring-1 ring-black dark:ring-red-500"), []);
});

test("styled templates: the source map points into the original", async () => {
  const { SourceMapConsumer } = await import("source-map-js");
  const out = transformSource(STYLED, "/app/src/Card.tsx", r);
  const smc = new SourceMapConsumer(JSON.parse(out.map.toString()));
  const lines = out.code.split("\n");
  const l = lines.findIndex((x) => x.startsWith("export function Use"));
  const pos = smc.originalPositionFor({ line: l + 1, column: 0 });
  assert.equal(pos.line, 8);
});

test("styled templates: extension across modules uses the base's classes as context", async () => {
  const { mkdirSync, writeFileSync } = await import("node:fs");
  const dir = new URL("../node_modules/.cache/style-tests/ext/", import.meta.url).pathname;
  mkdirSync(dir, { recursive: true });
  writeFileSync(dir + "base.tsx", `import { tiwi } from "@rouge-kit/style";\nexport const Base = tiwi.view\`shadow-md focus:ring-2 ring-accent\`;\n`);
  writeFileSync(dir + "index.ts", `export { Base } from "./base";\n`);
  const src = `import { tiwi } from "@rouge-kit/style";\nimport { Base } from "./index";\nexport const Red = tiwi(Base)\`shadow-red-200 ring-red-500\`;\n`;
  const out = transformSource(src, dir + "ext.tsx", r);
  assert.deepEqual(out.diagnostics, []);
  assert.deepEqual(out.deps.sort(), [dir + "base.tsx", dir + "index.ts"]);
  const style = Object.values(JSON.parse(out.code.match(/__tiwiReg\((.*)\);/)[1]))[0];
  assert.equal(style.shadow.length, 2, "the shadow colour reached the base's shadow");
  assert.equal(style.focus.ring[0], 2, "the ring colour reached the base's focus ring");
});

test("the run-time merge is stable by identity", () => {
  const a = { pt: 1 }, b = { pt: 2, hover: { fill: "#000000ff" } }, c = { hover: { scale: 1.1 } };
  const m1 = twm(a, b, c);
  assert.deepEqual(m1, { pt: 2, hover: { fill: "#000000ff", scale: 1.1 } });
  assert.equal(twm(a, b, c), m1, "the same parts give the same object");
  assert.equal(twm(a, false, null), a);
  assert.equal(twm(), undefined);
  twreg({ "px-9": { pl: 36, pr: 36 } });
  assert.deepEqual(twm("px-9"), { pl: 36, pr: 36 });
});

test("styled templates: a variant whose key is a number is refused where it is written", () => {
  const errors = (body) => transformSource(`import { tiwi } from "@rouge-kit/style";\nexport const A = tiwi.text\`${body}\`;\n`, "/app/src/A.tsx", r).diagnostics.map((d) => `${d.level} ${d.line}:${d.column} ${d.message}`);
  const refused = (n, column) => `error 2:${column} a variant's key is a name, and ${n} is a number: write a word for it`;
  // `$clamp={2}` finds nothing in a table of names.
  assert.deepEqual(errors('p-2 \${{ clamp: { none: "", 2: "line-clamp-2" } }}'), [refused(2, 55)]);
  assert.deepEqual(errors('p-2 \${{ 2: "line-clamp-2" }}'), [refused(2, 36)]);
  assert.deepEqual(errors('p-2 \${{ clamp: { two: "line-clamp-2", "3": "line-clamp-3" } }}'), []);
});

test("styled templates: two variants that can both be on, each with a part of one value, are refused", () => {
  const errors = (body) => transformSource(`import { tiwi } from "@rouge-kit/style";\nexport const A = tiwi.view\`${body}\`;\n`, "/app/src/A.tsx", r).diagnostics.map((d) => d.message);
  const curve = "ease-[cubic-bezier(0.8,-0.001,0.2,1)]";
  for (const [base, a, b] of [["transition", "duration-[400ms]", curve], ["absolute", "left-2", "top-2"], ["", "rounded-t-lg", "rounded-b-lg"], ["border", "border-l-4", "border-t-4"], ["shadow-sm", "shadow-md", "shadow-red-200"]]) {
    const [message, ...more] = errors(`${base} \${{ isA: "${a}", isB: "${b}" }}`);
    assert.ok(message?.includes(`"${a}" and "${b}"`) && message.endsWith("write both in one variant"), `${a} ${b}: ${message}`);
    assert.deepEqual(more, []);
    // The options of one group are never on together, and the base alone may set the other part.
    assert.deepEqual(errors(`${base} \${{ group: { one: "${a}", two: "${b}" } }}`), [], a);
  }
  assert.deepEqual(errors('transition duration-300 \${{ isA: "ease-in-out", isB: "bg-black" }}'), []);
  assert.deepEqual(errors('transition \${{ isA: "duration-200", isB: "duration-300" }}'), []);
  // A component's variant against one of the component it extends.
  const extended = transformSource('import { tiwi } from "@rouge-kit/style";\nconst Card = tiwi.view`shadow-md ${{ isUrgent: "shadow-red-200" }}`;\nconst Big = tiwi(Card)`${{ glow: "shadow-xl" }}`;\n', "/app/src/A.tsx", r);
  assert.match(extended.diagnostics.map((d) => `${d.line} ${d.message}`).join(), /^3 "shadow-red-200" and "shadow-xl"/);
  // Under CSS variants in one string, too.
  assert.match(r.resolveClasses("transition sm:duration-500 dark:ease-in-out".split(" ")).issues[0].message, /^"sm:duration-500" and "dark:ease-in-out"/);
  assert.deepEqual(r.resolveClasses("border-2 dark:border-l-4".split(" ")).style.dark.bws, [2, 2, 2, 4]);
  const { radius, dark } = r.resolveClasses("rounded-lg dark:rounded-t-none".split(" ")).style;
  assert.deepEqual(dark.corners, [0, 0, radius, radius]);
});
