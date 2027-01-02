// Search over Settings (T372, T3206): every setting, every page, and the devices and apps by name.
// The rules are in AREAS.md, "Search". The index is built once; a query is a scan of a few hundred
// short strings, done as the key is handled, so the results are in the frame of the key.
//
// The real app's index has the same fields, given by each pane when it registers its settings.
import type { Icon } from "@rouge-kit/icons";
import { placedOf, SETTINGS, thingOf, type Hue, type ThingId } from "./catalog.ts";
import type { Area } from "./structures.ts";

//
// Types.
//

/** Where a result leads. */
export type Target =
  | { readonly kind: "setting"; readonly id: string }
  | { readonly kind: "area"; readonly id: string }
  | { readonly kind: "thing"; readonly id: ThingId }
  | { readonly kind: "app"; readonly id: string }
  | { readonly kind: "device"; readonly setting: string };

export interface Findable {
  readonly key: string;
  readonly title: string;
  readonly icon: Icon;
  readonly hue: Hue;
  readonly target: Target;
  /** What it says of itself: a device's state, an app's size. */
  readonly state?: string;
  /** Its other names, and the words of the languages the person types in. */
  readonly also: readonly string[];
  /** The name of the thing it is in, which finds it too. */
  readonly within?: string;
}

export interface SearchHit {
  readonly found: Findable;
  /** The other name it was found by, where its own name does not say why. */
  readonly by?: string;
}

interface Entry {
  readonly found: Findable;
  readonly name: string;
  readonly title: readonly string[];
  readonly also: readonly (readonly string[])[];
  readonly within: readonly string[];
}

export interface SearchSource {
  readonly areas: readonly Area[];
  readonly devices: readonly { readonly name: string; readonly state: string }[];
  readonly printers: readonly string[];
  readonly apps: readonly { readonly id: string; readonly name: string; readonly size: string }[];
  /** Whether a setting is on this computer. */
  readonly isOffered: (id: string) => boolean;
}

export type SearchIndex = readonly Entry[];

//
// Constants.
//

const MAX_HITS = 12;

// A typing error is forgiven in a word this long or longer: shorter ones are too near each other.
const FORGIVEN_LENGTH = 4;

// German stands in for "the words of the other languages the person types in": the real index takes
// each from that language's translation.
const GERMAN: Readonly<Record<string, readonly string[]>> = {
  "appearance.mode": ["Dunkelmodus", "dunkel", "hell"],
  "display.brightness": ["Helligkeit"],
  "display.scale": ["Auflösung"],
  "sound.volume": ["Lautstärke"],
  "you.password": ["Passwort", "Kennwort"],
  "thing:display": ["Bildschirm"],
  "thing:wallpaper": ["Hintergrund", "Hintergrundbild"],
  "thing:printers": ["Drucker"],
  "thing:keyboard": ["Tastatur"],
  "thing:mouse": ["Maus"],
  "thing:sleep": ["Ruhezustand"],
};

//
// Words.
//

