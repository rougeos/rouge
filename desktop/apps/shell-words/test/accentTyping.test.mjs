// The keys of the accent menu's pretend field (T2699).
import assert from "node:assert/strict";
import test from "node:test";
import { chosen, typed } from "../src/accentTyping.ts";

const START = { text: "caf", held: undefined, marked: undefined };

/** Types the keys in turn. "e*" is e held until it repeats. */
function after(keys, opensMenu = true, from = START) {
  return keys.reduce((typing, key) => {
    const isHeld = key.length > 1 && key.endsWith("*");
    return typed(typing, isHeld ? key.slice(0, -1) : key, isHeld, opensMenu);
  }, from);
}

test("a held letter opens the menu once, and a number takes an accent", () => {
  const open = after(["e", "e*", "e*"]);
  assert.equal(open.text, "cafe");
  assert.equal(open.held, "e");
  const taken = after(["2"], true, open);
  assert.equal(taken.text, "café");
  assert.equal(taken.held, undefined);
});

test("a click takes an accent", () => {
  assert.equal(chosen(after(["e", "e*"]), 2).text, "cafê");
});

test("the arrows move and Return takes", () => {
  assert.equal(after(["e", "e*", "ArrowRight", "ArrowRight", "Enter"]).text, "café");
  assert.equal(after(["e", "e*", "ArrowLeft", "Enter"]).text, "cafę");
  assert.equal(after(["e", "e*", "Enter"]).text, "cafe");
});

test("Escape, and typing on, keep the plain letter", () => {
  assert.equal(after(["e", "e*", "Escape"]).text, "cafe");
  const on = after(["e", "e*", " "]);
  assert.equal(on.text, "cafe ");
  assert.equal(on.held, undefined);
});

test("a letter still down after a choice opens nothing again", () => {
  for (const choice of ["1", "Escape"]) {
    const now = after(["e", "e*", choice, "e*"]);
    assert.equal(now.held, undefined, choice);
    assert.equal(now.text.length, 4, choice);
  }
});

test("a second letter held has a menu of its own", () => {
  const now = after(["e", "e*", "a", "a*"]);
  assert.equal(now.held, "a");
  assert.equal(now.text, "cafea");
});

test("where a held letter repeats, it repeats and opens nothing", () => {
  const now = after(["e", "e*", "e*", "e*"], false);
  assert.equal(now.text, "cafeeee");
  assert.equal(now.held, undefined);
});

test("an accent key then a letter gives the accented letter, in both ways", () => {
  for (const opensMenu of [true, false]) {
    assert.equal(after(["'", "e"], opensMenu).text, "café");
    assert.equal(after(["`", "a"], opensMenu).text, "cafà");
    assert.equal(after(["^", "o"], opensMenu).text, "cafô");
    assert.equal(after(["\"", "U"], opensMenu).text, "cafÜ");
    assert.equal(after(["~", "n"], opensMenu).text, "cafñ");
  }
});

test("an accent key waits, and can be left", () => {
  assert.equal(after(["'"]).text, "caf");
  assert.equal(after(["'"]).accentKey, "'");
  assert.equal(after(["'", " "]).text, "caf´");
  assert.equal(after(["\"", "\""]).text, "caf¨");
  assert.equal(after(["'", "t"]).text, "caf´t");
  assert.equal(after(["'", "Backspace"]).text, "caf");
  assert.equal(after(["'", "Escape", "e"]).text, "cafe");
});

test("a letter held after its accent key opens nothing over the accented one, and repeats where that is chosen", () => {
  assert.equal(after(["'", "e", "e*"]).held, undefined);
  assert.equal(after(["'", "e", "e*"]).text, "café");
  assert.equal(after(["'", "e", "e*"], false).text, "cafée");
});
