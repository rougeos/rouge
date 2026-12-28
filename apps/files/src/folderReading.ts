import type { EntryDetails, FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { folderIndex } from "./folderRows.ts";

export const DETAIL_BATCH = 24;
const QUIET_MS = 65;
const BUDGET_MS = 1_200;

// One value per entry, including an explicit undefined for an unreadable row.
// Never publish a prefix, or mutate a map a subscriber may still hold.
type Reading = "pending" | "stopped" | ReadonlyMap<string, EntryDetails | undefined>;

type Reader = Pick<FolderCache, "get" | "observeDetails">;

export class FolderReading {
  private readonly cache: Reader;
  private readonly path: string;
  private readonly listing: FolderSnapshot;
  private readonly listeners = new Set<() => void>();
  private readonly active = new Map<string, () => void>();
  private readonly dirty = new Set<FolderEntry>();
  private readonly groups = new Map<string, Set<FolderEntry>>();
  private readonly unmeasured = new Set<FolderEntry>();
  private readonly values = new Map<string, EntryDetails | undefined>();
  private next = 0;
  private repairs = 0;
  private lastEdit = -Infinity;
  private deadline = 0;
  private timer?: NodeJS.Timeout;
  private quiet?: NodeJS.Timeout;
  current: Reading = "pending";

  constructor(cache: Reader, path: string, listing: FolderSnapshot) {
    this.cache = cache;
    this.path = path;
    this.listing = listing;
  }

  subscribe(notify: () => void) {
    const listener = () => notify();
    this.listeners.add(listener);
    if (this.listeners.size === 1) this.advance();
    return () => {
      this.listeners.delete(listener);
      if (this.listeners.size) return false;
      this.stop();
      return true;
    };
  }

  private publish(next: Reading) {
    if (this.current === next) return;
    this.current = next;
    this.listeners.forEach(listener => listener());
  }

  stop() {
    clearTimeout(this.timer);
    clearTimeout(this.quiet);
    this.active.forEach(release => release());
    this.active.clear();
    this.dirty.clear();
    this.values.clear();
    this.groups.clear();
    this.unmeasured.clear();
    this.publish("stopped");
  }

  // Called before the normal visible observations are invalidated. Retire
  // an in-flight observation so the cache won't retry it on our behalf.
  invalidate(name?: string) {
    if (this.current === "stopped") return;
    const row = name && folderIndex(this.listing).get(name);
    if (!row) return this.stop();

    const now = performance.now();
    // A short pause can start a repair, but only a full quiet budget
    // between successful readings starts a new allowance.
    if (now - this.lastEdit >= BUDGET_MS && !this.timer) {
      this.repairs = 0;
      this.deadline = now + BUDGET_MS;
    }
    this.lastEdit = now;
    if (now >= this.deadline) return this.stop();
    this.timer ??= setTimeout(() => this.stop(), Math.ceil(this.deadline - now));

    if (this.dirty.has(row)) return;
    const prior = this.values.get(row.name);
    if (!prior) {
      // If the first read later reveals a link, a previously measured
      // sibling may already be stale. Don't assume both names were sent.
      this.unmeasured.add(row);
      if (this.unmeasured.size > DETAIL_BATCH) return this.stop();
      if (!this.active.has(row.name) && !this.values.has(row.name)) return;
    }
    const group = prior?.linkGroup ? this.groups.get(prior.linkGroup) : undefined;
    // Another name for this file might still be in a batch sampled
    // before the edit. Only repair a group once all names are known.
    if (group && this.values.size !== this.listing.entries.length) return this.stop();
    for (const item of group ?? [row]) {
      this.active.get(item.name)?.();
      this.active.delete(item.name);
      this.dirty.add(item);
      if (this.dirty.size > DETAIL_BATCH) return this.stop();
    }
    this.publish("pending");
  }

  // Continue after a batch or after a refresh kept this exact listing.
  advance() {
    if (this.current !== "pending" || this.active.size || this.cache.get(this.path) !== this.listing) return;
    if (this.timer && performance.now() >= this.deadline) return this.stop();
    const rows = this.listing.entries;
    let batch: readonly FolderEntry[];
    if (this.next < rows.length) {
      batch = rows.slice(this.next, this.next + DETAIL_BATCH);
      this.next += batch.length;
    } else if (this.dirty.size) {
      if (this.repairs + this.dirty.size > DETAIL_BATCH) return this.stop();
      const wait = this.lastEdit + QUIET_MS - performance.now();
      if (wait > 0) {
        clearTimeout(this.quiet);
        this.quiet = setTimeout(() => this.advance(), Math.ceil(wait));
        return;
      }
      batch = [...this.dirty];
      this.dirty.clear();
      this.repairs += batch.length;
    } else {
      if (this.values.size !== rows.length) return this.stop();
      clearTimeout(this.timer);
      this.timer = undefined;
      this.publish(new Map(this.values));
      return;
    }

    for (const row of batch) {
      if (!this.listeners.size || this.current !== "pending") break;
      let received = false;
      const release = this.cache.observeDetails(this.path, this.listing, row, info => {
        received = true;
        if (this.unmeasured.delete(row) && (!info || info.linkGroup)) return this.stop();
        const previous = this.values.get(row.name);
        if (previous && previous.linkGroup !== info?.linkGroup) return this.stop();
        if (info?.linkGroup) {
          const group = this.groups.get(info.linkGroup) ?? new Set<FolderEntry>();
          group.add(row);
          this.groups.set(info.linkGroup, group);
        }
        this.values.set(row.name, info);
        this.active.get(row.name)?.();
        this.active.delete(row.name);
        if (!this.active.size) queueMicrotask(() => this.advance());
      });
      // A refused observation can report undefined synchronously.
      if (received) release();
      else this.active.set(row.name, release);
    }
  }
}
