// The sound output's copy (src/useSoundOutput.ts) over the system package's real family, with its
// stand-in helper (packages/system/test/fakeHelper.mjs): what a reader sees before the first value,
// with one, after the helper has ended, and with no service. The source is compiled with esbuild first.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { act, create } from "react-test-renderer";
import { createElement as h } from "react";

globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const stand = mkdtempSync(join(tmpdir(), "t1864-sound-"));
const plan = join(stand, "plan.json");
process.env.KIT_SYSTEM_HELPER = fileURLToPath(new URL("../../../../kit/packages/system/test/fakeHelper.mjs", import.meta.url));
process.env.FAKE_HELPER_PLAN = plan;
process.env.FAKE_HELPER_LOG = join(stand, "log.txt");
const say = (then, ...values) => writeFileSync(plan, JSON.stringify({ sound: { then, lines: [{ protocol: 1, family: "sound" }, ...values] } }));
const output = (state, value) => ({ source: "sound.output", state, ...(value === undefined ? {} : { value }) });

mkdirSync(fileURLToPath(new URL("../node_modules", import.meta.url)), { recursive: true });
const dir = mkdtempSync(fileURLToPath(new URL("../node_modules/.test-", import.meta.url)));
await build({
  stdin: {
    contents: 'export { useSoundOutput } from "./src/useSoundOutput.ts"; export { getDb } from "@rouge-kit/live-query";',
    resolveDir: fileURLToPath(new URL("..", import.meta.url)),
    loader: "ts",
  },
  outfile: join(dir, "sound.mjs"),
  bundle: true,
  platform: "node",
  format: "esm",
  external: ["react", "react/*", "bun:sqlite", "bun:jsc", "node:*"],
  banner: { js: "import { createRequire as __cr } from 'node:module'; const require = __cr(import.meta.url);" },
  logLevel: "error",
});
const m = await import(pathToFileURL(join(dir, "sound.mjs")).href);

let drawn;
after(() => {
  act(() => drawn?.unmount());
  rmSync(dir, { recursive: true, force: true });
  rmSync(stand, { recursive: true, force: true });
  // The writer follows the value for as long as the program runs: so does its helper.
  setImmediate(() => process.exit());
});

test("a reader sees what the helper says, not known before it has and after it ended, and no old volume", async () => {
  // It says a volume and ends.
  say("exit", output("value", { isPresent: true, name: "Speakers 2", kind: "speakers", number: 2, volume: 0.4, isMuted: false }));
  const seen = [];
  const Reader = () => {
    const read = m.useSoundOutput();
    if (seen.at(-1) !== read) {
      seen.push(read);
    }
    return null;
  };
  act(() => {
    drawn = create(h(Reader));
  });
  const until = async is => {
    // For a hang alone: each helper is a process that starts, which takes seconds on a busy computer.
    for (const end = Date.now() + 20_000; Date.now() < end && !is();) {
      await act(() => sleep(50));
    }
  };
  await until(() => seen.some(read => read.kind === "value"));
  // The helper that is started next says that there is no sound server.
  say("wait", output("noService"));
  await until(() => seen.at(-1).kind === "noService");
  assert.deepEqual(seen, [
    { kind: "unknown" },
    { kind: "value", value: { isPresent: true, name: "Speakers 2", kind: "speakers", number: 2, volume: 0.4, isMuted: false } },
    { kind: "unknown" },
    { kind: "noService" },
  ]);
  assert.equal(m.getDb().raw.all("SELECT * FROM soundOutput").length, 1);
});
