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
    cursor-pointer\`;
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
  assert.deepEqual(errs.map((d) => [d.cls, d.line, d.column]), [["cursor-pointer", 7, 5]]);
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
