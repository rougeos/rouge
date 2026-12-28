// The row's places for apps that say the same id, or none (T2208).
import assert from "node:assert/strict";
import test from "node:test";
import { switchItems } from "../src/switchItems.ts";

const app = id => ({ id, isStuck: false, isAsking: false });

test("two apps of the same id have a place and a key each", () => {
  const keys = switchItems([app("a"), app("b"), app("a")], undefined, "Unnamed App").map(i => i.key);
  assert.equal(keys.length, 3);
  assert.equal(new Set(keys).size, 3, JSON.stringify(keys));
  assert.equal(keys[0], "a");
});

test("an app with no id has a name, and two of them a key each", () => {
  const items = switchItems([app(""), app("")], undefined, "Unnamed App");
  assert.deepEqual(items.map(i => i.name), ["Unnamed App", "Unnamed App"]);
  assert.notEqual(items[0].key, items[1].key);
});
