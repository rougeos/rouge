// The names in the dialog of a disk that cannot be ejected.
import assert from "node:assert/strict";
import test from "node:test";
import { DiskText } from "@rouge-kit/system/disks";
import { diskSaid, diskUsers, isListed, programLabel } from "../src/diskHolders.ts";

const long = `Atlas” ${"x".repeat(200)}`;
const short = `\u2068Atlas' ${"x".repeat(33)}…\u2069`;
const held = (...who) => ({ holders: who.map(who => ({ who })), isNotWhole: false });
const names = { "org.example.Sly": long, "org.example.Blank": "\u200B" };
const appOf = id => ({ name: names[id] });
const bare = text => String(text).replace(/[\u2068\u2069]/g, "");

test("apps and programs that hold it are named short, and an app with nothing to see by its id", () => {
  const { apps, programs } = diskUsers(held({ app: "org.example.Sly" }, { app: "org.example.Blank" }, { program: long }), [], appOf);
  assert.deepEqual(apps.map(app => app.name), [short, "\u2068org.example.Blank\u2069"]);
  assert.deepEqual(programs, [short]);
});

test("a program of whose name nothing is seen stands in the list, as one with no name", () => {
  const users = diskUsers(held({ program: "\u200B\u2800" }), [], appOf);
  assert.deepEqual(users.programs, [undefined]);
  assert.equal(isListed(users), true);
  assert.equal(isListed(diskUsers(held({ program: "cp" }), [], appOf)), false);
  assert.equal(bare(programLabel(undefined)), "A program with no name");
});

test("the disk's name is short too, and one with nothing to see is a disk with no name", () => {
  const disk = text => ({ name: new DiskText(text, true), kind: "optical", size: 1000, number: 1 });
  assert.equal(bare(diskSaid(disk(long))), bare(short));
  assert.equal(bare(diskSaid(disk("\u200B"))), "Disc");
});
