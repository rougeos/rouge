// Which apps the dock shows, in what order, and how each is (T780).
import assert from "node:assert/strict";
import test from "node:test";
import { dockRow, minimizedWindows } from "../src/dockRow.ts";

const installed = (...ids) => ({
  apps: new Map(ids.map(id => [id, { id, isUnlisted: id.startsWith("helper") }])),
  names: new Map(ids.map(id => [id, id.toUpperCase()])),
  icons: new Map(),
  isWhole: true,
});
const state = (appId, condition = "open", windows = 1) => ({ key: `key-${appId}`, appId, program: undefined, claimed: undefined, windows, condition });
const row = (...args) => dockRow(...args, []).map(({ id, condition }) => [id, condition]);

test("the kept apps in their order, then the others that run in the order they came", () => {
  assert.deepEqual(
    row(["b", "a"], installed("a", "b", "c", "d"), [state("d"), state("a"), state("c")], undefined),
    [["b", "closed"], ["a", "running"], ["d", "running"], ["c", "running"]],
  );
});

test("with nothing told of the apps, the kept ones stay and none is said to run", () => {
  assert.deepEqual(row(["a", "b"], installed("a", "b", "c"), [], undefined), [["a", "closed"], ["b", "closed"]]);
});

test("a kept app that is not installed is not drawn, unless it runs", () => {
  assert.deepEqual(row(["gone", "a"], installed("a"), [], undefined), [["a", "closed"]]);
  assert.deepEqual(row(["gone", "a"], installed("a"), [state("gone")], undefined), [["gone", "running"], ["a", "closed"]]);
});

test("a kept app that was removed and goes on with no window is not drawn; how it ended is still told (T2850)", () => {
  assert.deepEqual(row(["gone"], installed(), [state("gone", "open", 0)], undefined), []);
  assert.deepEqual(row(["gone"], installed(), [state("gone", "quitUnexpectedly", 0)], undefined), [["gone", "ended"]]);
});

test("each condition as the dock shows it, how an app ended too, kept or not", () => {
  const all = ["open", "opening", "takingLong", "notAnswering", "quitUnexpectedly", "couldNotOpen", "couldNotAsk", "changedMeanwhile"];
  assert.deepEqual(row([], installed(...all), all.map(each => state(each, each)), undefined),
    [["open", "running"], ["opening", "starting"], ["takingLong", "late"], ["notAnswering", "stuck"], ["quitUnexpectedly", "ended"], ["couldNotOpen", "unopened"], ["couldNotAsk", "unasked"], ["changedMeanwhile", "changed"]]);
  assert.deepEqual(row(["a"], installed("a", "helper"), [state("a", "quitUnexpectedly", 0), state("helper", "couldNotOpen", 0)], undefined), [["a", "ended"], ["helper", "unopened"]]);
});

test("whether an app is a part of the system is the installed apps' word; one that is not installed is none", () => {
  const apps = { ...installed("a", "b"), apps: new Map([["a", { isSystem: true, isUnlisted: false }], ["b", { isSystem: false, isUnlisted: false }]]) };
  assert.deepEqual(dockRow(["a", "b", "gone"], apps, [state("gone")], undefined, []).map(({ id, isSystem }) => [id, isSystem]), [["a", true], ["b", false], ["gone", false]]);
});

test("with no window, an app is there only if the launcher lists it; a program that is no app never is", () => {
  assert.deepEqual(row([], installed("a", "helper"), [state("a", "open", 0), state("helper", "open", 0), state("unknown", "open", 0)], undefined), [["a", "running"]]);
  assert.deepEqual(row([], installed("helper"), [state("helper"), state(undefined)], undefined), [["helper", "running"]]);
});

test("the app in front is the one whose window has the keyboard; a name falls back to the id", () => {
  const [a, b] = dockRow(["a", "x"], installed("a"), [state("a"), state("x")], state("x"), []);
  assert.deepEqual([a.isInFront, b.isInFront, a.name, b.name], [false, true, "A", "x"]);
});

test("each app has its own windows, in the order told; those of a program that is no app are nobody's (T2390)", () => {
  const window = (number, app) => ({ window: number, app, title: "", isInFront: false });
  const told = [window(3, { id: "b" }), window(1, { id: "a" }), window(7, { program: 4 }), window(2, { id: "b" })];
  const apps = dockRow(["a", "c"], installed("a", "b", "c"), [state("a"), state("b", "open", 2)], undefined, told);
  assert.deepEqual(apps.map(({ id, windows }) => [id, windows.map(w => w.window)]), [["a", [1]], ["c", []], ["b", [3, 2]]]);
});

test("the minimized windows, the one that came last at the end, each by its title or its app (T2390)", () => {
  const window = (number, app, title, isMinimized = true) => ({ window: number, app, title, isInFront: false, isMinimized, isComing: false });
  const icon = { path: "/icons/a" };
  const known = { ...installed("a", "b"), icons: new Map([["a", icon]]) };
  const told = [window(9, { id: "a" }, "Open", false), { ...window(3, { id: "b" }, " "), picture: [48, 30] }, window(7, { program: 4 }, "Loose"), window(5, { program: 6 }, ""), window(2, { id: "a" }, "Plans")];
  assert.deepEqual(minimizedWindows(known, told), [
    { window: 2, name: "Plans", icon, picture: undefined, isComing: false }, { window: 5, name: "Window", icon: undefined, picture: undefined, isComing: false }, { window: 7, name: "Loose", icon: undefined, picture: undefined, isComing: false },
    { window: 3, name: "B", icon: undefined, picture: [48, 30], isComing: false },
  ]);
});

test("one that stays running with no window does not run while it has none: no dot, no Quit, and no icon unless kept (T2754)", () => {
  const apps = { ...installed("files", "chat"), apps: new Map([["files", { isUnlisted: false, staysWithoutWindow: true }], ["chat", { isUnlisted: false, staysWithoutWindow: false }]]) };
  const none = [state("files", "open", 0), state("chat", "open", 0)];
  assert.deepEqual(row(["files"], apps, none, undefined), [["files", "closed"], ["chat", "running"]]);
  assert.deepEqual(row([], apps, none, undefined), [["chat", "running"]]);
  assert.deepEqual(row([], apps, [state("files")], undefined), [["files", "running"]]);
  // It opening, hanging or having failed is still said.
  assert.deepEqual(["opening", "notAnswering", "couldNotOpen"].map(c => row(["files"], apps, [state("files", c, 0)], undefined)[0][1]), ["starting", "stuck", "unopened"]);
});
