// What an app's menu in the dock offers, by how the app is (T780).
import assert from "node:assert/strict";
import test from "node:test";
import { appMenu, appStateText } from "../src/dockMenus.ts";

const values = (condition, isKept = true, windows = []) => appMenu({ name: "Notes", isKept, windows }, condition).flatMap(e => ("value" in e ? [e.value] : []));

test("one that opens or hangs offers Force Quit and not Open; one that ended by a fault Dismiss too", () => {
  assert.deepEqual(["closed", "running", "starting", "late", "stuck"].map(c => values(c)), [["open", "keep"], ["open", "keep"], ["quit", "keep"], ["quit", "keep"], ["quit", "keep"]]);
  assert.deepEqual(["ended", "unopened", "unasked", "changed"].map(c => values(c)), Array(4).fill(["open", "dismiss", "keep"]));
});

test("the first line of such a one says how it is, and Keep in Dock is checked while it is kept", () => {
  assert.equal(appMenu({ name: "Notes", isKept: true, windows: [] }, "stuck")[0].group, "Notes is not answering");
  assert.deepEqual(["ended", "unopened", "unasked", "changed"].map(c => appMenu({ name: "Notes", isKept: true, windows: [] }, c)[0].group),
    ["Notes quit unexpectedly", "Notes could not open", "Notes could not ask what it may do", "Notes changed while you were asked about it"]);
  assert.deepEqual([true, false].map(isKept => appMenu({ name: "Notes", isKept, windows: [] }, "closed").at(-1).isChecked), [true, false]);
});

test("one that runs offers its windows in place of Open, the one in front checked; one that hangs does not (T2390)", () => {
  const windows = [{ window: 12, title: "Plans", isInFront: true }, { window: 4, title: " ", isInFront: false, isMinimized: true }, { window: 9, title: "\u{1f600}".repeat(61), isInFront: false }];
  assert.deepEqual(values("running", true, windows), ["window:12", "window:4", "window:9", "keep"]);
  assert.deepEqual(values("stuck", true, windows), ["quit", "keep"]);
  const lines = appMenu({ name: "Notes", isKept: true, windows }, "running").slice(0, 3);
  assert.deepEqual(lines.map(l => l.isChecked), [true, false, false]);
  // One with no title goes by the app's name, a minimized one says so, and a long one is cut between characters.
  assert.deepEqual(lines.map(l => l.label.message ?? l.label), ["Plans", "{$_0} (minimized)", `${"\u{1f600}".repeat(59)}…`]);
});

test("nothing is said of one that does not run", () => {
  assert.equal(appStateText("Notes", "closed"), undefined);
  assert.notEqual(appStateText("Notes", "running"), undefined);
});
