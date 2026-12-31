// The compositor's line to personal setup's program, as it is read, over a real socket: this file starts
// itself as the program, with the line's end as its descriptor 3.
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";

if (process.argv[2] === "program") {
  globalThis.__kitShellSetup = 3;
  const { watchDisplays, watchLevel } = await import("../src/setupLine.ts");
  watchLevel(change => process.stdout.write(`LEVEL ${JSON.stringify(change)}\n`));
  const { now } = watchDisplays(displays => process.stdout.write(`DISPLAYS ${JSON.stringify(displays)}\n`));
  process.stdout.write(`NOW ${JSON.stringify(now ?? null)}\n`);
} else {
  /** What the program says for these lines. */
  const run = async lines => {
    const child = spawn(process.execPath, [new URL(import.meta.url).pathname, "program"], { stdio: ["ignore", "pipe", "inherit", "pipe"] });
    let out = "";
    child.stdout.on("data", d => { out += d; });
    child.stdio[3].end(lines.map(line => `${typeof line === "string" ? line : JSON.stringify(line)}\n`).join(""));
    await new Promise(resolve => child.on("close", resolve));
    return out.trim().split("\n");
  };

  test("the displays, the main one first, and a level are told", async () => {
    const said = await run([
      { setup: 1 },
      { screens: ["eDP-1", "DP-2"] },
      { level: "volume", at: 10_000, muted: false },
      { screens: ["DP-2"] },
      { level: "brightness", at: 5_000, muted: false },
      { level: "keyboard", at: 0, muted: false },
    ]);
    assert.deepEqual(said, [
      "NOW null",
      'DISPLAYS ["eDP-1","DP-2"]',
      'LEVEL {"kind":"volume","level":1,"isMuted":false}',
      'DISPLAYS ["DP-2"]',
      'LEVEL {"kind":"brightness","level":0.5}',
      'LEVEL {"kind":"keyboard","level":0}',
    ]);
  });

  test("what is not understood is passed over", async () => {
    const said = await run([{ setup: 1 }, "no json", { screens: [] }, { screens: [1] }, { level: "volume", at: 20_000, muted: false }, { level: "other", at: 1, muted: false }]);
    assert.deepEqual(said, ["NOW null"]);
  });

  test("a line of another version tells nothing", async () => {
    const said = await run([{ setup: 2 }, { screens: ["eDP-1"] }]);
    assert.deepEqual(said.filter(line => !line.startsWith("[")), ["NOW null"]);
  });
}
