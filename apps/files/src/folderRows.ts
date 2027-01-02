import { currentLanguage, languageTag } from "@rouge-kit/intl";
import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import type { WindowState } from "./windowState.ts";

interface FolderRows {
  readonly rows: readonly FolderEntry[];
  readonly byName: ReadonlyMap<string, FolderEntry>;
}

export function renameTarget(byName: FolderRows["byName"], keys: readonly string[]) {
  const row = keys.length === 1 ? byName.get(keys[0]) : undefined;
  return row?.kind === "file" || row?.kind === "directory" ? row : undefined;
}

// Names are sorted and searched by the app's language. One collator for each language, asked for
// once a listing, never for a row.
const ORDERS = new Map<string, Intl.Collator>();
function appOrder() {
  const language = languageTag(currentLanguage());
  const made = ORDERS.get(language) ?? new Intl.Collator(language, { numeric: true, sensitivity: "base" });
  ORDERS.set(language, made);
  return made;
}
const shortened = new WeakMap<FolderSnapshot, { readonly collator: Intl.Collator; readonly result: ReadonlyMap<string, FolderEntry> }>();

// Keep only the last unfiltered order of a completed listing. Neither a
// search nor an idle index should extend the lifetime of the snapshot.
const prepared = new WeakMap<FolderSnapshot, {
  readonly byName: FolderRows["byName"];
  readonly order?: {
    readonly direction: WindowState["direction"];
    readonly collator: Intl.Collator;
    readonly result: FolderRows;
  };
}>();

function indexNames(entries: readonly FolderEntry[]) {
  const byName = new Map<string, FolderEntry>();
  for (const row of entries) byName.set(row.name, row);
  return byName;
}

function foldFor(collator: Intl.Collator) {
  // Only capital I can need special casing in an entirely ASCII name.
  const language = new Intl.Locale(collator.resolvedOptions().locale).language;
  const usesPlainI = "I".toLocaleLowerCase(language) === "i";
  return (text: string) => (usesPlainI || !text.includes("I")) && !/\P{ASCII}/u.test(text)
    ? text.toLowerCase()
    : text.normalize("NFC").toLocaleLowerCase(language).normalize("NFC");
}

// Normalize only for comparison. Two spellings can name different files.
export function searchMatch(search: string, collator = appOrder()) {
  const fold = foldFor(collator);
  const needle = fold(search);
  return (name: string) => fold(name).includes(needle);
}

// Only the Files list and its editor use these labels. Keep a separate row
// for a shortened name: Table caches cell text by row identity, and a sibling
// arriving in the next listing may make a previously hidden ending necessary.
export function shortenedRows(snapshot: FolderSnapshot | undefined) {
  if (!snapshot || snapshot.error !== undefined) return undefined;
  const collator = appOrder();
  const existing = shortened.get(snapshot);
  if (existing?.collator === collator) return existing.result;

  const fold = foldFor(collator);
  const candidates = new Map<string, FolderEntry | undefined>();
  for (const row of snapshot.entries) {
    if (row.kind !== "file" || row.name.startsWith("\0") || row.label && row.label !== row.name) continue;
    const simple = /^([^.]+)\.(jpg|pdf|txt|png)$/i.exec(row.name);
    if (!simple) continue;
    const key = fold(simple[1]);
    candidates.set(key, candidates.has(key) ? undefined : { ...row, label: simple[1] });
  }
  // A short name never contains a dot. A bare name, including a directory
  // or escaped byte label, reserves that spelling even outside the search.
  if (candidates.size) {
    for (const row of snapshot.entries) {
      const name = row.label ?? row.name;
      if (!name.includes(".")) candidates.delete(fold(name));
    }
  }
  const result = new Map<string, FolderEntry>();
  for (const row of candidates.values()) {
    if (row) result.set(row.name, row);
  }
  shortened.set(snapshot, { collator, result });
  return result;
}

// A restore can check names before any view needs the folder in order.
// Keep the same exact-key index when a view sorts or reverses the rows.
export function cachedFolderIndex(snapshot: FolderSnapshot) {
  return prepared.get(snapshot)?.byName;
}

export function folderIndex(snapshot: FolderSnapshot): FolderRows["byName"] {
  const existing = cachedFolderIndex(snapshot);
  if (existing) return existing;
  const byName = indexNames(snapshot.entries);
  if (snapshot.error === undefined) prepared.set(snapshot, { byName });
  return byName;
}

export function folderRows(
  snapshot: FolderSnapshot | undefined, direction: WindowState["direction"], search: string, collator = appOrder(),
): FolderRows {
  const shared = snapshot && snapshot.error === undefined && !search ? snapshot : undefined;
  const previous = shared && prepared.get(shared)?.order;
  if (previous && previous.direction === direction && previous.collator === collator) {
    return previous.result;
  }

  let rows: FolderEntry[];
  if (snapshot && search) {
    const matches = searchMatch(search, collator);
    rows = snapshot.entries.filter(entry => matches(entry.label ?? entry.name));
  } else {
    rows = snapshot?.entries.slice() ?? [];
  }
  const sign = direction === "ascending" ? 1 : -1;
  rows.sort((a, b) => {
    const isFolderA = a.kind === "directory";
    const isFolderB = b.kind === "directory";
    if (isFolderA !== isFolderB) {
      return isFolderA ? -1 : 1;
    }
    return sign * collator.compare(a.label ?? a.name, b.label ?? b.name);
  });
  const result = { rows, byName: shared ? folderIndex(shared) : indexNames(rows) };
  if (shared) {
    prepared.set(shared, { byName: result.byName, order: { direction, collator, result } });
  }
  return result;
}
