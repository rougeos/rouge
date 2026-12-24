// The cases that the Rust crate runs too (crates/intl/tests/cases.json): the same messages give
// the same canonical text, id, error and text from both. The languages' rules come from the
// platform's Intl here, and from ICU4X there. Run with Node's type stripping.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { formatMessage, MessageSyntaxError, parseMessage, writeMessage } from "../src/messageFormat.ts";
import { messageId } from "../src/transform.mjs";

const { written, errors, texts } = JSON.parse(readFileSync(new URL("../../../crates/intl/tests/cases.json", import.meta.url), "utf8"));

const rulesOf = (language) => ({
  plural: (n, type) => new Intl.PluralRules(language, { type }).select(n),
  number: (n, fn) => new Intl.NumberFormat(language, fn === "integer" ? { maximumFractionDigits: 0 } : {}).format(n),
  isRightToLeft: ["ar", "fa", "he"].includes(language),
});

test("the canonical text and the id", () => {
  for (const c of written) {
    const text = writeMessage(parseMessage(c.message));
    assert.equal(text, c.written ?? c.message);
    assert.equal(messageId(text, c.context), c.id, c.message);
  }
});

test("what is not supported, and where", () => {
  for (const c of errors) {
    assert.throws(() => parseMessage(c.message), (e) => e instanceof MessageSyntaxError && e.message === c.error, c.message);
  }
});

test("the texts, in each language", () => {
  for (const { language, message, cases } of texts) {
    const parsed = parseMessage(message);
    const rules = rulesOf(language);
    for (const { values, text } of cases) {
      const parts = formatMessage(parsed, values, rules);
      assert.equal(parts.map((p) => (p.kind === "text" ? p.value : `<${p.markup} ${p.name}>`)).join(""), text, `${language}: ${message} ${JSON.stringify(values)}`);
    }
  }
});
