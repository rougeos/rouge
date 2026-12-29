// What is said after a wrong password where another one was set (T2499): on the person's clock, for each way
// that the account service has a word for, and for a name or a time that is not as one expects.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const MODULE = fileURLToPath(new URL("../src/changedPassword.ts", import.meta.url));
/** A Tuesday. */
const NOW = "2026-12-29T12:00:00Z";
const at = text => Date.parse(text) / 1000;

/** What is said for each of these, in a process with the person's formats. */
const said = (sets, { formats = "en_US.UTF-8", now = NOW } = {}) => JSON.parse(execFileSync(process.execPath, ["--input-type=module", "-e", `
  const { changedPasswordMessage } = await import(${JSON.stringify(MODULE)});
  const sets = JSON.parse(process.argv[1]);
  process.stdout.write(JSON.stringify(sets.map(set => String(changedPasswordMessage(set, new Date(${JSON.stringify(now)}))))));
`, JSON.stringify(sets)], { env: { ...process.env, LANGUAGE: "", LANG: "en_US.UTF-8", LC_ALL: formats, TZ: "UTC" }, encoding: "utf8" }));

test("each way has its sentence, and one that is not known says that a new password was set", () => {
  const time = at("2026-12-28T14:05:00Z");
  assert.deepEqual(said([{ how: "administrator", time, by: "Eve" }, { how: "recoveryKey", time }, { how: "repair", time }, { how: "unknown", time }]), [
    "Your password was changed by Eve on Monday at 2:05 PM.",
    "Your password was changed with the recovery key on Monday at 2:05 PM.",
    "Your password was changed in a repair of the account on Monday at 2:05 PM.",
    "A new password was set on Monday at 2:05 PM.",
  ]);
  assert.deepEqual(said([{ how: "administrator", time, by: "Eve" }], { formats: "en_GB.UTF-8" }), ["Your password was changed by Eve on Monday at 14:05."]);
});

test("a day's name is said while it is one day alone, and from then on the date", () => {
  const eve = text => ({ how: "administrator", time: at(text), by: "Eve" });
  assert.deepEqual(said([eve(NOW), eve("2026-12-23T12:00:01Z"), eve("2026-12-23T12:00:00Z"), eve("2026-01-01T00:00:00Z")]), [
    "Your password was changed by Eve on Tuesday at 12:00 PM.",
    "Your password was changed by Eve on Wednesday at 12:00 PM.",
    "Your password was changed by Eve on December 23.",
    "Your password was changed by Eve on January 1.",
  ]);
  // The year where it is another one, and never beside a day's name.
  assert.deepEqual(said([eve("2026-12-28T14:05:00Z"), eve("2026-12-23T12:00:00Z")], { now: "2027-01-01T12:00:00Z" }), [
    "Your password was changed by Eve on Monday at 2:05 PM.",
    "Your password was changed by Eve on December 23, 2026.",
  ]);
});

test("a time that cannot be is not said: one to come, one of a clock that was not set, and none", () => {
  const ways = [["administrator", "Your password was changed by Eve."], ["recoveryKey", "Your password was changed with the recovery key."],
    ["repair", "Your password was changed in a repair of the account."], ["unknown", "A new password was set."]];
  for (const time of [at(NOW) + 1, at("2099-01-01T00:00:00Z"), Number.MAX_SAFE_INTEGER, 0, at("2025-12-31T23:59:59Z"), undefined]) {
    assert.deepEqual(said(ways.map(([how]) => ({ how, time, by: "Eve" }))), ways.map(([, sentence]) => sentence), `${time}`);
  }
});

test("a long name is cut between what a person sees as letters, and one of another direction stands by itself", () => {
  const by = name => said([{ how: "administrator", by: name }])[0].replace(/^Your password was changed by (.*)\.$/su, "$1");
  assert.equal(by("a".repeat(24)), "a".repeat(24));
  assert.equal(by("a".repeat(25)), `${"a".repeat(23)}…`);
  assert.equal(by("Bartholomew Montgomery I Featherstonehaugh"), "Bartholomew Montgomery…");
  // A family is one letter of eleven, and so is an e with two marks.
  const [family, marked] = ["👨‍👩‍👧‍👦", "e\u0301\u0323"];
  assert.equal(by(family.repeat(256)), `${family.repeat(23)}…`);
  assert.equal(by(marked.repeat(24)), marked.repeat(24));
  assert.equal(by("\u202Eעלי\u202C"), "\u2068עלי\u2069");
  assert.equal(by("{name} <b>"), "{name} <b>");
});
