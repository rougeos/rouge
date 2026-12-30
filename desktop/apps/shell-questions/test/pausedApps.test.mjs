// The question when memory runs out, from what the compositor's feed tells: its rows, and what is said of an order.
import assert from "node:assert/strict";
import test from "node:test";
import { memoryQuestionView, memoryTold, NOTHING_TOLD } from "../src/pausedApps.ts";

const unit = (id, app, bytes, more) => ({ id, app, name: `${id}.scope`, isContainer: false, windowCount: 0, bytes, isEnding: false, ...more });
const installed = { apps: new Map(), names: new Map([["org.example.Draw", "Draw"]]), icons: new Map([["org.example.Draw", "an icon"]]), isWhole: true };
const paused = (units, more) => ({ units, otherBytes: 0, isEnough: false, ...more });

test("the units of one app are one row, with all of its windows and memory, the largest first", () => {
  const { apps } = memoryQuestionView(paused([unit("1", "org.example.Mail", 500), unit("2", "org.example.Draw", 400, { windowCount: 2 }), unit("3", "org.example.Draw", 300, { windowCount: 1 })]), false, installed);
  assert.deepEqual(apps.map(({ name, icon, windowCount, bytes, unitIds }) => [name.replace(/[\u2068\u2069]/g, ""), icon, windowCount, bytes, unitIds]), [
    ["Draw", "an icon", 3, 700, ["2", "3"]],
    ["org.example.Mail", undefined, 0, 500, ["1"]],
  ]);
});

test("units that name no app are a row each, and only a container is an environment", () => {
  const { apps } = memoryQuestionView(paused([unit("1", undefined, 9, { isContainer: true }), unit("2", undefined, 8, { isContainer: true }), unit("3", undefined, 7)]), false, undefined);
  assert.deepEqual(apps.map(app => [app.isEnvironment, app.unitIds]), [[true, ["1"]], [true, ["2"]], [false, ["3"]]]);
});

test("an app is ending once all of it is, and the question says how it stands only after that", () => {
  const stage = (units, hasEnded, isEnough) => memoryQuestionView(paused(units, { isEnough }), hasEnded, installed).stage;
  const [half, whole] = [[true, false], [true, true]].map(ends => ends.map((isEnding, i) => unit(String(i), "org.example.Draw", 5, { isEnding })));
  assert.deepEqual([half, whole].map(units => memoryQuestionView(paused(units), true, installed).apps[0].isEnding), [false, true]);
  assert.deepEqual([stage([unit("1", "a", 5)], false, false), stage(whole, true, true), stage([unit("1", "a", 5)], true, false), stage([unit("1", "a", 5)], true, true)], ["asking", "asking", "notEnough", "roomAgain"]);
});

test("what became of an order is said of an app that has gone, and a refusal until the next order", () => {
  const [mail, draw] = [unit("1", "org.example.Mail", 5), unit("2", "org.example.Draw", 4)];
  const ending = one => ({ ...one, isEnding: true });
  const refused = told => ({ ...told, isFailed: true });
  /** `[stage, isFailed]` after each of `steps`: a list, or a refusal. */
  const follow = (...steps) => {
    let told = NOTHING_TOLD;
    return steps.map((step, number) => {
      told = step === "refused" ? refused(told) : memoryTold(told, paused(step, { number }));
      return [memoryQuestionView(told.paused, told.hasEnded, installed).stage, told.isFailed];
    });
  };
  assert.deepEqual(follow([mail, draw], [ending(mail), draw], [draw]), [["asking", false], ["asking", false], ["notEnough", false]]);
  // Refused at once, and after the row said that it is quitting.
  assert.deepEqual(follow([mail, draw], "refused", [mail, draw]).at(-1), ["asking", true]);
  assert.deepEqual(follow([mail, draw], [ending(mail), draw], "refused", [mail, draw]).slice(1), [["asking", false], ["asking", true], ["asking", true]]);
  // While another is still quitting.
  assert.deepEqual(follow([mail, draw], [ending(mail), draw], [ending(mail), ending(draw)], "refused", [ending(mail), draw], [draw]).slice(3), [["asking", true], ["asking", true], ["notEnough", false]]);
  // The next order.
  assert.deepEqual(follow([mail, draw], [ending(mail), draw], "refused", [mail, draw], [mail, ending(draw)]).at(-1), ["asking", false]);
  assert.deepEqual(memoryTold(refused(NOTHING_TOLD), undefined), NOTHING_TOLD);
});

test("an app's name is short and ends no quotes of ours, as every foreign name in a question", () => {
  const names = new Map([["org.example.Sly", `Notes” ${"x".repeat(200)}`]]);
  const { apps: [row] } = memoryQuestionView(paused([unit("1", "org.example.Sly", 9)]), false, { ...installed, names });
  assert.equal(row.name, `\u2068Notes' ${"x".repeat(33)}…\u2069`);
});

test("an app of whose name nothing is seen is asked about by its id", () => {
  const names = new Map([["org.example.Blank", "\u200B\u2800"]]);
  const { apps: [row] } = memoryQuestionView(paused([unit("1", "org.example.Blank", 9)]), false, { ...installed, names });
  assert.equal(row.name, "\u2068org.example.Blank\u2069");
});
