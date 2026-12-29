// The rows of the question when memory runs out, from the units that the compositor's feed tells of.
import assert from "node:assert/strict";
import test from "node:test";
import { memoryQuestionView } from "../src/pausedApps.ts";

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
