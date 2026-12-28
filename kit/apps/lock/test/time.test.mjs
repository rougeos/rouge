// The time as the locked screen draws it: on the person's clock, of 12 hours or of 24.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const MODULE = fileURLToPath(new URL("../src/lockTimeAt.ts", import.meta.url));

/** What is drawn at `at`, in a process with the person's formats. */
const drawn = (formats, at) => JSON.parse(execFileSync(process.execPath, ["--input-type=module", "-e", `
  const { lockTimeAt } = await import(${JSON.stringify(MODULE)});
  const { minutes, time } = lockTimeAt(new Date(${JSON.stringify(at)}));
  process.stdout.write(JSON.stringify([Math.floor(minutes / 60) + ":" + String(minutes % 60).padStart(2, "0"), time]));
`], { env: { ...process.env, LC_ALL: formats, TZ: "UTC" }, encoding: "utf8" }));

test("the afternoon and midnight, on both clocks", () => {
  assert.deepEqual(drawn("en_US.UTF-8", "2026-03-03T15:05:00Z"), ["3:05", "3:05 PM"]);
  assert.deepEqual(drawn("en_US.UTF-8", "2026-03-03T00:24:00Z"), ["12:24", "12:24 AM"]);
  assert.deepEqual(drawn("de_DE.UTF-8", "2026-03-03T15:05:00Z"), ["15:05", "15:05"]);
  assert.deepEqual(drawn("de_DE.UTF-8", "2026-03-03T00:24:00Z")[0], "0:24");
});
