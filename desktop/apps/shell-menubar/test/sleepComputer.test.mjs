// Sleep (src/sleepComputer.ts): the order to lock goes first, the sleep is asked once "locked" is
// said, or after 3 s without it, and at once where the screen cannot be locked. This file starts
// itself as the program, with the feed's end as its descriptor 3 and the system's stand-in helper.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

if (process.argv[2] === "program") {
  globalThis.__kitShellFeed = 3;
  const { watchCanLock } = await import("@rouge-kit/shell-feed");
  const { sleepComputer } = await import("../src/sleepComputer.ts");
  const stop = watchCanLock(async () => {
    stop.stop();
    const from = performance.now();
    const result = await sleepComputer();
    process.stdout.write(`SAW ${JSON.stringify([result.kind, performance.now() - from])}\n`);
    // The feed stays open for the program's life: this one is done.
    process.exit(0);
  });
} else {
  const helper = fileURLToPath(new URL("../../../../kit/packages/system/test/fakeHelper.mjs", import.meta.url));

  /** Sleeps with a compositor that says `canLock`, and `locked` after its order if `isSaid`. What
   *  happened, in order, and how long the program's sleep took. */
  async function sleepWith(t, { canLock, isSaid }) {
    const folder = mkdtempSync(join(tmpdir(), "t2200-"));
    t.after(() => rmSync(folder, { recursive: true, force: true }));
    const plan = join(folder, "plan.json");
    const log = join(folder, "log");
    writeFileSync(plan, JSON.stringify({ session: { lines: [{ protocol: 1, family: "session" }], then: "wait" } }));
    writeFileSync(log, "");
    const child = spawn(process.execPath, [fileURLToPath(import.meta.url), "program"], {
      stdio: ["ignore", "pipe", "inherit", "pipe"], timeout: 30_000,
      env: { ...process.env, KIT_SYSTEM_HELPER: helper, FAKE_HELPER_PLAN: plan, FAKE_HELPER_LOG: log },
    });
    const closed = once(child, "close");
    const feed = child.stdio[3];
    feed.on("error", () => {});
    const happened = [];
    const isAsleep = () => existsSync(log) && readFileSync(log, "utf8").includes("session write true");
    feed.setEncoding("utf8").on("data", (line) => {
      happened.push(line.trim(), isAsleep() ? "asleep already" : "awake");
      // A while in which a sleep that did not wait would be seen.
      if (isSaid) setTimeout(() => {
        happened.push(isAsleep() ? "asleep before locked" : "locked");
        feed.write('{"focus":null,"canLock":true,"locked":true}\n');
      }, 500);
    });
    let out = "";
    child.stdout.setEncoding("utf8").on("data", (chunk) => (out += chunk));
    feed.write(`{"feed":1}\n{"focus":null,"canLock":${canLock}}\n`);
    assert.deepEqual(await closed, [0, null]);
    assert.ok(isAsleep(), "the sleep was asked for");
    const [kind, ms] = JSON.parse(out.split("\n").find((l) => l.startsWith("SAW ")).slice(4));
    assert.equal(kind, "done");
    return { happened, ms };
  }

  test("locks, waits for the word, then sleeps", async (t) => {
    const { happened, ms } = await sleepWith(t, { canLock: true, isSaid: true });
    assert.deepEqual(happened, ['{"lock":"now"}', "awake", "locked"]);
    assert.ok(ms < 3000, `it went on at the word, not at the limit: ${ms} ms`);
  });

  test("with no word of it, sleeps all the same after 3 s", async (t) => {
    const { happened, ms } = await sleepWith(t, { canLock: true, isSaid: false });
    assert.deepEqual(happened, ['{"lock":"now"}', "awake"]);
    assert.ok(ms >= 3000, `not before the limit: ${ms} ms`);
  });

  test("a screen that cannot be locked: just sleeps", async (t) => {
    const { happened } = await sleepWith(t, { canLock: false, isSaid: false });
    assert.deepEqual(happened, []);
  });
}
