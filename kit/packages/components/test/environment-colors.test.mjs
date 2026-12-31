// The environments' icon and color names keep their own words, so that they load no client of the
// service (T2952, T2940): held here to the service's library.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { ENVIRONMENT_COLORS } from "../../system/src/environments.ts";

const source = (name) => readFileSync(new URL(`../src/${name}`, import.meta.url), "utf8");

test("the icon has the library's colors, in its order, each with a tile", () => {
  const icon = source("environmentIcon.tsx");
  const own = JSON.parse(icon.match(/^const COLORS[^=]*= (\[.*\]);$/m)[1]);
  assert.deepEqual(own, [...ENVIRONMENT_COLORS]);
  assert.deepEqual([...icon.matchAll(/^ {6}(\w+): `\n {8}from-/gm)].map(([, word]) => word), [...ENVIRONMENT_COLORS, "none"]);
});

test("each color has a name of its own", () => {
  const names = [...source("environmentColorName.ts").matchAll(/^ {4}(\w+): "/gm)].map(([, word]) => word);
  assert.deepEqual(names, [...ENVIRONMENT_COLORS, "other"]);
});
