import assert from "node:assert/strict";
import { test } from "node:test";
import { workMs } from "../../../tests/bench/app_frame_work.mjs";

test("the app frame bench adds a commit's parts once, inside the commit", () => {
  // A commit of 10 ms with its view, layout, text and apply inside it, then 9 ms of other steps.
  const ms = { commit: 10, view: 3, layout: 4, text: 2, apply: 1, paint: 5, upload: 1, record: 2, submit: 1 };
  const frame = Object.fromEntries(Object.entries(ms).map(([step, value]) => [step, value * 1e6]));
  assert.equal(workMs(frame), 19);
});
