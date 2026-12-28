import type { EntryDetails, FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { DETAIL_BATCH } from "./folderReading.ts";
import { folderRows } from "./folderRows.ts";
import type { WindowState } from "./windowState.ts";

const OPEN_MS = 16;
const BUSY_MS = 100;
const DEFAULT_HEIGHT = 600;
const ROW_HEIGHT = 24;
const MAX_OPEN_ROWS = 64;

// A visit owns its observations until the table mounts. Keep the same
// subscriptions through the first range event, even for a slow read.
export class VisibleDetails {
  readonly path: string;
  readonly listing: FolderSnapshot;
  readonly values = new Map<string, EntryDetails | "busy" | undefined>();
  private readonly cache: Pick<FolderCache, "observeDetails">;
  private readonly active = new Map<string, () => void>();
  private notify?: () => void;
  private detach?: () => void;

  constructor(cache: Pick<FolderCache, "observeDetails">, path: string, listing: FolderSnapshot) {
    this.cache = cache;
    this.path = path;
    this.listing = listing;
  }

  async prepare(direction: WindowState["direction"], signal: AbortSignal, height = DEFAULT_HEIGHT) {
    if (signal.aborted || !this.listing.entries.length) return;
    const { rows, byName } = folderRows(this.listing, direction, "");
    // One batch covers the default frame. Estimate taller ones from the full
    // height and regular Table row interval until the first measured range.
    // All batches share the same deadline.
    const count = height > DEFAULT_HEIGHT ? Math.min(MAX_OPEN_ROWS, Math.ceil(height / ROW_HEIGHT)) : DETAIL_BATCH;
    const keys = rows.slice(0, count).map(row => row.name);
    await new Promise<void>(resolve => {
      const timer = setTimeout(resolve, OPEN_MS);
      const ready = () => {
        clearTimeout(timer);
        resolve();
      };
      const cancel = () => {
        this.close();
        ready();
      };
      signal.addEventListener("abort", cancel, { once: true });
      this.detach = () => signal.removeEventListener("abort", cancel);
      this.notify = () => {
        if (this.values.size === keys.length) ready();
      };
      this.update(keys, byName);
    });
    this.notify = undefined;
  }

  attach(refresh: () => void) {
    // The window releases its opening pin on subscription. From this layout
    // onward only the table can retire its observations.
    this.detach?.();
    this.detach = undefined;
    this.notify = refresh;
    return () => this.close();
  }

  private close() {
    this.notify = undefined;
    this.active.forEach(release => release());
    this.active.clear();
    this.values.clear();
  }

  update(keys: readonly string[], byName: ReadonlyMap<string, FolderEntry>) {
    const visible = new Set(keys);
    for (const [name, release] of this.active) {
      if (visible.has(name) && byName.has(name)) continue;
      release();
      this.active.delete(name);
      if (this.values.delete(name)) this.notify?.();
    }
    for (const name of keys) {
      const row = byName.get(name);
      if (!row || this.active.has(name)) continue;
      const busy = () => {
        this.values.set(name, "busy");
        this.notify?.();
      };
      let timer = setTimeout(busy, BUSY_MS);
      const release = this.cache.observeDetails(this.path, this.listing, row, (value, isRefreshing) => {
        clearTimeout(timer);
        if (isRefreshing) {
          this.values.delete(name);
          timer = setTimeout(busy, BUSY_MS);
        } else {
          this.values.set(name, value);
        }
        this.notify?.();
      });
      this.active.set(name, () => {
        clearTimeout(timer);
        release();
      });
    }
  }
}
