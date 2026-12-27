// A row of desktops moves by the design's numbers (T629). The compositor keeps copies of them
// (desktop/compositor/src/row.rs and swipe.rs), as it cannot read the theme.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");

for (const [token, file, name] of [
  ["--motion-follow", "row.rs", "FOLLOW"],
  ["--stroke-ahead", "swipe.rs", "AHEAD"],
]) {
  test(`${name} in the compositor's ${file} is ${token}`, () => {
    const ms = read("../../../design/theme.css").match(new RegExp(`${token}:\\s*(\\d+)ms;`));
    const seconds = read(`../../../../desktop/compositor/src/${file}`).match(new RegExp(`const ${name}: f64 = (\\d+\\.\\d+);`));
    assert.ok(ms, `${token} in design/theme.css`);
    assert.ok(seconds, `${name} in ${file}`);
    assert.equal(Number(seconds[1]) * 1000, Number(ms[1]));
  });
}
