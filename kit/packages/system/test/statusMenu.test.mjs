// The menu of an app's icon as the bar opens it (src/statusMenu.ts), with a stand-in helper.
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { chmodSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const dir = mkdtempSync(join(tmpdir(), "kit-status-menu-"));
const [helper, log] = [join(dir, "helper.mjs"), join(dir, "log.txt")];
writeFileSync(log, "");
// Icon 1 has a menu that changes once, 2 is not there, and 3 ends the helper if it stays open. As the helper itself, it
// tells of the last opening alone, and null as that ends.
writeFileSync(helper, `#!/usr/bin/env node
import { appendFileSync } from "node:fs";
import { createInterface } from "node:readline";
const say = (line) => process.stdout.write(JSON.stringify(line) + "\\n");
let [now, isTold] = [0, false];
const told = (value) => { isTold = value !== null; say({ source: "statusIcons.menu", state: "value", value }); };
const tell = (opening, title) => { if (opening === now) told({ opening, state: "ready", items: [{ id: 5, title }] }); };
say({ protocol: 1, family: "statusIcons" });
createInterface({ input: process.stdin }).on("line", (line) => {
  const { id, value } = JSON.parse(line);
  appendFileSync(${JSON.stringify(log)}, JSON.stringify(value) + "\\n");
  if (value.open !== undefined || (value.close && value.opening === now)) {
    if (isTold) told(null);
    now = value.open === 1 || value.open === 3 ? value.opening : 0;
  }
  say({ source: "statusIcons.menu", write: id, result: value.open === 2 ? "refused" : "done" });
  if (value.open !== undefined) tell(value.opening, "One");
  if (value.open === 1) setTimeout(tell, 20, value.opening, "Two");
  if (value.open === 3) setTimeout(() => { if (now === value.opening) process.exit(1); }, 50);
}).on("close", () => process.exit(0));
`);
chmodSync(helper, 0o755);
process.env.KIT_SYSTEM_HELPER = helper;
const { openStatusMenu, statusIcons, watch } = await import("../src/index.ts");
// (As the bar does, for as long as it is there.)
const stop = watch(statusIcons.items, () => {});
after(() => {
  stop();
  setTimeout(() => process.exit(), 1000).unref();
});

const until = async (is) => {
  for (let i = 0; i < 1000 && !is(); i++) await sleep(5);
  assert.ok(is());
};
const written = () => readFileSync(log, "utf8").trim().split("\n").filter(Boolean).map((line) => JSON.parse(line));
const reads = [];
const open = (icon, name) => openStatusMenu(icon, ({ state, rows }) => reads.push([name, state, ...rows.map((row) => row.title)]));

test("what is read of an opening goes to it alone, and none of it after its close", async () => {
  const first = open(1, "first");
  first.close();
  const second = open(1, "second");
  await until(() => reads.length === 2);
  assert.deepEqual(reads.splice(0), [["second", "ready", "One"], ["second", "ready", "Two"]]);
  const pressed = second.press(5, sleep(20, "tok-1"));
  second.close();
  assert.equal((await pressed).kind, "done");
  await until(() => written().length === 5);
  const [a, , b] = written().map(({ opening }) => opening);
  assert.ok(b > a);
  assert.deepEqual(written(), [{ opening: a, open: 1 }, { opening: a, close: true }, { opening: b, open: 1 }, { opening: b, press: 5, token: "tok-1" }, { opening: b, close: true }]);
  await sleep(60);
  assert.deepEqual(reads, []);
});

test("one that another is opened over has nothing more", async () => {
  const before = written().length;
  const first = open(3, "first");
  await until(() => reads.length === 1);
  const second = open(1, "second");
  await until(() => reads.length === 4);
  first.close();
  second.close();
  assert.deepEqual(reads.splice(0), [["first", "ready", "One"], ["first", "none"], ["second", "ready", "One"], ["second", "ready", "Two"]]);
  // (The next test counts what is written from its start on.)
  await until(() => written().length === before + 4);
});

test("a token that is late or fails holds up nothing for long", async () => {
  for (const token of [() => new Promise(() => {}), () => Promise.reject(new Error("none"))]) {
    const before = written().length;
    const first = open(1, "first");
    const pressed = first.press(5, token());
    first.close();
    const second = open(1, "second");
    assert.equal((await pressed).kind, "done");
    await until(() => written().length === before + 4);
    const said = written().slice(before);
    assert.deepEqual(said.map(({ opening, ...what }) => what), [{ open: 1 }, { press: 5 }, { close: true }, { open: 1 }]);
    assert.ok(said[3].opening > said[0].opening);
    second.close();
    await until(() => written().length === before + 5);
    await sleep(60);
    reads.length = 0;
  }
});

test("an icon that is gone has none, and nor has one whose reader ended", async () => {
  const gone = open(2, "gone");
  await until(() => reads.length === 1);
  gone.close();
  const ended = open(3, "ended");
  await until(() => reads.length === 3);
  ended.close();
  assert.deepEqual(reads.splice(0), [["gone", "none"], ["ended", "ready", "One"], ["ended", "none"]]);
});
