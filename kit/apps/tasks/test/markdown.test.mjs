// The Markdown subset of a task's body (src/markdown.ts): the blocks and the inline runs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseMarkdown, parseInline, plainText } from "../src/markdown.ts";

test("headings, paragraphs joined across lines, a rule", () => {
  assert.deepEqual(parseMarkdown("## Goal\n\nOne line\nand the next.\n\n---\n\n# Big ##\n"), [
    { kind: "heading", level: 2, runs: [{ text: "Goal" }] },
    { kind: "paragraph", runs: [{ text: "One line and the next." }] },
    { kind: "rule" },
    { kind: "heading", level: 1, runs: [{ text: "Big" }] },
  ]);
});

test("bullet, numbered and nested lists; checklists checked and not; lines that go on", () => {
  const b = parseMarkdown("- one\n* two\n  - inside\n1. first\n2) second\n- [x] done\n- [ ] not yet\n  goes on\n- [X] also");
  assert.deepEqual(b.map((x) => [x.marker, x.ordered, x.checked, x.depth, x.runs.map((r) => r.text).join("")]), [
    ["•", false, null, 0, "one"],
    ["•", false, null, 0, "two"],
    ["•", false, null, 1, "inside"],
    ["1.", true, null, 0, "first"],
    ["2.", true, null, 0, "second"],
    ["•", false, true, 0, "done"],
    ["•", false, false, 0, "not yet goes on"],
    ["•", false, true, 0, "also"],
  ]);
});

test("code blocks keep their text as it is, headings inside them included", () => {
  assert.deepEqual(parseMarkdown("```sh\n## not a heading\n  indented *x*\n```\nafter\n~~~\na\n~~~~"), [
    { kind: "code", text: "## not a heading\n  indented *x*" },
    { kind: "paragraph", runs: [{ text: "after" }] },
    { kind: "code", text: "a" },
  ]);
  // A fence that never closes runs to the end.
  assert.deepEqual(parseMarkdown("```\nopen"), [{ kind: "code", text: "open" }]);
});

test("inline: code, bold, italic, both, links as text with their address", () => {
  assert.deepEqual(parseInline("a `b *c*` **d** *e* _f_ ***g***"), [
    { text: "a " }, { text: "b *c*", code: true }, { text: " " }, { text: "d", bold: true }, { text: " " },
    { text: "e", italic: true }, { text: " " }, { text: "f", italic: true }, { text: " " }, { text: "g", bold: true, italic: true },
  ]);
  assert.deepEqual(parseInline("see [the guide](https://example.invalid/g) and <https://example.invalid>"), [
    { text: "see the guide (https://example.invalid/g) and https://example.invalid" },
  ]);
  assert.deepEqual(parseInline("**[bold link](u)**"), [{ text: "bold link (u)", bold: true }]);
});

test("markers that do not close, snake_case and escapes stay as text", () => {
  assert.deepEqual(parseInline("2 * 3 and a_b_c and **open and `tick"), [{ text: "2 * 3 and a_b_c and **open and `tick" }]);
  assert.deepEqual(parseInline("\\*not\\* italic"), [{ text: "*not* italic" }]);
});

test("plain text for search", () => {
  assert.equal(plainText(parseMarkdown("## Goal\n\n**Bold** `x`\n\n- [ ] y")), "Goal\nBold x\ny");
});
