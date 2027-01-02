// Search over every setting (T372): by its name, by its other words (synonyms, other systems'
// names, the task in a person's words: "bigger text", "dark", "mouse speed") and by the name of
// the thing it is in. Built once from the catalog; a query is a scan of a few hundred short
// strings, well under a frame. Every word typed must begin a word of the setting's text, in any
// order ("text big" finds "bigger text"); the setting's own name counts most, then its other
// words, then its thing's name.
//
// The real app's index has the same fields, given by each pane when it registers its settings
// (AREAS.md, "Search"), plus each language's words when the interface is translated.
import { SETTINGS, THINGS, type Placed, type Thing } from "./catalog.ts";

//
// Types.
//

export interface SearchHit {
  readonly placed: Placed;
  readonly score: number;
}

interface Entry {
  readonly placed: Placed;
  readonly title: readonly string[];
  readonly also: readonly string[];
  readonly thing: readonly string[];
  readonly phrases: readonly string[];
}

//
// Constants.
//

const MAX_HITS = 12;

const wordsOf = (text: string): string[] => text.toLowerCase().replace(/-/g, "").replace(/[^a-z0-9\u00c0-\u024f\u3040-\u30ff\u4e00-\u9fff]+/g, " ").trim().split(" ").filter((w) => w.length > 0);

// A setting that stands on two pages is found once, at the first.
const INDEX: readonly Entry[] = SETTINGS.filter((p, i) => SETTINGS.findIndex((q) => q.setting.id === p.setting.id) === i).map((placed) => {
  const also = [...(placed.setting.also ?? []), ...(placed.thing.also ?? [])];
  return {
    placed,
    title: wordsOf(placed.setting.title),
    also: also.flatMap(wordsOf),
    thing: wordsOf(placed.thing.title),
    phrases: [placed.setting.title, ...also].map((p) => wordsOf(p).join(" ")),
  };
});

//
// Search.
//

const scoreOf = (entry: Entry, query: readonly string[], whole: string): number => {
  let score = 0;
  for (const q of query) {
    const inTitle = entry.title.some((w) => w.startsWith(q));
    const inAlso = entry.also.some((w) => w.startsWith(q));
    const inThing = entry.thing.some((w) => w.startsWith(q));
    if (!inTitle && !inAlso && !inThing) {
      return 0;
    }
    score += inTitle ? 4 : inAlso ? 3 : 1;
  }
  // A phrase the person typed as it is written counts most; then the setting a thing is named
  // after (Wi-Fi's own switch for "wifi"), then one whose own title starts with it ("Sleep After"
  // before "Last Sleep" for "sleep"), then shorter titles.
  if (entry.phrases.some((p) => p.startsWith(whole))) {
    score += 6;
  } else if (entry.phrases.some((p) => p.includes(whole))) {
    score += 3;
  }
  if (entry.placed.setting.title.toLowerCase() === entry.placed.thing.title.toLowerCase()) {
    score += 1;
  } else if (entry.phrases[0]!.startsWith(whole)) {
    score += 0.5;
  }
  return score - entry.title.length * 0.1;
};

/** The settings that answer a query, best first. */
export const searchSettings = (query: string): readonly SearchHit[] => {
  const words = wordsOf(query);
  if (words.length === 0) {
    return [];
  }
  const whole = words.join(" ");
  return INDEX.map((entry) => ({ placed: entry.placed, score: scoreOf(entry, words, whole) }))
    .filter((h) => h.score > 0)
    .sort((a, b) => b.score - a.score)
    .slice(0, MAX_HITS);
};

/** The things whose own name or words answer a query (shown as places to go). */
export const searchThings = (query: string): readonly Thing[] => {
  const words = wordsOf(query);
  if (words.length === 0) {
    return [];
  }
  return THINGS.filter((t) => {
    const text = [...wordsOf(t.title), ...(t.also ?? []).flatMap(wordsOf)];
    return words.every((q) => text.some((w) => w.startsWith(q)));
  }).slice(0, 4);
};
