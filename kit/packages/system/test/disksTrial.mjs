// The trial of `@rouge-kit/system/disks` against the real disk service, on a built system: bundled to
// one file that needs only Node and the framework's native module (T2035). Run it as the person at the
// screen, in their session, with one virtual USB drive made for it plugged in (one volume, any file
// system that can be written, nothing on it that matters) and no other disk:
//
//     KIT_ADDON=PATH/kit_node_host.node node disks-trial.mjs
//
// It opens the volume, writes one small file to it, holds the volume while it asks for an eject, lets
// go, ejects, and leaves the drive switched off. It prints no name and no path. It should print:
//
//     PASS state
//     PASS open
//     PASS busy
//     PASS done
//     PASS: 0 failed
//
// `--at FILE SOCKET` runs it where there is no system, against the package's stand-in.
import assert from "node:assert/strict";
import { closeSync, openSync, writeFileSync } from "node:fs";
import { holdEntries } from "@rouge-kit/fs";
import { current, watch } from "../src/family.ts";
import { canBeTakenOut, disks as real, disksAt } from "../src/disks.ts";

const [flag, file, socket] = process.argv.slice(2);
// The stand-in's folders are no mounts.
const disks = flag === "--at" ? disksAt({ file, socket, isMountRoot: async () => true }) : real;
let failed = 0;

async function check(name, run) {
  if (failed > 0) return;
  try {
    await run();
    console.log(`PASS ${name}`);
  } catch (error) {
    failed++;
    // What was asserted is said; of an error of the system's only its code, whose message has a path.
    const said = error.code === "ERR_ASSERTION" ? error.message.replace(/\s+/g, " ") : error.code ?? error.message;
    console.log(`FAIL ${name}: ${said}`);
  }
}

const stop = watch(disks.state, () => {});

/** What the state is once `isSo` holds of it, within 30 seconds. */
async function shown(isSo, what) {
  const deadline = performance.now() + 30_000;
  for (;;) {
    const now = current(disks.state);
    if (now.kind === "value" && isSo(now.value)) return now.value;
    assert.ok(performance.now() < deadline, `not shown: ${what} (the state is ${now.kind})`);
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
}

let attachment;
let volume;
let opened;

await check("state", async () => {
  const state = await shown((value) => value.disks[0]?.volumes[0]?.state === "closed", "one disk with a closed volume");
  assert.equal(state.disks.length, 1, "more than one disk");
  ({ attachment } = state.disks[0]);
  ({ volume } = state.disks[0].volumes[0]);
});

await check("open", async () => {
  opened = await disks.open(volume);
  assert.equal(opened.kind, "opened", `${opened.kind} ${opened.reason ?? ""}`);
  const written = await opened.folder.use((path) => writeFileSync(`${path}/kit-trial`, "trial"));
  assert.equal(written.kind, "used");
});

await check("busy", async () => {
  const hold = await holdEntries(opened.folder, ["kit-trial"], { signal: opened.untilClosing() });
  const [entry] = hold.entries;
  assert.equal(entry.kind, "held");
  const before = opened.untilClosing();
  // What an app keeps open in spite of the signal is what makes an eject busy.
  const inUse = (await opened.folder.use((path) => openSync(`${path}/kit-trial`, "r"))).value;
  try {
    const result = await disks.eject(attachment);
    assert.equal(result.kind, "busy", `${result.kind} ${result.reason ?? ""}`);
    assert.deepEqual(result.volumes, [volume]);
  } finally {
    closeSync(inUse);
  }
  assert.ok(before.aborted, "the signal of before was not aborted");
  await shown((value) => value.disks[0]?.closing === undefined, "no closing");
  assert.equal(opened.untilClosing().aborted, false, "no new signal after busy");
  const again = await disks.open(volume);
  assert.equal(again.kind, "opened");
  assert.equal(again.opening, opened.opening);
  await again.folder.close();
});

await check("done", async () => {
  await opened.folder.close();
  const result = await disks.eject(attachment);
  assert.equal(result.kind, "done", `${result.kind} ${result.reason ?? ""}`);
  await shown((value) => canBeTakenOut(value, attachment) === result.eject, "free to take out");
});

await opened?.folder?.close();
stop();
console.log(failed === 0 ? "PASS: 0 failed" : `FAIL: ${failed} failed`);
process.exitCode = failed === 0 ? 0 : 1;
