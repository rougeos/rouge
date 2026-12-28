// The proof of an opening on real mounts (src/disks.ts): a volume of its own file system, a folder in
// it, a folder that is no mount, a bind mount, a parent that may not be listed, and that what was held
// keeps the volume no longer once the signal is aborted and the folder closed. Run by
// kit/tests/ci/disks-mounts.sh as root in a container that may mount, with the folder that it made:
//
//     node disksMounts.mjs FOLDER            (as root: makes nothing, unmounts FOLDER/media/held/vol)
//     node disksMounts.mjs FOLDER --person   (as a person who may not list FOLDER/media/hidden)
//
// The disk service is a stand-in: only the mounts are real.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdirSync, renameSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { holdEntries } from "@rouge-kit/fs";
import { disksAt } from "../src/disks.ts";
import { startFakeService } from "../src/testing.ts";

const [root, mode] = process.argv.slice(2);
const own = join(root, mode === "--person" ? "person" : "root");
const media = join(root, "media");
const file = join(own, "state.json");
let failed = 0;
let written = 100;
let opening = 50;

/** The state with one volume, open at `folder`; `closing`: its disk is being ejected. */
function write(folder, { closing = false } = {}) {
  const volume = {
    volume: "mounts-1-p1", number: 1, size: 1, state: closing ? "closing" : "open", opening, folder,
  };
  const disk = {
    attachment: "mounts-1", number: 1, kind: "stick", size: 1, volumes: [volume],
    ...(closing && { closing: { eject: written, asked_by: "person", written: 0 } }),
  };
  writeFileSync(`${file}.new`, JSON.stringify({ version: 1, written: ++written, disks: [disk], ejected: [], vanished: [] }));
  renameSync(`${file}.new`, file);
}

async function check(name, run) {
  try {
    await run();
    console.log(`PASS disks-mounts.${name}`);
  } catch (error) {
    failed++;
    console.log(`FAIL disks-mounts.${name}: ${error.message.replace(/\s+/g, " ")}`);
  }
}

const service = await startFakeService(
  { interface: "com.rougeos.Disks", socket: { perPerson: "disks" } }, (call) => call.answer({ opening, folder: "/" }), own,
);
const disks = disksAt({ file, socket: join(own, "disks") });

/** How opening ends for a volume whose folder is `folder`. */
async function ends(folder, kind) {
  opening++;
  write(folder);
  const result = await disks.open("mounts-1-p1");
  if (result.kind === "opened") await result.folder.close();
  assert.equal(result.kind, kind);
}

if (mode === "--person") {
  await check("parent-not-listed", async () => {
    assert.throws(() => readdirSync(join(media, "hidden")), { code: "EACCES" });
    await ends(join(media, "hidden/vol"), "opened");
  });
} else {
  await check("a-mount", () => ends(join(media, "vol"), "opened"));
  await check("inside-a-mount", () => ends(join(media, "vol/inside"), "notOpened"));
  await check("no-mount", () => ends(join(media, "plain"), "notOpened"));
  await check("nothing-there", () => ends(join(media, "gone"), "notOpened"));
  // A mount of its own, of a folder of the same device as what holds it: the root of a mount, which the
  // device's number would not tell.
  await check("bind-mount", () => {
    assert.equal(statSync(join(media, "vol/bound")).dev, statSync(join(media, "vol")).dev, "not of one device");
    return ends(join(media, "vol/bound"), "opened");
  });
  await check("held-then-let-go", async () => {
    const at = join(media, "held/vol");
    opening++;
    write(at);
    const opened = await disks.open("mounts-1-p1");
    assert.equal(opened.kind, "opened");
    const hold = await holdEntries(opened.folder, ["file"], { signal: opened.untilClosing() });
    const [entry] = hold.entries;
    assert.equal(entry.kind, "held");
    assert.throws(() => execFileSync("umount", [at], { stdio: "ignore" }), "it was not held");
    const signal = opened.untilClosing();
    write(at, { closing: true });
    const deadline = performance.now() + 30_000;
    while (!signal.aborted) {
      assert.ok(performance.now() < deadline, "no abort at closing");
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    // The hold was made with the signal, and lets go at its abort, long after it was answered.
    while ((await entry.item.isAt(opened.folder, "file")).kind !== "released") {
      assert.ok(performance.now() < deadline, "not let go");
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    await opened.folder.close();
    // The hold lets go on a thread of its own: tried for as long as the service waits.
    for (const end = performance.now() + 1000; ;) {
      try {
        execFileSync("umount", [at], { stdio: "ignore" });
        break;
      } catch (error) {
        if (performance.now() > end) throw new Error("still busy", { cause: error });
        await new Promise((resolve) => setTimeout(resolve, 20));
      }
    }
  });
  await check("kept-for-a-document", async () => {
    const at = join(media, "held/vol");
    // The check before this one unmounted it.
    execFileSync("mount", ["-o", "loop", join(root, "held.img"), at]);
    opening++;
    write(at);
    const kept = disks.keepFor(join(at, "file"));
    assert.deepEqual(await kept.held, { kind: "kept", volume: "mounts-1-p1" });
    assert.throws(() => execFileSync("umount", [at], { stdio: "ignore" }), "it was not held");
    await kept.release();
    execFileSync("umount", [at], { stdio: "ignore" });
  });
}

await service.stop();
console.log(failed === 0 ? "PASS: 0 failed" : `FAIL: ${failed} failed`);
process.exitCode = failed === 0 ? 0 : 1;
