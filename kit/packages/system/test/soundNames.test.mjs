// The name of a sound output or input as it is shown (src/soundNames.ts, T2492), from what the helper
// writes. Its words in another language are checked in the menu (desktop/apps/shell-controls/test/sound_menu.py).
// Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { sound, soundDeviceName } from "../src/index.ts";

const [OPEN, CLOSE] = ["\u2068", "\u2069"];

/** The name shown for a device that the helper writes so. */
function shown(json) {
  const [device] = sound.devices.read({ outputs: [{ id: 1, isDefault: false, ...json }], inputs: [] }, 0).outputs;
  const name = soundDeviceName(device);
  const output = soundDeviceName(sound.output.read({ isPresent: true, ...json }, 0));
  assert.equal(output && String(output), name && String(name), "the output in use has the list's name");
  return name && String(name);
}

test("each kind has its word, whatever the name", () => {
  const words = {
    "headphones": "Headphones", "line-out": "Line Out", "speakers": "Speakers", "digital-output": "Digital Output",
    "digital-input": "Digital Input", "microphone": "Microphone", "headset-microphone": "Headset Microphone",
    "line-in": "Line In", "screen": "Screen", "built-in": "Built-in Audio",
  };
  for (const [kind, word] of Object.entries(words)) {
    assert.equal(shown({ name: "x", kind, number: null }), word);
    assert.equal(shown({ name: null, kind, number: null }), word);
  }
});

test("the second of a kind has its number, and the first has none", () => {
  assert.equal(shown({ name: "Headphones", kind: "headphones", number: null }), "Headphones");
  assert.equal(shown({ name: "Headphones 2", kind: "headphones", number: 2 }), "Headphones 2");
  assert.equal(shown({ name: "Microphone 11", kind: "microphone", number: 11 }), "Microphone 11");
  assert.equal(shown({ name: "Headphones", kind: "headphones", number: 1 }), "Headphones");
});

test("a name of its own is shown as it came, any number in it, also one that is a kind's word", () => {
  assert.equal(shown({ name: "Speakers", kind: null, number: null }), `${OPEN}Speakers${CLOSE}`);
  assert.equal(shown({ name: "DELL U2720Q", kind: null, number: null }), `${OPEN}DELL U2720Q${CLOSE}`);
  assert.equal(shown({ name: "DELL U2720Q 2", kind: null, number: 2 }), `${OPEN}DELL U2720Q 2${CLOSE}`);
  assert.equal(shown({ name: "DELL U2720Q" }), `${OPEN}DELL U2720Q${CLOSE}`, "from a helper that writes neither");
});

test("a kind that is not known shows the name as it came", () => {
  for (const kind of ["a-kind-of-later", "Headphones", "toString", "", 7, {}]) {
    assert.equal(shown({ name: "Rear Panel 2", kind, number: 2 }), `${OPEN}Rear Panel 2${CLOSE}`, JSON.stringify(kind));
  }
});

test("with neither a name nor a kind there is nothing to show", () => {
  assert.equal(shown({ name: null, kind: null, number: null }), undefined);
  assert.equal(shown({ name: "", kind: "a-kind-of-later", number: 2 }), undefined);
});
