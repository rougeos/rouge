// The launcher's sums and conversions (src/sums.ts): what each text answers, in English and in
// German, which texts answer nothing, and that no text holds up the desktop.
import { test } from "node:test";
import assert from "node:assert/strict";
import { answerTo } from "../src/sums.ts";

const shown = (text, language = "en") => answerTo(text, language)?.shown;
const table = (rows, language) => rows.forEach(([text, answer]) => assert.equal(shown(text, language), answer, `${language}: ${text}`));

test("sums", () => {
  table([
    ["12*7", "84"],
    ["(3+4)/2", "3.5"],
    ["(3+4", "7"],
    [" 2 + 3 * 4 ", "14"],
    ["7×6÷2−1", "20"],
    ["2^10", "1,024"],
    ["2^3^2", "512"],
    ["-2^2", "-4"],
    ["-5+2", "-3"],
    ["2*-3", "-6"],
    ["10-2-3", "5"],
    ["1,234.5*2", "2,469"],
    [".5*4", "2"],
    ["1-1", "0"],
    ["100/5/2", "10"],
  ], "en");
});

test("percent", () => {
  table([
    ["15%", "0.15"],
    ["15% of 80", "12"],
    ["15 % of 80", "12"],
    ["200 + 10%", "220"],
    ["200 - 10%", "180"],
    ["80*25%", "20"],
    ["50% of (100+20)", "60"],
  ], "en");
  table([["15 % von 80", "12"], ["200+10%", "220"]], "de");
});

test("rounding: 12 significant digits, never a whole digit cut", () => {
  table([
    ["0.1+0.2", "0.3"],
    ["0.3-0.2-0.1", "0"],
    ["1/3", "0.333333333333"],
    ["123456789012+1", "123,456,789,013"],
    ["10^20*1", "1E20"],
    ["1/10^12", "1E-12"],
  ], "en");
});

test("German writes a comma for the decimal sign and a point between thousands", () => {
  table([
    ["1,5*2", "3"],
    ["1.234,5+1", "1.235,5"],
    ["0,1+0,2", "0,3"],
    ["1,5 km in m", "1.500 m"],
    ["3.000 m nach km", "3 km"],
  ], "de");
  assert.equal(answerTo("1.234,5+1", "de").copied, "1235,5");
  // Not a number as German writes it: better no answer than a guess.
  assert.equal(shown("2.5*2", "de"), undefined);
  assert.equal(shown("1,5*2", "en"), undefined);
});

test("French writes a space between thousands", () => {
  table([["1 000 + 2,5", "1\u202f002,5"], ["5 km en mi", "3,10686 mi"]], "fr");
});

test("conversions", () => {
  table([
    ["5 km in miles", "3.10686 mi"],
    ["5 km to mi", "3.10686 mi"],
    ["72 f in c", "22.2222 °C"],
    ["72°F in °C", "22.2222 °C"],
    ["32 f in c", "0 °C"],
    ["-40 c in f", "-40 °F"],
    ["0 k in c", "-273.15 °C"],
    ["3 cups to ml", "709.765 ml"],
    ["2 fl oz in ml", "59.1471 ml"],
    ["5 in in cm", "12.7 cm"],
    ["1 lb in g", "453.592 g"],
    ["1 ha in m2", "10,000 m²"],
    ["100 square feet in m²", "9.2903 m²"],
    ["100 km/h in mph", "62.1371 mph"],
    ["90 min in h", "1.5 h"],
    ["1 GiB in MB", "1,073.74 MB"],
    ["1 kB in B", "1,000 B"],
    ["1 KiB in B", "1,024 B"],
    ["1 KB in b", "1,000 B"],
    ["1 TiB in B", "1,099,511,627,776 B"],
    ["180 deg in rad", "3.14159 rad"],
    ["2*3 km in m", "6,000 m"],
    ["5 KM IN MILES", "3.10686 mi"],
  ], "en");
  assert.equal(answerTo("5 km in m", "en").kind, "conversion");
  assert.equal(answerTo("5 km in m", "en").copied, "5000 m");
  assert.equal(answerTo("5+5", "en").kind, "sum");
});

test("what is neither a sum nor a conversion answers nothing", () => {
  const none = [
    "", "7", "-7", "(7)", "1,000", "3.14", "2048", "7zip", "1Password", "0 A.D.", "3D Viewer", "V8", "mp3", "x11",
    "2024-01-05", "2024/1/5", "1/5/2024", "05/01/24", "12.05.2024", "2024-12", "12:30", "192.168.0.1",
    "555-1234", "555-123-4567", "+1 555 123 4567", "(555) 123-4567", "0151-1234567", "06 12 34 56 78", "007",
    "5 km", "km in miles", "5 km in kg", "5 km in parsecs", "5 eur in usd", "1 Mb in kB", "1 GB in Mb",
    "12*", "12 7", "2(3)", "1920x1080", "5 of 80", "1/0", "0/0", "10^400", "2^10000000", "= 5", "5+5=", "process.exit()", "1;2",
  ];
  for (const text of none) {
    assert.equal(shown(text), undefined, text);
  }
});

test("the bounds", () => {
  assert.equal(shown(`${"1+".repeat(49)}1`), "50");
  assert.equal(shown(`${"1+".repeat(50)}1`), undefined, "101 characters");
  assert.equal(shown(`${"(".repeat(32)}1+1`), "2");
  assert.equal(shown(`${"(".repeat(33)}1+1`), undefined, "33 brackets deep");
  assert.equal(shown("1^1000"), "1");
  assert.equal(shown("1^1001"), undefined);
});

test("1,000 of the worst texts take no time that a person could see", () => {
  const worst = [
    `${"(".repeat(32)}${"-".repeat(60)}1+1`, `${"9^".repeat(49)}9`, "1".repeat(100), `${"1,000".repeat(19)}+1`,
    `${"1 ".repeat(49)}1`, `1 ${"in ".repeat(30)}m`, `${"1+".repeat(49)}1`, `5 ${"a".repeat(90)} in m`,
  ];
  const started = performance.now();
  for (let i = 0; i < 1000; i++) {
    answerTo(worst[i % worst.length], ["en", "de", "fr"][i % 3]);
  }
  const each = (performance.now() - started) / 1000;
  console.log(`# a worst text: ${(each * 1000).toFixed(1)} µs`);
  assert.ok(each < 1, `${each} ms for each`);
});
