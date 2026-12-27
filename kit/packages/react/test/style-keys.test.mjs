// An inline style key that the core does not know is named in development, once for each kind of
// element, and nothing of it is in a production bundle (T1944; src/styleKeys.ts).
import { test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const file = (path) => fileURLToPath(new URL(path, import.meta.url));

/** The keys of the core's `Style` as serde reads them: those that hold a style, and the others. */
function ofCore() {
  const source = readFileSync(file("../../../crates/core/src/style.rs"), "utf8");
  const body = source.slice(source.indexOf("pub struct Style {")).split("\n}\n")[0] + "\n";
  const values = [], parts = [];
  for (const [, renamed, field, type] of body.matchAll(/(?:#\[serde\(rename = "(\w+)"\)\]\s+)?\bpub (\w+): (.+),\n/g)) {
    (type === "Option<Box<Style>>" ? parts : values).push(renamed ?? field);
  }
  return { values, parts };
}

test("the lists are the fields of the core's Style", () => {
  const source = readFileSync(file("../src/styleKeys.ts"), "utf8");
  const list = (name) => [...source.split(`const ${name} =`)[1].split(";")[0].matchAll(/"([^"]*)"/g)].map((m) => m[1]).join("").split(" ");
  const core = ofCore();
  assert.ok(core.values.length > 100 && core.parts.length > 15, `${core.values.length} and ${core.parts.length} fields read`);
  assert.deepEqual(list("VALUES"), core.values);
  assert.deepEqual(list("PARTS"), core.parts);
});

test("an unknown key is named once for each kind of element, in a state's part too", async () => {
  const built = await build({ entryPoints: [file("../src/styleKeys.ts")], bundle: true, platform: "node", format: "esm", external: ["bun:*"], write: false });
  const program = `
    const { sayUnknownStyleKeys: say } = await import("data:text/javascript," + encodeURIComponent(${JSON.stringify(built.outputFiles[0].text)}));
    say("view", { top: 4, w: 10, self: "center", hover: { fill: "#000000", inset: 0 }, sm: undefined, left: undefined }, "page");
    say("view", { top: 8 }, "other");
    say("text", { top: 8 }, undefined);
    say("view", { abs: [0, 0], scaleX: 2, cornerSmoothing: 1, dark: { selected: { color: "#000000" } } }, "known");
  `;
  const ran = spawnSync(process.execPath, ["--input-type=module", "-e", program], { encoding: "utf8" });
  assert.equal(ran.status, 0, ran.stderr);
  const end = "is not a style key and is ignored (kit/docs/protocol.md lists them)";
  assert.deepEqual(ran.stderr.split("\n").filter(Boolean), [
    `[react] <view testID="page">: "top" ${end}`,
    `[react] <view testID="page">: "hover.inset" ${end}`,
    `[react] <text>: "top" ${end}`,
  ]);
});

test("a production bundle holds nothing of it", async () => {
  const bundle = async (mode) => (await build({
    entryPoints: [file("../src/reconciler.ts")],
    bundle: true,
    platform: "node",
    format: "esm",
    external: ["react", "react/*", "react-reconciler", "react-reconciler/*", "bun:*"],
    define: { "process.env.NODE_ENV": JSON.stringify(mode) },
    write: false,
    logLevel: "error",
  })).outputFiles[0].text;
  assert.match(await bundle("development"), /is not a style key/);
  assert.doesNotMatch(await bundle("production"), /is not a style key|edge_fade_band_from_s/);
});
