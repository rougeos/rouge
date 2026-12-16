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
