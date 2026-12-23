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
  readonly direction: WindowState["direction"];
  readonly collator: Intl.Collator;
  readonly result: FolderRows;
}>();

export function folderRows(
  snapshot: FolderSnapshot | undefined, direction: WindowState["direction"], search: string, collator = ORDER,
): FolderRows {
  const shared = snapshot && snapshot.error === undefined && !search ? snapshot : undefined;
  const previous = shared && prepared.get(shared);
  if (previous && previous.direction === direction && previous.collator === collator) {
    return previous.result;
  }

  const needle = search.toLocaleLowerCase();
  const rows = snapshot?.entries.filter(entry => !needle || (entry.label ?? entry.name).toLocaleLowerCase().includes(needle)) ?? [];
  const sign = direction === "ascending" ? 1 : -1;
  rows.sort((a, b) => {
    const isFolderA = a.kind === "directory";
    const isFolderB = b.kind === "directory";
    if (isFolderA !== isFolderB) {
      return isFolderA ? -1 : 1;
    }
    return sign * collator.compare(a.label ?? a.name, b.label ?? b.name);
  });
  const result = { rows, byName: new Map(rows.map(row => [row.name, row])) };
  if (shared) {
    prepared.set(shared, { direction, collator, result });
  }
  return result;
}
