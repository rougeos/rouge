import type { FolderEntry, FolderSnapshot } from "./folderCache.ts";
import type { WindowState } from "./windowState.ts";

interface FolderRows {
  readonly rows: readonly FolderEntry[];
  readonly byName: ReadonlyMap<string, FolderEntry>;
}

const ORDER = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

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
  snapshot: FolderSnapshot | undefined, direction: WindowState["direction"], search: string, collator = ORDER,
): FolderRows {
  const shared = snapshot && snapshot.error === undefined && !search ? snapshot : undefined;
  const previous = shared && prepared.get(shared)?.order;
  if (previous && previous.direction === direction && previous.collator === collator) {
    return previous.result;
  }

  let rows: FolderEntry[];
  if (snapshot && search) {
    // Only capital I can need special casing in an entirely ASCII name.
    const language = new Intl.Locale(collator.resolvedOptions().locale).language;
    const usesPlainI = "I".toLocaleLowerCase(language) === "i";
    const fold = (text: string) => (usesPlainI || !text.includes("I")) && !/\P{ASCII}/u.test(text)
      ? text.toLowerCase()
      : text.normalize("NFC").toLocaleLowerCase(language).normalize("NFC");
    // Normalize only for comparison. Two spellings can name different files.
    const needle = fold(search);
    rows = snapshot.entries.filter(entry => fold(entry.label ?? entry.name).includes(needle));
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
