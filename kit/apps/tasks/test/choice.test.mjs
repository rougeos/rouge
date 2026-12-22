// A choice for the owner in a task's body (src/choice.ts): the same rules as tools/task.
import { test } from "node:test";
import assert from "node:assert/strict";
import { splitChoice, lastAnswer } from "../src/choice.ts";

const at = (iso) => Date.parse(iso) / 1000;

test("a choice and its answers come out of the body; the rest stays as written", () => {
  const body = "\n## Goal\n\nPick a height.\n\n**Options:** as before\n\n## Choice\n\nHow tall\nis a row?\n\n1. 24 pt\n2. 28 pt: the default\n\nLean: 2\n\n"
    + "## Answer\n\n- 2026-12-17T09:12Z option 2: 28 pt: the default\n- 2026-12-17T09:20Z wrote: 26 pt after all\n\n## Log\n\n- 2026-12-17T09:20Z answered in writing\n";
  const { body: rest, choice } = splitChoice(body);
  assert.equal(rest, "\n## Goal\n\nPick a height.\n\n**Options:** as before\n\n## Log\n\n- 2026-12-17T09:20Z answered in writing\n");
  assert.deepEqual(choice, {
    question: "How tall\nis a row?", // two lines in the file: two lines here
    options: [{ n: 1, text: "24 pt" }, { n: 2, text: "28 pt: the default" }],
    lean: 2,
    answers: [
      { at: at("2026-12-17T09:12:00Z"), option: 2, text: "28 pt: the default", note: null },
      { at: at("2026-12-17T09:20:00Z"), option: null, text: "26 pt after all", note: null },
    ],
  });
  assert.deepEqual(lastAnswer(choice), choice.answers[1]);
});

test("no choice, or one that breaks the rules: the body as it is, drawn as Markdown", () => {
  const cases = [
    "## Goal\n\ng\n",
    "## Choice\n\nQ?\n\n1. only one\n",
    "## Choice\n\nQ?\n\nLean: 1\n",
    "## Choice\n\nQ?\n\n## Answer\n\n- 2026-12-17T09:12Z option 1: a\n",
    "## Choice\n\n1. a\n2. b\n",
    "## Choice\n\nQ?\n\n1. a\n3. b\n",
    "## Choice\n\nQ?\n\n1. a\n2. b\n\nLean: 3\n",
    "## Choice\n\nQ?\n\n1. a\n2. b\n\nsomething else\n",
    "## Choice\n\nQ?\n\n1. a\n2. b\n\n## Answer\n\n- 2026-12-17T09:12Z option 5: e\n",
    "## Choice\n\nQ?\n\n1. a\n2. b\n\n## Answer\n\n- yesterday wrote: x\n",
  ];
  for (const body of cases) assert.deepEqual(splitChoice(body), { body, choice: null }, body);
});

test("a choice with no answer yet; a heading inside a code block is not a section", () => {
  const body = "## Goal\n\n```\n## Choice\n```\n\n## Choice\n\nQ?\n\n1. a\n2. b\n";
  const { body: rest, choice } = splitChoice(body);
  assert.equal(rest, "## Goal\n\n```\n## Choice\n```\n");
  assert.equal(choice.lean, null);
  assert.deepEqual(choice.answers, []);
  assert.equal(lastAnswer(choice), null);
});

test("a question keeps its lines: a newline between lines, an empty line between paragraphs", () => {
  const body = "## Choice\n\nHow should it scale?\nThe proposal is on main.\n\n(1) Apps: exact or shrunk.\n(2) Scales offered.\n\n\n1. All as recommended\n2. Something else\n";
  const { choice } = splitChoice(body);
  assert.equal(choice.question, "How should it scale?\nThe proposal is on main.\n\n(1) Apps: exact or shrunk.\n(2) Scales offered.");
  assert.deepEqual(choice.options.map((o) => o.text), ["All as recommended", "Something else"]);
  // One line stays one line.
  assert.equal(splitChoice("## Choice\n\nQ?\n\n1. a\n2. b\n").choice.question, "Q?");
});

test("an open question (no options) is answered in writing; a chosen option may carry a note", () => {
  const open = splitChoice("## Goal\n\ng\n\n## Choice\n\nWhich font mirror?\n\n## Answer\n\n- 2026-12-17T09:12Z wrote: the second one\n\n## Log\n\n- x\n");
  assert.equal(open.body, "## Goal\n\ng\n\n## Log\n\n- x\n");
  assert.deepEqual(open.choice, { question: "Which font mirror?", options: [], lean: null,
    answers: [{ at: at("2026-12-17T09:12:00Z"), option: null, text: "the second one", note: null }] });
  const noted = splitChoice("## Choice\n\nQ?\n\n1. a; b\n2. c\n\n## Answer\n\n- 2026-12-17T09:12Z option 1: a; b; and try it at 2x\n- 2026-12-17T09:13Z option 2: c\n");
  assert.deepEqual(noted.choice.answers.map((a) => a.note), ["and try it at 2x", null]);
});

test("a question laid out in lines and paragraphs keeps them, its options and lean as they were", () => {
  const body = "## Choice\n\nWhich way?\nThe first is faster.\n\n(1) Apps first.\n(2) Texts first.\n\n1. Apps\n2. Texts\n\nLean: 2\n";
  const { choice } = splitChoice(body);
  assert.equal(choice.question, "Which way?\nThe first is faster.\n\n(1) Apps first.\n(2) Texts first.");
  assert.deepEqual(choice.options.map((o) => o.text), ["Apps", "Texts"]);
  assert.equal(choice.lean, 2);
});