// Case, accents, hyphens and apostrophes make no difference: "wifi" is "Wi-Fi", "cafe" is "Café".
const wordsOf = (text: string): string[] =>
  text.toLowerCase().replace(/ß/g, "ss").normalize("NFD").replace(/[\u0300-\u036f'’-]/g, "")
    .split(/[^\p{L}\p{N}]+/u).filter((w) => w.length > 0);

// Whether one letter added, left out, changed or swapped with its neighbor turns `a` into `b`.
const isOneSlip = (a: string, b: string): boolean => {
  let i = 0;
  while (i < a.length && a[i] === b[i]) {
    i += 1;
  }
  if (a.length === b.length) {
    return a.slice(i + 1) === b.slice(i + 1) || (a[i] === b[i + 1] && a[i + 1] === b[i] && a.slice(i + 2) === b.slice(i + 2));
  }
  return a.length === b.length + 1 ? a.slice(i + 1) === b.slice(i) : b.length === a.length + 1 && a.slice(i) === b.slice(i + 1);
};

const begins = (words: readonly string[], q: string) => words.some((w) => w.startsWith(q));

const isNear = (words: readonly string[], q: string) =>
  q.length >= FORGIVEN_LENGTH && words.some((w) => isOneSlip(q, w.slice(0, q.length)) || isOneSlip(q, w.slice(0, q.length - 1)) || isOneSlip(q, w.slice(0, q.length + 1)));

//
// Index.
//

const entryOf = (found: Findable): Entry => {
  const title = wordsOf(found.title);
  return { found, name: title.join(" "), title, also: found.also.map(wordsOf), within: wordsOf(found.within ?? "") };
};

/** Everything that can be found, in the order its pages have it. */
export const indexOf = (source: SearchSource): SearchIndex => {
  const seen = new Set<string>();
  const listed: Findable[] = [];
  const settingsOf = (thing: ThingId) => SETTINGS.filter((p) => p.thing.id === thing && !p.setting.isDeeper && source.isOffered(p.setting.id));
  const addSetting = (id: string) => {
    const { setting, thing } = placedOf(id);
    listed.push({ key: id, title: setting.title, icon: thing.icon, hue: thing.hue, target: { kind: "setting", id }, also: [...(setting.also ?? []), ...(GERMAN[id] ?? [])], within: thing.title });
  };

  // The names in a list are found whether or not the list itself is listed.
  const addNames = (id: string) => {
    if (id === "bt.devices") {
      const { icon, hue } = thingOf("bluetooth");
      listed.push(...source.devices.map((d): Findable => ({ key: `device:${d.name}`, title: d.name, icon, hue, target: { kind: "device", setting: id }, state: d.state, also: [] })));
    }
    if (id === "printers.list") {
      const { icon, hue } = thingOf("printers");
      listed.push(...source.printers.map((name): Findable => ({ key: `printer:${name}`, title: name, icon, hue, target: { kind: "device", setting: id }, also: [] })));
    }
    if (id === "apps.list") {
      const { icon, hue } = thingOf("apps");
      listed.push(...source.apps.map((a): Findable => ({ key: `app:${a.id}`, title: a.name, icon, hue, target: { kind: "app", id: a.id }, state: a.size, also: [] })));
    }
  };

  for (const area of source.areas) {
    const things = area.blocks.filter((b) => b.show !== "link").map((b) => thingOf(b.thing));
    const settings = things.flatMap((t) => settingsOf(t.id));
    // A switch with its page's name stands for the page (Wi-Fi, Bluetooth); any other setting so
    // named is left to the page. Each name is listed once.
    const isSwitchNamed = (title: string) => settings.some((p) => p.setting.title === title && p.setting.control.kind === "switch");
    const pages = new Set<string>();
    if (!isSwitchNamed(area.title)) {
      pages.add(area.title);
      listed.push({ key: `area:${area.id}`, title: area.title, icon: area.icon, hue: area.hue, target: { kind: "area", id: area.id }, also: things.filter((t) => t.title === area.title).flatMap((t) => [...(t.also ?? []), ...(GERMAN[`thing:${t.id}`] ?? [])]) });
    }
    for (const thing of things) {
      if (!pages.has(thing.title) && !isSwitchNamed(thing.title)) {
        pages.add(thing.title);
        listed.push({ key: `thing:${thing.id}`, title: thing.title, icon: thing.icon, hue: thing.hue, target: { kind: "thing", id: thing.id }, also: [...(thing.also ?? []), ...(GERMAN[`thing:${thing.id}`] ?? [])] });
      }
      for (const { setting } of settingsOf(thing.id)) {
        // A setting on two pages is found once, at the first; one with its page's name is the page,
        // unless it is the switch itself.
        if (!seen.has(setting.id)) {
          seen.add(setting.id);
          if (!pages.has(setting.title) || setting.control.kind === "switch") {
            addSetting(setting.id);
          }
          addNames(setting.id);
        }
      }
    }
  }
  return listed.map(entryOf);
};

//
// Search.
//

// 0: the whole name. 1: each word begins a word of the name. 2: each begins a word of the name, of
// another name or of the thing it is in.
const rankOf = (entry: Entry, query: readonly string[], whole: string): number | undefined => {
  if (entry.name === whole) {
    return 0;
  }
  if (query.every((q) => begins(entry.title, q))) {
    return 1;
  }
  return query.every((q) => begins(entry.title, q) || begins(entry.within, q) || entry.also.some((a) => begins(a, q))) ? 2 : undefined;
};

const byOf = (entry: Entry, query: readonly string[], matches: (words: readonly string[], q: string) => boolean): string | undefined => {
  const missing = query.filter((q) => !matches(entry.title, q));
  // The other name that holds the most of what the name does not, the shortest of those.
  let best: { readonly i: number; readonly count: number } | undefined;
  entry.also.forEach((words, i) => {
    const count = missing.filter((q) => matches(words, q)).length;
    if (count > 0 && (best === undefined || count > best.count || (count === best.count && words.length < entry.also[best.i]!.length))) {
      best = { i, count };
    }
  });
  return best && entry.found.also[best.i];
};

/** What answers a query, best first, and within a rank in the pages' order. Typing errors are
 *  forgiven only when nothing answers what was typed as it is. */
export const search = (index: SearchIndex, query: string): readonly SearchHit[] => {
  const words = wordsOf(query);
  if (words.length === 0) {
    return [];
  }
  const whole = words.join(" ");
  const ranked: { readonly entry: Entry; readonly rank: number }[] = [];
  for (const entry of index) {
    const rank = rankOf(entry, words, whole);
    if (rank !== undefined) {
      ranked.push({ entry, rank });
    }
  }
  if (ranked.length > 0) {
    return ranked.sort((a, b) => a.rank - b.rank).slice(0, MAX_HITS).map(({ entry, rank }) => ({ found: entry.found, by: rank === 2 ? byOf(entry, words, begins) : undefined }));
  }
  const forgiven = (list: readonly string[], q: string) => begins(list, q) || isNear(list, q);
  return index.filter((e) => words.every((q) => forgiven(e.title, q) || forgiven(e.within, q) || e.also.some((a) => forgiven(a, q))))
    .slice(0, MAX_HITS).map((entry) => ({ found: entry.found, by: byOf(entry, words, forgiven) }));
};
