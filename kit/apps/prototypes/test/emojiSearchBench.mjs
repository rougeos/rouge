// How long the emoji picker's search takes per keystroke at the full count (T616): every emoji
// the runtime knows (about 3,800, emoji-picker/fullCatalog.ts) with made-up names and keywords,
// typed one letter at a time. A keystroke is the search and the grid's rows built from its results
// (rows.ts), which is all the picker's JavaScript does for it; drawing is the core's.
//
//   node apps/prototypes/test/emojiSearchBench.mjs [rounds]
//
// Prints the time per keystroke (median, 95th percentile, worst) and for the first open (the
// index built once, and the whole grid's rows with nothing typed).
import { performance } from "node:perf_hooks";
import { CATEGORIES } from "../emoji-picker/emoji.ts";
import { buildIndex, search } from "../emoji-picker/search.ts";
import { gridOf } from "../emoji-picker/rows.ts";
import { fullCatalog, seeded } from "../emoji-picker/fullCatalog.ts";

const rounds = Number(process.argv[2] ?? 5);
const catalog = fullCatalog();
const text = { title: (id) => id, glyph: (e) => e.text, label: (e) => e.name };
const uses = new Map(catalog.slice(0, 40).map((e, i) => [e.text, 40 - i]));
const COLUMNS = 9;

const t0 = performance.now();
const index = buildIndex(catalog);
const built = performance.now() - t0;
const t1 = performance.now();
const all = gridOf(CATEGORIES.map((id) => ({ id, emoji: catalog.filter((e) => e.category === id) })), COLUMNS, undefined, text);
const whole = performance.now() - t1;

// What a person types: words of the catalog's own names and keywords (so that results come),
// two words at times, and a few that match nothing.
const random = seeded(7);
const vocabulary = catalog.flatMap((e) => [...e.name.toLowerCase().split(" "), ...e.keywords]);
const queries = Array.from({ length: 200 }, (_, i) => {
  const w = () => vocabulary[Math.floor(random() * vocabulary.length)];
  return i % 10 === 9 ? "zqxjw" : i % 4 === 3 ? `${w()} ${w().slice(0, 3)}` : w();
});

const times = [];
let results = 0;
for (let round = 0; round < rounds; round++) {
  for (const q of queries) {
    for (let n = 1; n <= q.length; n++) {
      const typed = q.slice(0, n);
      const start = performance.now();
      const found = search(index, typed, uses);
      gridOf([{ id: "results", emoji: found }], COLUMNS, undefined, text);
      times.push(performance.now() - start);
      results += found.length;
    }
  }
}
times.sort((a, b) => a - b);
const at = (p) => times[Math.min(times.length - 1, Math.floor(times.length * p))].toFixed(3);
console.log(`catalog: ${catalog.length} emoji, ${all.records.length} rows of ${COLUMNS} with headers`);
console.log(`first open: index built in ${built.toFixed(2)} ms, the whole grid's rows in ${whole.toFixed(2)} ms`);
console.log(`per keystroke (${times.length} keystrokes, ${(results / times.length).toFixed(0)} results on average): median ${at(0.5)} ms, p95 ${at(0.95)} ms, worst ${times[times.length - 1].toFixed(3)} ms`);
