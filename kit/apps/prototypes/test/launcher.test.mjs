// The quick launcher's pure parts (launcher/, T143): the computed answers, the ranking, and the
// answer that keeps the rows of the sources that answered first.
import { test } from "node:test";
import assert from "node:assert/strict";
import { compute, formatNumber } from "../launcher/compute.ts";
import { appSection, fileSection, MAX_FILES, score } from "../launcher/search.ts";
import { APPS, FILES } from "../launcher/catalog.ts";
import { answerFor, itemsOf } from "../launcher/useLauncher.ts";

test("the catalog: about 40 apps and a few hundred files, ids unique", () => {
  assert.ok(APPS.length >= 38 && APPS.length <= 42, `${APPS.length} apps`);
  assert.ok(FILES.length >= 300, `${FILES.length} files`);
  const ids = new Set([...APPS, ...FILES].map((r) => r.id));
  assert.equal(ids.size, APPS.length + FILES.length);
});

test("arithmetic", () => {
  const r = (t) => compute(t)?.result;
  assert.equal(r("2+2*3"), "8");
  assert.equal(r("12*(3+4)/2"), "42");
  assert.equal(r("2^10"), "1,024");
  assert.equal(r("15% of 80"), "12");
  assert.equal(r("1/3"), "0.3333333333");
  assert.equal(r("(1+2"), "3");
  assert.equal(r("-3*-3"), "9");
  assert.equal(r("12"), undefined);
  assert.equal(r("-5"), undefined);
  assert.equal(r("2+"), undefined);
  assert.equal(r("re"), undefined);
  assert.equal(compute("2+2*3")?.expression, "2 + 2 × 3");
});

test("conversions", () => {
  assert.equal(compute("10 km in mi")?.result, "6.214 mi");
  assert.equal(compute("10 km in mi")?.expression, "10 kilometers in miles");
  assert.equal(compute("72 f")?.result, "22.22 °C");
  assert.equal(compute("100 c to f")?.result, "212 °F");
  assert.equal(compute("3 cups to ml")?.result, "709.8 ml");
  assert.equal(compute("5 gb in mb")?.result, "5,000 MB");
  assert.equal(compute("1 kg")?.result, "2.205 lb");
  assert.equal(compute("10 km in kg"), undefined);
});

test("numbers are written the same everywhere", () => {
  assert.equal(formatNumber(1234567.5), "1,234,567.5");
  assert.equal(formatNumber(-0.25), "-0.25");
  assert.equal(formatNumber(1 / 0), "∞");
});

test("ranking: the whole name, its start, a word's start, initials, anywhere, another word", () => {
  assert.equal(score("Calendar", "calendar"), 0);
  assert.equal(score("Calendar", "cal"), 1);
  assert.equal(score("System Settings", "sett"), 2);
  assert.equal(score("System Settings", "ss"), 3);
  assert.equal(score("Spreadsheets", "read"), 4);
  assert.equal(score("Web", "brow", ["browser"]), 5);
  assert.equal(score("Web", "zz"), undefined);
  assert.deepEqual(appSection("cal").items.map((a) => a.title), ["Calendar", "Calculator"]);
  assert.equal(appSection("browser").items[0].title, "Web");
});

test("one character finds apps only; many files end in one row for the rest", () => {
  assert.equal(fileSection("r"), undefined);
  const re = fileSection("re");
  assert.equal(re.items.length, MAX_FILES + 1);
  assert.equal(re.items.at(-1).kind, "more");
  assert.ok(re.total > MAX_FILES);
});

test("a late source: the answer at once holds the computed rows and the apps, never the files", () => {
  const now = answerFor(1, "re", "nothing", 150);
  assert.equal(now.isComplete, false);
  assert.deepEqual(now.sections.map((s) => s.id), ["apps"]);
  const all = answerFor(1, "re", "nothing", 0);
  assert.deepEqual(all.sections.map((s) => s.id), ["apps", "files"]);
  // What was shown first is the start of what is shown after: nothing above it moves.
  assert.deepEqual(itemsOf(all.sections).slice(0, itemsOf(now.sections).length), itemsOf(now.sections));
  // The same text gives the same objects, so a row's identity holds from one keystroke to the next.
  assert.equal(itemsOf(answerFor(2, "re", "nothing", 0).sections)[0], itemsOf(all.sections)[0]);
});

test("the empty field shows nothing, or the recent apps", () => {
  assert.deepEqual(answerFor(0, "", "nothing", 0).sections, []);
  assert.equal(answerFor(0, "", "recent", 0).sections[0].items[0].title, "Messages");
});
