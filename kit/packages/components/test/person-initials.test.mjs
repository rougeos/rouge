// The letters that stand for a person, for names as people write them.
import assert from "node:assert/strict";
import { test } from "node:test";
import { initialsOf } from "../src/personInitials.ts";

const CASES = {
  "the first two words": [["Maya Okafor", "MO"], ["cher", "C"], ["Ana  Maria Lopez", "AM"], ["  Theo\tLindqvist ", "TL"]],
  "a bracket or a quote holds an aside": [
    ["Developer (TEST/dev image)", "D"], ["Maria (Mia) Rossi", "MR"], ["Maria \"Mia\" Rossi", "MR"], ["Maria “Mia” Rossi", "MR"],
    ["Maria «Mia» Rossi", "MR"], ["Maria [work] Rossi", "MR"], ["Li Wei（工作）", "LW"], ["Ann (the (other) one) Lee", "AL"],
  ],
  "a name that is all aside, or a bracket left open": [["(Maria Rossi)", "MR"], ["\"Mia\"", "M"], ["Developer (TEST", "DT"]],
  "a slash, a dash, a dot, other signs": [
    ["Ann/Bob", "AB"], ["Maria - Rossi", "MR"], ["Maria — Rossi", "MR"], ["Jean-Luc Picard", "JP"], ["Jean-Luc", "J"],
    ["J.R. Tolkien", "JR"], ["Rossi, Maria", "RM"], ["Tom & Ann", "TA"], ["O'Brien", "O"], ["'Mia' Rossi", "MR"],
  ],
  "other alphabets": [
    ["Анна Петрова", "АП"], ["Ελένη Παπαδοπούλου", "ΕΠ"], ["山田太郎", "山"], ["山田 太郎", "山太"], ["김 민준", "김민"],
    ["محمد علي", "م\u200cع"], ["דוד כהן", "דכ"], ["राम कुमार", "राकु"], ["ნინო ბერიძე", "ნბ"], ["ß Straße", "ßS"],
    ["e\u0301mile zola", "E\u0301Z"],
  ],
  "emoji, digits, and no letter at all": [
    ["🦊 Fox", "F"], ["Mia 🌸 Rossi", "MR"], ["Mia🌸", "M"], ["🦊", "🦊"], ["👩‍🚀 🐶", "👩‍🚀"], ["🇫🇷", "🇫🇷"],
    ["User 2", "U2"], ["42", "4"], ["()", ""], ["—", ""], ["", ""],
  ],
};

for (const [title, cases] of Object.entries(CASES))
  test(`initials: ${title}`, () => {
    for (const [name, letters] of cases) assert.equal(initialsOf(name), letters, JSON.stringify(name));
  });
