// What the compositor is told of the apps that may be pictured (sayPictured.ts).
//
//     node --test apps/shell/test/sayPictured.test.mjs
import assert from "node:assert/strict";
import test from "node:test";
import { sayPictured } from "../src/sayPictured.ts";

const value = (...ids) => ({ kind: "value", value: new Set(ids) });

test("all of them at first, then what is new, and what is no more before it", () => {
  const said = [];
  const told = sayPictured((ids, isOn) => said.push([isOn, ...ids]));
  const after = (apps) => {
    told(apps);
    return said.splice(0);
  };
  assert.deepEqual(after({ kind: "unknown" }), []);
  assert.deepEqual(after(value()), []);
  assert.deepEqual(after(value("a.A", "b.B")), [[true, "a.A", "b.B"]]);
  assert.deepEqual(after(value("a.A", "b.B")), []);
  assert.deepEqual(after(value("b.B", "c.C", "d.D")), [[false, "a.A"], [true, "c.C", "d.D"]]);
  // The helper gone and there again: only what changed meanwhile.
  assert.deepEqual(after({ kind: "unknown" }), []);
  assert.deepEqual(after({ kind: "noService" }), []);
  assert.deepEqual(after(value("b.B", "c.C")), [[false, "d.D"]]);
  assert.deepEqual(after(value()), [[false, "b.B", "c.C"]]);
});
