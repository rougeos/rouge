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
    question: "How tall is a row?",
    options: [{ n: 1, text: "24 pt" }, { n: 2, text: "28 pt: the default" }],
    lean: 2,
    answers: [
      { at: at("2026-12-17T09:12:00Z"), option: 2, text: "28 pt: the default" },
      { at: at("2026-12-17T09:20:00Z"), option: null, text: "26 pt after all" },
    ],
  });
  assert.deepEqual(lastAnswer(choice), choice.answers[1]);
});

test("no choice, or one that breaks the rules: the body as it is, drawn as Markdown", () => {
  const cases = [
    "## Goal\n\ng\n",
    "## Choice\n\nQ?\n\n1. only one\n",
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
