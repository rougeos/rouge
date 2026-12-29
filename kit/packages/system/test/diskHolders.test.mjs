// The look at who holds a disk (diskHolders.ts): its line read, and the folders that the helper is
// given, with a stand-in for the helper.
//
//     node --test packages/system/test/diskHolders.test.mjs
import assert from "node:assert/strict";
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { diskHoldersOf, readDiskHolders } from "../src/diskHolders.ts";

test("each kind of holder is read, and a look that stopped early is not whole", () => {
  const line = JSON.stringify({
    holders: [{ app: "org.example.Code", environment: "9c1e44" }, { environment: "9c1e44" }, { program: "rsync" }, { not_known: true }],
    not_whole: "time",
  });
  assert.deepEqual(readDiskHolders(line), {
    holders: [{ who: { app: "org.example.Code", environment: "9c1e44" } }, { who: { environment: "9c1e44" } }, { who: { program: "rsync" } }, { who: { isNotKnown: true } }],
    isNotWhole: true,
  });
  assert.throws(() => readDiskHolders("{}"));
});

test("the helper is given the open volumes' folders of that disk alone, and a failed look is no empty answer", async (t) => {
  const folder = mkdtempSync(join(import.meta.dirname, ".holders-"));
  t.after(() => rmSync(folder, { recursive: true }));
  const file = join(folder, "state.json");
  const volume = (id, more) => ({ volume: id, number: 1, size: 1, state: "closed", ...more });
  const disk = (attachment, volumes) => ({ attachment, number: 1, kind: "stick", size: 1, volumes });
  writeFileSync(file, JSON.stringify({
    version: 1, written: 1, ejected: [], vanished: [],
    disks: [disk("a", [volume("a-p1", { state: "open", opening: 2, folder: "/run/media/ann/one" }), volume("a-p2")]), disk("b", [volume("b-p1", { state: "open", opening: 3, folder: "/run/media/ann/other" })])],
  }));
  const helper = join(folder, "helper");
  writeFileSync(helper, '#!/bin/sh\nprintf \'{"holders":[{"program":"%s"}]}\\n\' "$*"\n');
  chmodSync(helper, 0o700);
  assert.deepEqual(await diskHoldersOf("a", file, helper), { holders: [{ who: { program: "holders /run/media/ann/one" } }], isNotWhole: false });
  assert.deepEqual(await diskHoldersOf("gone", file, helper), { holders: [], isNotWhole: false });
  writeFileSync(helper, "#!/bin/sh\nexit 1\n");
  await assert.rejects(diskHoldersOf("a", file, helper));
  await assert.rejects(diskHoldersOf("a", join(folder, "none.json"), helper));
});
