// When stopping an environment asks first, and what it counts (T3016).
import assert from "node:assert/strict";
import { test } from "node:test";
import { endsSomething, whatStops } from "../src/environmentStop.ts";

const environment = (sessions) => ({ id: "a", sessions: Array.from({ length: sessions }, () => ({})) });
const app = (name, linked, isRunning) => ({ id: name, name, linked, isRunning });

test("open shells and the open apps whose commands run there are counted", () => {
  const ending = whatStops(environment(2), "ready", [
    app("Open", ["a", "b"], true),
    app("Unknown", ["a"], undefined),
    app("Closed", ["a"], false),
    app("Elsewhere", ["b", "a"], true),
  ]);
  assert.deepEqual(ending, { shells: 2, apps: ["Open", "Unknown"] });
  assert.equal(endsSomething(ending), true);
});

test("with nothing to end there is no question", () => {
  assert.equal(endsSomething(whatStops(environment(0), "ready", [app("Closed", ["a"], false)])), false);
  assert.equal(endsSomething(whatStops(environment(0), "unsupported", [])), false);
  assert.equal(endsSomething(whatStops(environment(1), "unsupported", [])), true);
});

test("links that cannot be read do not count as none", () => {
  for (const status of ["loading", "failed", "refused", "unavailable"]) {
    assert.equal(endsSomething(whatStops(environment(0), status, [])), true);
  }
});
