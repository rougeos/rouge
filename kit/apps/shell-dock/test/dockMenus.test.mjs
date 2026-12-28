// What an app's menu in the dock offers, by how the app is (T780).
import assert from "node:assert/strict";
import test from "node:test";
import { appMenu, appStateText } from "../src/dockMenus.ts";

const values = (condition, isKept = true) => appMenu({ name: "Notes", isKept }, condition).flatMap(e => ("value" in e ? [e.value] : []));

test("one that opens or hangs offers Force Quit and not Open; one that ended by a fault Dismiss too", () => {
  assert.deepEqual(["closed", "running", "starting", "late", "stuck", "ended", "unopened"].map(c => values(c)),
    [["open", "keep"], ["open", "keep"], ["quit", "keep"], ["quit", "keep"], ["quit", "keep"], ["open", "dismiss", "keep"], ["open", "dismiss", "keep"]]);
});

test("the first line of such a one says how it is, and Keep in Dock is checked while it is kept", () => {
  assert.equal(appMenu({ name: "Notes", isKept: true }, "stuck")[0].group, "Notes is not answering");
  assert.deepEqual(["ended", "unopened"].map(c => appMenu({ name: "Notes", isKept: true }, c)[0].group), ["Notes quit unexpectedly", "Notes could not open"]);
  assert.deepEqual([true, false].map(isKept => appMenu({ name: "Notes", isKept }, "closed").at(-1).isChecked), [true, false]);
});

test("nothing is said of one that does not run", () => {
  assert.equal(appStateText("Notes", "closed"), undefined);
  assert.notEqual(appStateText("Notes", "running"), undefined);
});
