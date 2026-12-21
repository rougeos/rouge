// The Markdown subset of a task's body (src/markdown.ts): the blocks and the inline runs.
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseMarkdown, parseInline, plainText, withLogTimes } from "../src/markdown.ts";

test("log lines: the stamp becomes a time of its own, only in the Log section", () => {
  const src = "## Goal\n\n- 2026-12-16T15:41Z not a log\n\n## Log\n\n- 2026-12-16T15:41Z started\n- 2026-12-16T16:02Z **bold** note\n"
    + "- 2026-13-40T99:99Z bad stamp\n- no stamp\n- 2026-12-16T16:05Z\n\n## Result\n\n- 2026-12-16T15:41Z not a log\n";
  const out = withLogTimes(parseMarkdown(src), (s) => `T${s}`);
  const items = out.filter((b) => b.kind === "item").map((b) => b.runs);
  const at = Date.parse("2026-12-16T15:41:00Z") / 1000;
  assert.deepEqual(items, [
    [{ text: "2026-12-16T15:41Z not a log" }],
    [{ text: `T${at} `, muted: true }, { text: "started" }],
    [{ text: `T${at + 21 * 60} `, muted: true }, { text: "bold", bold: true }, { text: " note" }],
    [{ text: "2026-13-40T99:99Z bad stamp" }],
    [{ text: "no stamp" }],
    [{ text: "2026-12-16T16:05Z" }],
    [{ text: "2026-12-16T15:41Z not a log" }],
  ]);
  // The source blocks are not changed.
  assert.equal(parseMarkdown(src).length, out.length);
});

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

test("a long entry of the log or of Done when goes on as items under it, which keep their own lines", () => {
  const src = "## Done when\n\n- [ ] Measured on the Mac.\n  - And on Linux, twice.\n- [x] On main.\n\n"
    + "## Log\n\n- 2026-12-16T15:41Z measured: 12 px.\n  - The bar sits inside.\n  - 2026-12-16T15:42Z is text here.\n- 2026-12-16T16:02Z next\n";
  const out = withLogTimes(parseMarkdown(src), (s) => `T${s}`);
  const at = Date.parse("2026-12-16T15:41:00Z") / 1000;
  assert.deepEqual(out.filter((b) => b.kind === "item").map((b) => [b.depth, b.checked, b.runs.map((r) => r.text).join("")]), [
    [0, false, "Measured on the Mac."],
    [1, null, "And on Linux, twice."],
    [0, true, "On main."],
    [0, null, `T${at} measured: 12 px.`],
    [1, null, "The bar sits inside."],
    [1, null, "2026-12-16T15:42Z is text here."],
    [0, null, `T${at + 21 * 60} next`],
  ]);
});

test("a paragraph, then a list right under it, then a paragraph after an empty line: three blocks", () => {
  assert.deepEqual(parseMarkdown("To do:\n- a tool;\n- the texts.\n\nNot in this task.").map((b) => [b.kind, b.runs.map((r) => r.text).join("")]), [
    ["paragraph", "To do:"], ["item", "a tool;"], ["item", "the texts."], ["paragraph", "Not in this task."],
  ]);
});
