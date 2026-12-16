// Loading the entry files the canvas was pointed at, one at a time, so a file that fails to load
// is shown with its error and the others still work.
import { isEntry, type Entry } from "@rouge-kit/canvas";

export interface EntryFile {
  file: string;
  rel: string;
  group: string;
  load: () => Promise<Record<string, unknown>>;
}

export interface Item {
  id: string;
  title: string;
  group: string;
  rel: string;
  exportName: string;
  entry: Entry;
}

export interface FileError {
  rel: string;
  message: string;
  stack: string;
}

export interface Loaded {
  items: Item[];
  errors: FileError[];
}

export async function loadEntries(files: EntryFile[]): Promise<Loaded> {
  const items: Item[] = [];
  const errors: FileError[] = [];
  for (const f of files) {
    try {
      const mod = await f.load();
      const found: Item[] = [];
      for (const [name, v] of Object.entries(mod)) {
        if (!isEntry(v)) continue;
        found.push({ id: `${f.rel}#${name}`, title: v.title, group: v.group ?? f.group, rel: f.rel, exportName: name, entry: v });
      }
      found.sort((a, b) => a.entry.seq - b.entry.seq);
      items.push(...found);
    } catch (e) {
      const err = e as Error;
      errors.push({ rel: f.rel, message: err?.message ?? String(e), stack: err?.stack ?? "" });
    }
  }
  // Groups in the order they first appear; entries keep their order inside a group.
  const order = new Map<string, number>();
  for (const it of items) if (!order.has(it.group)) order.set(it.group, order.size);
  items.sort((a, b) => order.get(a.group)! - order.get(b.group)!);
  return { items, errors };
}

/** The entries whose group or title contains the filter text (case-insensitive). */
export function filterItems(items: Item[], filter: string): Item[] {
  const f = filter.trim().toLowerCase();
  if (!f) return items;
  return items.filter((it) => `${it.group}/${it.title}`.toLowerCase().includes(f));
}
