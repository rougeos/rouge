// The launcher's search over the made-up catalog (T143): pure functions, so the canvas, the checks
// and the unit tests rank the same way. The sources answer separately (computed answers and apps
// at once, files from the index service), each answer numbered by the query it answers; the
// launcher shows a source's rows only under the rows already on screen (useLauncher.ts).
//
// Ranking, within a source: the whole name, then the start of the name, then the start of a word,
// then the initials ("vsc"), then the text anywhere in the name, then another word for the app
// ("browser" finds Web); equal matches by how often the app was opened, or how recently the file
// was changed, then by name. Sources in a fixed order: computed, apps, files. Apps first (D174).
import { APPS, FILES, RECENT_APPS, type LauncherApp, type LauncherFile, type ResultItem } from "./catalog.ts";
import { compute, type Computed } from "./compute.ts";
import { calculator, ruler, search } from "@rouge-kit/icons";

//
// Types.
//

export type SectionId = "computed" | "recent" | "apps" | "files";

export interface Section {
  readonly id: SectionId;
  readonly title: string;
  readonly items: readonly ResultItem[];
  /** How many matched in all (more than shown: a "show all" row ends the section). */
  readonly total: number;
}

//
// Constants.
//

/** At most this many apps: more is a list to read, not a pick. */
export const MAX_APPS = 8;

/** At most this many files; the rest are one row that opens the search in Files. */
export const MAX_FILES = 30;

// One computed row per query text, kept while the text is the same, so its identity holds.
const computedRows = new Map<string, ResultItem>();

//
// Search.
//

/** How well `name` matches the lowercased query; undefined for no match. Lower is better. */
export function score(name: string, q: string, keywords: readonly string[] = []): number | undefined {
  const n = name.toLowerCase();
  if (n === q) {
    return 0;
  }
  if (n.startsWith(q)) {
    return 1;
  }
  const words = n.split(/[^a-z0-9]+/).filter(Boolean);
  if (words.some((w) => w.startsWith(q))) {
    return 2;
  }
  if (q.length >= 2 && words.map((w) => w[0]).join("").startsWith(q)) {
    return 3;
  }
  if (q.length >= 2 && n.includes(q)) {
    return 4;
  }
  if (keywords.some((k) => k.startsWith(q) || k.split(" ").some((w) => w.startsWith(q)))) {
    return 5;
  }
  return undefined;
}

/** The computed answer as a row, or undefined. */
export function computedSection(query: string): Section | undefined {
  const c: Computed | undefined = compute(query);
  if (!c) {
    return undefined;
  }
  const key = `${c.kind}:${c.result}:${c.expression}`;
  let row = computedRows.get(key);
  if (!row) {
    row = { id: `computed-${computedRows.size}`, kind: c.kind, title: c.result, detail: c.expression, icon: c.kind === "calculation" ? calculator : ruler, hue: "gray" };
    computedRows.set(key, row);
  }
  return { id: "computed", title: c.kind === "calculation" ? "Calculator" : "Conversion", items: [row], total: 1 };
}

/** The apps that match, ranked; `apps` is the launcher's catalog unless a host searches its own
 *  (the combined launcher searches the app grid's set, T219). */
export function appSection(query: string, apps: readonly LauncherApp[] = APPS): Section | undefined {
  const q = query.trim().toLowerCase();
  if (q === "") {
    return undefined;
  }
  const found = apps
    .map((a) => ({ a, s: score(a.title, q, a.keywords) }))
    .filter((x): x is { a: LauncherApp; s: number } => x.s !== undefined)
    .sort((x, y) => x.s - y.s || y.a.launches - x.a.launches || x.a.title.localeCompare(y.a.title));
  return found.length === 0 ? undefined : { id: "apps", title: "Applications", items: found.slice(0, MAX_APPS).map((x) => x.a), total: found.length };
}

// The "show all" rows, one per total, kept so their identity holds.
const moreRows = new Map<string, ResultItem>();

export function fileSection(query: string): Section | undefined {
  const q = query.trim().toLowerCase();
  // One character finds apps only: a file list for "a" is noise (D175: one or two characters
  // show apps and recent files first).
  if (q.length < 2) {
    return undefined;
  }
  const found = FILES
    .map((f) => ({ f, s: score(f.title.replace(/\.[a-z0-9]+$/, ""), q) }))
    .filter((x): x is { f: LauncherFile; s: number } => x.s !== undefined && x.s !== 5)
    .sort((x, y) => x.s - y.s || x.f.age - y.f.age || x.f.title.localeCompare(y.f.title));
  if (found.length === 0) {
    return undefined;
  }
  const shown: ResultItem[] = found.slice(0, MAX_FILES).map((x) => x.f);
  if (found.length > MAX_FILES) {
    const key = `${q}:${found.length}`;
    let more = moreRows.get(key);
    if (!more) {
      more = { id: `more-${moreRows.size}`, kind: "more", title: `Show All ${found.length} in Files`, detail: `"${query.trim()}"`, icon: search, hue: undefined };
      moreRows.set(key, more);
    }
    shown.push(more);
  }
  return { id: "files", title: "Files", items: shown, total: found.length };
}

export const RECENT: Section = { id: "recent", title: "Recent", items: RECENT_APPS, total: RECENT_APPS.length };

/** Every source answered at once, in their order: what the launcher shows when nothing is late. */
export function searchAll(query: string): Section[] {
  return [computedSection(query), appSection(query), fileSection(query)].filter((s): s is Section => s !== undefined);
}
