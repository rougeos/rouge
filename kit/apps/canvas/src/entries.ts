// Loading the entry files the canvas was pointed at, one at a time, so a file that fails to load
// is shown with its error and the others still work.
import { existsSync } from "node:fs";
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
  /** The entry files read: the list as it was when this load started. */
  files: EntryFile[];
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
      // A file deleted since the list was made (a list read before a deletion lands, or a
      // checkout that removes files under a running canvas) is gone, not failed: its entries
      // leave the list and nothing is reported.
      if (!existsSync(f.file)) continue;
      const err = e as Error;
      errors.push({ rel: f.rel, message: err?.message ?? String(e), stack: err?.stack ?? "" });
    }
  }
  // The top-level groups in the sidebar's order (TOP_GROUPS), then any other in the order it
  // first appears; inside a top-level group, the groups SUBGROUPS orders first, then the others
  // in the order they first appear; entries keep their order inside a group.
  const order = new Map<string, number>();
  for (const it of items) if (!order.has(it.group)) order.set(it.group, order.size);
  const top = (g: string) => { const i = TOP_GROUPS.indexOf(g.split("/")[0]!); return i < 0 ? TOP_GROUPS.length : i; };
  const sub = (g: string) => { const i = SUBGROUPS.indexOf(g); return i < 0 ? SUBGROUPS.length : i; };
  items.sort((a, b) => top(a.group) - top(b.group) || sub(a.group) - sub(b.group) || order.get(a.group)! - order.get(b.group)!);
  return { files, items, errors };
}

/**
 * The sidebar's top-level groups, in order (apps/canvas/README.md, "Where an entry goes"): a
 * page goes in the first that fits. Tokens and primitives several components use; one group per
 * component; the code examples; components put together as apps put them; whole apps and
 * screens; measurements, trials and checks' fixtures.
 */
export const TOP_GROUPS = ["Foundations", "Components", "Code examples", "Patterns", "Prototypes", "Lab"];

/**
 * Groups whose order is set, not left to the files' order: Foundations from type to motion, so
 * that the canvas opens, on a first start, on a still page (the motion pages play by
 * themselves).
 */
export const SUBGROUPS = ["Type", "Color", "Layout", "Corners", "Shadows", "Focus", "Icons", "Motion"].map((g) => `Foundations/${g}`);

/** The entries the sidebar lists: not hidden ones (fixtures for checks) unless `showHidden`. */
export function listedItems(items: Item[], showHidden: boolean): Item[] {
  return showHidden ? items : items.filter((it) => !it.entry.hidden);
}

/** The listed entries whose group, title or one of its keywords contains the filter text (case-insensitive). */
export function filterItems(items: Item[], filter: string, showHidden = false): Item[] {
  const listed = listedItems(items, showHidden);
  const f = filter.trim().toLowerCase();
  if (!f) return listed;
  return listed.filter((it) => [`${it.group}/${it.title}`, ...(it.entry.keywords ?? [])].some((s) => s.toLowerCase().includes(f)));
}
