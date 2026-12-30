// The names a web profile takes (src/profile.ts). The native side judges them the same way
// (crates/web/src/line/message_tests.rs).
import { test } from "node:test";
import assert from "node:assert/strict";
import { profile } from "../src/profile.ts";

test("a name of a to z, digits, - and _ is taken", () => {
  for (const name of ["default", "work", "a", "0", "a-b_c", "x".repeat(64)]) {
    assert.equal(profile(name).id, name);
  }
});

test("a name that could leave the engine's folder or be another's is refused", () => {
  const refused = ["", "x".repeat(65), ".", "..", "a.b", "a/b", "../a", "a\\b", ":1", "-a", "_a", "a b", "a\n", "a\0", "é", "Work", "wORK"];
  for (const name of refused) {
    assert.throws(() => profile(name), TypeError, JSON.stringify(name));
  }
});
