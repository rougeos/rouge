// The animated number's pure parts (src/number-cells.ts): formatting, the cells a value is drawn
// in, and which way a change rolls.
import { test } from "node:test";
import assert from "node:assert/strict";
import { formatNumber, numberCells, rollOf } from "../src/number-cells.ts";

/** The cells as "key=text" strings, a digit marked with #. */
const cells = (text) => numberCells(text).map((c) => `${c.key}=${c.isDigit ? "#" : ""}${c.text}`);

test("formatting: integers, decimals, a prefix and a suffix, currency", () => {
  assert.equal(formatNumber(1204, { kind: "number" }, "en-US"), "1,204");
  assert.equal(formatNumber(1204, { kind: "number", hasGrouping: false }, "en-US"), "1204");
  assert.equal(formatNumber(-3.5, { kind: "number", fractionDigits: 2 }, "en-US"), "-3.50");
  assert.equal(formatNumber(3.456, { kind: "number", fractionDigits: 1 }, "en-US"), "3.5");
  assert.equal(formatNumber(12, { kind: "number", suffix: " km" }, "en-US"), "12 km");
  assert.equal(formatNumber(7, { kind: "number", prefix: "×" }, "en-US"), "×7");
  assert.equal(formatNumber(19.9, { kind: "currency", currency: "USD" }, "en-US"), "$19.90");
  assert.equal(formatNumber(1234.5, { kind: "currency", currency: "EUR" }, "de-DE"), "1.234,50\u00a0€");
});

test("formatting: a clock, in each pattern", () => {
  assert.equal(formatNumber(65, { kind: "clock", pattern: "m:ss" }), "1:05");
  assert.equal(formatNumber(65, { kind: "clock", pattern: "mm:ss" }), "01:05");
  assert.equal(formatNumber(3909, { kind: "clock", pattern: "h:mm:ss" }), "1:05:09");
  assert.equal(formatNumber(3909, { kind: "clock", pattern: "hh:mm:ss" }), "01:05:09");
  assert.equal(formatNumber(3600, { kind: "clock", pattern: "auto" }), "1:00:00");
  assert.equal(formatNumber(3599, { kind: "clock", pattern: "auto" }), "59:59");
  // Without an hours field the minutes hold the whole count; a fraction is dropped.
  assert.equal(formatNumber(5400, { kind: "clock", pattern: "m:ss" }), "90:00");
  assert.equal(formatNumber(59.9, { kind: "clock", pattern: "m:ss" }), "0:59");
  assert.equal(formatNumber(-5, { kind: "clock", pattern: "m:ss" }), "-0:05");
  assert.equal(formatNumber(-0.4, { kind: "clock", pattern: "m:ss" }), "0:00");
});

test("cells: digits and separators, keyed from the end, the sign and the unit whole", () => {
  assert.deepEqual(cells("1,204"), ["prefix=", "4=#1", "3=,", "2=#2", "1=#0", "0=#4", "suffix="]);
  assert.deepEqual(cells("-3.50"), ["prefix=-", "3=#3", "2=.", "1=#5", "0=#0", "suffix="]);
  assert.deepEqual(cells("1:05:09"), ["prefix=", "6=#1", "5=:", "4=#0", "3=#5", "2=:", "1=#0", "0=#9", "suffix="]);
  assert.deepEqual(cells("$19.90"), ["prefix=$", "4=#1", "3=#9", "2=.", "1=#9", "0=#0", "suffix="]);
  assert.deepEqual(cells("12 km"), ["prefix=", "1=#1", "0=#2", "suffix= km"]);
  // No digit at all (NaN, infinity): one cell of text, still the two of every number.
  assert.deepEqual(cells("NaN"), ["prefix=NaN", "suffix="]);
  assert.deepEqual(cells(""), ["prefix=", "suffix="]);
});

test("cells: a change of the count of digits keeps the other cells' keys", () => {
  // 9 to 10: the units stay key 0, the tens are a new cell at the front.
  assert.deepEqual(cells("9"), ["prefix=", "0=#9", "suffix="]);
  assert.deepEqual(cells("10"), ["prefix=", "1=#1", "0=#0", "suffix="]);
  // 999 to 1,000: three digits keep their keys; a separator and a digit are added at the front.
  const before = numberCells("999").filter((c) => c.isDigit).map((c) => c.key);
  const after = numberCells("1,000");
  assert.deepEqual(before, ["2", "1", "0"]);
  assert.deepEqual(after.slice(1, 3).map((c) => [c.key, c.text]), [["4", "1"], ["3", ","]]);
  // A minus sign that comes and goes changes the prefix's text, never the cells there are.
  assert.deepEqual(numberCells("-1").map((c) => c.key), numberCells("1").map((c) => c.key));
  // 59:59 to 1:00:00 (auto): the seconds and minutes keep their keys, the colons too.
  const a = numberCells(formatNumber(3599, { kind: "clock", pattern: "auto" }));
  const b = numberCells(formatNumber(3600, { kind: "clock", pattern: "auto" }));
  assert.deepEqual(a.map((c) => c.key), ["prefix", "4", "3", "2", "1", "0", "suffix"]);
  assert.deepEqual(b.map((c) => c.key), ["prefix", "6", "5", "4", "3", "2", "1", "0", "suffix"]);
  assert.equal(b.find((c) => c.key === "2").text, ":");
});

test("cells: digits of other scripts are digits; nothing breaks", () => {
  const arabic = formatNumber(1234, { kind: "number" }, "ar-EG");
  const digits = numberCells(arabic).filter((c) => c.isDigit).map((c) => c.text).join("");
  assert.equal(digits, "١٢٣٤");
  const hindi = numberCells(formatNumber(56, { kind: "number" }, "hi-IN-u-nu-deva")).filter((c) => c.isDigit);
  assert.deepEqual(hindi.map((c) => c.text), ["५", "६"]);
  // The cells give the text back, whatever the script.
  for (const t of [arabic, "1,204", "-3.50", "1:05:09", "12 km", "NaN"]) {
    assert.equal(numberCells(t).map((c) => c.text).join(""), t);
  }
});

test("the roll: by the value, or fixed", () => {
  assert.equal(rollOf(9, 10, "byValue"), "up");
  assert.equal(rollOf(10, 9, "byValue"), "down");
  assert.equal(rollOf(-1, -2, "byValue"), "down");
  assert.equal(rollOf(5, 5, "byValue"), "up");
  assert.equal(rollOf(9, 10, "down"), "down");
  assert.equal(rollOf(10, 9, "up"), "up");
});
