import { randomUUID, type UUID } from "node:crypto";
import { constants, fstat, watch, type BigIntStats, type FSWatcher } from "node:fs";
import { access, lstat, mkdir, open, opendir, readdir, type FileHandle } from "node:fs/promises";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { setImmediate as nextTurn } from "node:timers/promises";
import { promisify, types } from "node:util";
import type { FilePath } from "@rouge-kit/apps";
import {
  createFolder, identifyEntries, moveToTrash, moveWithoutReplacing, openFolder, openRegularFile, putBack, readTrashRecord, removeFromTrash,
  type DirectoryIdentities, type FileFacts,
  type linkedFolders, type MoveResult, type OpenFile, type OpenResult, type PutBackResult, type TrashResult,
} from "@rouge-kit/fs";
import type { ShownItem } from "@rouge-kit/apps";
import { t } from "@rouge-kit/intl";
import type { OpenedVolume } from "@rouge-kit/system/disks";
import { accountPath, HOME_NAMES, HOME_PATH, isLookOnly, isWindowPath } from "./accountPlaces.ts";
import { byteNames, isNameKey, isTextName, nameBytes, nameKey } from "./byteNames.ts";
import { isPreviewName } from "./fileKinds.ts";
import { DETAIL_BATCH, FolderReading } from "./folderReading.ts";
import { cachedFolderIndex, folderIndex } from "./folderRows.ts";
import { entryBytes, entryKind, originalPath, readTrashItem, trashEntry, type HomeTrash, type TrashEntry, type TrashItem } from "./homeTrash.ts";
import { accountFolder } from "../../accountFolders.ts";
import type { ThumbnailStore } from "./visiblePictures.ts";
import { TRASH_PATH } from "./trashPath.ts";
import type { WindowState } from "./windowState.ts";

import { movedItem, sourceMoves, transferProducer } from "./transferProducer.ts";
import type { TransferRequests } from "./transferRequests.ts";
import { numberedName, TransferQueue, type TransferBinding, type TransferHost, type TransferProducer, type TransferRequest } from "./transferQueue.ts";

export interface FolderEntry {
  readonly label?: string;
  readonly name: string;
  readonly kind: "directory" | "file" | "symlink" | "other";
  /** Home's Trash row, while there is something in the Trash. */
  readonly isFull?: true;
}

export interface EntryDetails {
  readonly mtimeNs: bigint;
  readonly size?: bigint;
  // Only for grouping hard links within the current listing.
  readonly linkGroup?: string;
}

// An invalidation withdraws the value while a fresh read is pending.
// A completed lookup with no value is a distinct, unavailable result.
type DetailReader = (value: EntryDetails | undefined, isRefreshing?: true) => void;

export interface StaleListing {
  readonly kind: "staleListing";
  readonly sameListing?: Promise<boolean>;
}

type Opened = Extract<OpenResult, { kind: "opened" }>;
const statFile = promisify(fstat);

function sameFile(a: FileFacts, b: FileFacts) {
  return a.dev === b.dev && a.ino === b.ino && a.size === b.size && a.mtimeNs === b.mtimeNs && a.ctimeNs === b.ctimeNs;
}

function matchingStamp(original: BigIntStats, now: BigIntStats) {
  if (original.dev === now.dev && original.ino === now.ino) {
    return `${now.dev}:${now.ino}:${now.mtimeNs}:${now.ctimeNs}`;
  }
}

// Home's rows carry their names as the interface says them, in the language of the moment.
function homeRow(name: (typeof HOME_NAMES)[number], isFull?: true): FolderEntry {
  const row = { name, kind: "directory" as const, ...isFull && { isFull } };
  return Object.defineProperty(row, "label", {
    enumerable: true,
    get: () => name === "apps" ? t.string`Apps` : name === "config" ? t.string`Config`
      : name === "files" ? t.string`Files` : t.string`Trash`,
  });
}

// One row for each, kept, so that a listing read again is the same listing.
const HOME_ROWS = new Map(HOME_NAMES.map(name => [name, homeRow(name)]));
const FULL_TRASH_ROW = homeRow("trash", true);

// What Files never writes into. The menus do not offer it, and this is where it is refused.
function lookOnly() {
  return Object.assign(new Error(), { code: "EROFS" });
}

const refused = { kind: "failed", code: "EROFS" } as const;

function missingFolder(error: NodeJS.ErrnoException) {
  if (error.code !== "ENOENT" && error.code !== "ENOTDIR" && error.code !== "ELOOP") throw error;
  return undefined;
}

function staleEntry() {
  return Object.assign(new Error(), { code: "ESTALE" });
}

export interface FolderSnapshot {
  readonly entries: readonly FolderEntry[];
  readonly error?: string;
}

interface ListedFolder {
  readonly path: string;
  readonly listing: FolderSnapshot;
}

interface TransferDestination extends ListedFolder {
  // A local chooser selected this entry in its parent before we listed it.
  readonly chosenIdentity?: Uint8Array;
}

export interface SelectedFiles extends ListedFolder {
  readonly entries: readonly FolderEntry[];
}

type TransferRefusal = { kind: "staleListing" | "canceled" | "unsupported" } | { kind: "failed"; code: string };

// Budgets cover all hints and idle windows. A visible folder always gets a full listing.
const MAX_FOLDERS = 16;
const MAX_ENTRIES = 20_000;
const MAX_READS = 3;
const TRANSFER_BATCH = 4096;
const RETRY_MS = 2_000;

class FolderDetails {
  readonly readers = new Map<string, Set<DetailReader>>();
  readonly requested = new Set<string>();

  invalidate(name?: string) {
    const clear = (readers: Set<DetailReader>, key: string) => {
      this.requested.add(key);
      readers.forEach(reader => reader(undefined, true));
    };
    if (name) {
      const readers = this.readers.get(name);
      if (readers) {
        clear(readers, name);
      }
    } else {
      this.readers.forEach(clear);
    }
  }
}

interface PendingRead {
  readonly isSubscription: boolean;
  readonly promise: Promise<void>;
  readonly resolve: () => void;
  waiters?: Set<() => void>;
}

// Share one callback on the refresh. A scroll can retire many rows before
// it finishes, and a callback attached to a promise cannot be removed.
function refreshWaiters(pending: PendingRead) {
  if (!pending.waiters) {
    const waiters = new Set<() => void>();
    pending.waiters = waiters;
    void pending.promise.then(() => waiters.forEach(finish => finish()));
  }
  return pending.waiters;
}

function sameAfterRefresh(pending: PendingRead, signal: AbortSignal, isCurrent: () => boolean) {
  const waiters = refreshWaiters(pending);
  return new Promise<boolean>(resolve => {
    const finish = () => {
      waiters.delete(finish);
      signal.removeEventListener("abort", finish);
      resolve(!signal.aborted && isCurrent());
    };
    waiters.add(finish);
    signal.addEventListener("abort", finish);
  });
}

export type TrashProof =
  | { readonly kind: "identified"; readonly parent: Uint8Array; readonly item: Uint8Array }
  | { readonly kind: "failed"; readonly code: string }
  | { readonly kind: "missing" | "invalidName" | "unsupported" };

/** One item of Trash as the person was asked about it: what it is, and what proves it is still that. */
export interface ConfirmedTrash {
  readonly key: string;
  readonly name: string;
  readonly isFolder: boolean;
  /** Set where another row has the same name: what the question adds to tell them apart. */
  readonly twin?: {
    readonly show: "folder" | "date" | "both"; readonly folder: string | undefined; readonly trashedAt: number | undefined;
  };
  /** `changed`: another item has the name by now. `unsupported`: nothing can prove which it is. */
  readonly proof: { readonly item: Uint8Array; readonly record?: Uint8Array } | "changed" | "unsupported";
}

export type RemovalReason = "changed" | "kept" | "denied" | "otherDisk" | "failed" | "noTrash" | "unknown" | "stopped";

export interface TrashRemoval {
  readonly removed: readonly ConfirmedTrash[];
  /** What was confirmed and had left Trash by its turn, by another hand: put back or removed. */
  readonly gone: readonly ConfirmedTrash[];
  /** What was confirmed and not removed, in the order asked. `isPartly`: something of it is gone. */
  readonly left: readonly { readonly item: ConfirmedTrash; readonly reason: RemovalReason; readonly isPartly: boolean }[];
}

// One name's one item: two names of one file share an identity.
function deletedKey(key: string, item: Uint8Array) {
  return `${key}\0${Buffer.from(item).toString("hex")}`;
}

function removalReason(code: string): RemovalReason {
  return code === "EACCES" || code === "EPERM" || code === "EROFS" ? "denied" : "failed";
}

class Folder {
  readonly listeners = new Set<() => void>();
  accessReaders?: Set<(refreshed: Promise<void>) => void>;
  snapshot?: FolderSnapshot;
  watcher?: FSWatcher;
  watchStamp?: string;
  retry?: NodeJS.Timeout;
  identity?: string;
  stamp?: string;
  pending?: PendingRead;
  reading = false;
  dirty = false;
  isStale = false;
  hasWaitingReader = false;
  changedPreviews?: Set<string> | "all";
  details?: FolderDetails;
  sortReading?: FolderReading;
  // A scroll can replace every subscriber before the previous stat returns.
  readingDetails = false;
}

type ReadListing = (directory: string, info: BigIntStats) => Promise<FolderSnapshot | undefined>;
// Recheck the stamp only while the batch still has a waiting reader.
type ReadDetails = (directory: string) => Promise<boolean>;

// Share snapshots and watches only within one root. Both entry points keep
// Node's access to a directory inside the lifetime of its open handle.
abstract class FolderListings {
  protected readonly folders = new Map<string, Folder>();
  protected closed = false;
  private reads = 0;

  protected abstract listDirectory(path: string, read: ReadListing): Promise<FolderSnapshot | undefined>;
  protected abstract inspectDirectory(path: string, read: ReadDetails): Promise<string | undefined>;
  /** Only the account's cache has a Trash. */
  protected isTrashFull(): Promise<boolean> {
    return Promise.resolve(false);
  }

  // A reader already displaying this folder may keep the last complete listing
  // until the replacement is ready. Never offer it as the first frame of a visit.
  get(path: string, isCurrentReader = false): FolderSnapshot | undefined {
    if (this.closed) return;
    const folder = this.folders.get(path);
    if (folder?.isStale && !isCurrentReader) {
      // Even a refresh returning identical rows must wake a waiting reader.
      folder.hasWaitingReader = true;
      return undefined;
    }
    return folder?.snapshot;
  }

  // A closing view can already have gone away when its reading stops.
  // One failed callback must not strand another view's watches or readers.
  private listener(notify: () => void) {
    return () => {
      try {
        notify();
      } catch (error) {
        if (!this.closed) throw error;
      }
    };
  }

  subscribe(path: string, listener: () => void): () => void {
    const folder = this.acquire(path);
    const notify = this.listener(listener);
    folder.listeners.add(notify);
    this.trim();
    if (!folder.snapshot || !folder.watcher) {
      this.request(folder, true);
    }
    return () => {
      folder.listeners.delete(notify);
      this.trim();
    };
  }

  // Subscribing without a watch rechecks the listing. Its frame can
  // arrive first. Join just that read, never a retry or a new listing.
  pendingMountRead(path: string, listing: FolderSnapshot, signal: AbortSignal) {
    const folder = this.folders.get(path);
    if (signal.aborted || !folder?.pending?.isSubscription || folder.dirty || folder.snapshot !== listing) {
      return;
    }
    const { stamp } = folder;
    return sameAfterRefresh(folder.pending, signal, () => this.folders.get(path) === folder
      && !folder.isStale && folder.snapshot === listing && folder.stamp === stamp);
  }

  // The browser already holds this folder open. Listen to its existing
  // retries without starting a read or waiting for one during launch.
  deferUntilReadable(path: string, signal: AbortSignal, resume: () => void): boolean {
    const folder = this.folders.get(path);
    if (!folder?.snapshot?.error || signal.aborted) {
      return false;
    }
    const stop = () => { folder.listeners.delete(notify); };
    const notify = () => {
      const listing = this.get(path);
      if (!listing || listing.error) {
        return;
      }
      stop();
      signal.removeEventListener("abort", stop);
      resume();
    };
    folder.listeners.add(notify);
    signal.addEventListener("abort", stop, { once: true });
    return true;
  }

  // Only size and date order need observations beyond the visible rows.
  sortReading(path: string, listing: FolderSnapshot) {
    const folder = this.folders.get(path);
    if (folder?.snapshot !== listing || listing.error || !folder.watcher) return "stopped";
    return folder.sortReading?.current ?? "pending";
  }

  subscribeSort(path: string, listing: FolderSnapshot, notify: () => void): () => void {
    const folder = this.folders.get(path);
    if (folder?.snapshot !== listing || listing.error) return () => {};
    const reading = folder.sortReading ??= new FolderReading(this, path, listing);
    if (!folder.watcher) reading.stop();
    const release = reading.subscribe(this.listener(notify));
    return () => {
      if (release() && folder.sortReading === reading) {
        folder.sortReading = undefined;
        this.trim();
      }
    };
  }

  // Subscribe for the lifetime of a displayed entry and its listing. A new
  // reader asks again: an edit through another hard link can miss this watch.
  observeDetails(path: string, listing: FolderSnapshot, entry: FolderEntry, receive: DetailReader): () => void {
    const folder = this.folders.get(path);
    if (!folder || folder.snapshot !== listing || listing.error
      || !isNameKey(entry.name) || folderIndex(listing).get(entry.name) !== entry) {
      receive(undefined);
      return () => {};
    }
    const { name } = entry;
    const details = folder.details ??= new FolderDetails();
    const readers = details.readers.get(name) ?? new Set<DetailReader>();
    const reader: DetailReader = (value, isRefreshing) => receive(value, isRefreshing);
    readers.add(reader);
    details.readers.set(name, readers);
    details.requested.add(name);
    void this.readDetails(path, folder);
    return () => {
      readers.delete(reader);
      if (!readers.size && details.readers.get(name) === readers) {
        details.readers.delete(name);
        details.requested.delete(name);
        if (!details.readers.size && folder.details === details) {
          folder.details = undefined;
          this.trim();
        }
      }
    };
  }

  // Only a file has a logical byte count. Other entries have their own
  // modification date, never the size or date of a link's target.
  private async readDetails(path: string, folder: Folder) {
    const { details, stamp } = folder;
    if (!details || !stamp || folder.readingDetails || folder.isStale || !details.requested.size) {
      return;
    }
    const { requested } = details;
    folder.readingDetails = true;
    // Group requests from the same turn. Bound each batch even when a view
    // asks for an entire directory, and release a closed view between calls.
    await Promise.resolve();
    const batch: string[] = [];
    for (const name of requested) {
      requested.delete(name);
      batch.push(name);
      if (batch.length === DETAIL_BATCH) {
        break;
      }
    }
    const current = (name: string) => folder.details === details && details.readers.has(name) && !requested.has(name);
    const results = new Map<string, EntryDetails>();
    try {
      if (batch.length && !folder.isStale && folder.details === details) {
        const checked = await this.inspectDirectory(path, async directory => {
          const prefix = Buffer.from(directory + "/");
          for (const name of batch) {
            if (!current(name)) {
              continue;
            }
            if (folder.isStale) {
              requested.add(name);
              continue;
            }
            const info = await lstat(Buffer.concat([prefix, entryBytes(name)]), { bigint: true }).catch(() => undefined);
            if (info) {
              const value = { mtimeNs: info.mtimeNs, size: info.isFile() ? info.size : undefined };
              results.set(name, info.nlink > 1n && !info.isDirectory()
                ? { ...value, linkGroup: `${info.dev}:${info.ino}` } : value);
            }
          }
          return batch.some(current);
        });
        if (checked !== stamp) {
          results.clear();
        }
      }
    } catch {
      results.clear();
    }
    folder.readingDetails = false;
    for (const name of batch) {
      if (!current(name)) {
        continue;
      }
      if (folder.isStale) {
        requested.add(name);
      } else {
        details.readers.get(name)?.forEach(reader => {
          if (current(name)) {
            reader(results.get(name));
          }
        });
      }
    }
    void this.readDetails(path, folder);
  }

  preload(path: string): Promise<void> {
    const folder = this.acquire(path);
    this.trim();
    if (!this.folders.has(path) || (folder.snapshot && folder.watcher && !folder.pending)) {
      return Promise.resolve();
    }
    return this.request(folder);
  }

  // A window may open in the same turn as a rename, before the watch fires.
  // Validate the pinned folder's identity and timestamps, even if an earlier
  // read was already in flight. Ordinary hints skip this check.
  async prepareForOpen(path: string): Promise<void> {
    const folder = this.acquire(path);
    this.trim();
    if (folder.pending) {
      await folder.pending.promise;
      // A failed read drops the watch. The folder may already have
      // returned before this visit, so check again even without a watch.
      if (!folder.watcher && !folder.snapshot?.error) {
        return;
      }
    }
    if (this.folders.get(path) === folder) {
      await this.request(folder);
    }
  }

  close(): void {
    this.closed = true;
    this.folders.forEach((folder, path) => this.drop(path, folder));
  }

  private acquire(path: string): Folder {
    if (this.closed) {
      throw new Error("Folder cache closed");
    }
    // A place outside Files starts with a slash (accountPlaces.ts).
    const relative = isLookOnly(path) && isWindowPath(path) ? path.slice(1) : path;
    for (const part of relative ? relative.split("/") : []) {
      if (!isNameKey(part)) {
        throw new TypeError("Expected a relative folder key");
      }
    }
    const folder = this.folders.get(path) ?? new Folder();
    this.folders.delete(path);
    this.folders.set(path, folder);
    return folder;
  }

  private drop(path: string, folder: Folder): void {
    this.folders.delete(path);
    folder.sortReading?.stop();
    folder.details = undefined;
    clearTimeout(folder.retry);
    folder.watcher?.close();
    folder.pending?.resolve();
  }

  private trim(): void {
    let entries = 0;
    this.folders.forEach(folder => {
      entries += folder.snapshot?.entries.length ?? 0;
    });
    // Prefer retaining the root while no window is open.
    const idle = [...this.folders].filter(([, folder]) => !folder.listeners.size && !folder.details && !folder.sortReading);
    idle.sort(([a], [b]) => Number(!a) - Number(!b));
    for (const [path, folder] of idle) {
      if (entries <= MAX_ENTRIES && this.folders.size <= MAX_FOLDERS) {
        break;
      }
      entries -= folder.snapshot?.entries.length ?? 0;
      this.drop(path, folder);
    }
  }

  protected invalidate(folder: Folder, name?: string): Promise<void> {
    folder.isStale = true;
    folder.dirty = true;
    folder.sortReading?.invalidate(name);
    folder.details?.invalidate(name);
    return this.request(folder);
  }

  private request(folder: Folder, isSubscription = false): Promise<void> {
    if (!folder.watcher && folder.snapshot && !folder.isStale) {
      folder.isStale = true;
      folder.details?.invalidate();
    }
    if (!folder.pending) {
      let resolve!: () => void;
      const promise = new Promise<void>(done => { resolve = done; });
      folder.pending = { isSubscription, promise, resolve };
    }
    const { promise } = folder.pending;
    if (folder.isStale) {
      folder.accessReaders?.forEach(invalidate => invalidate(promise));
    }
    this.pump();
    return promise;
  }

  private pump(): void {
    while (this.reads < MAX_READS) {
      const ready = [...this.folders].filter(([, folder]) => folder.pending && !folder.reading);
      const next = ready.find(([, folder]) => folder.listeners.size) ?? ready.at(-1);
      if (!next) {
        return;
      }
      const [path, folder] = next;
      this.reads++;
      folder.reading = true;
      void this.refresh(path, folder).finally(() => {
        this.reads--;
        folder.reading = false;
        this.pump();
      });
    }
  }

  private async refresh(path: string, folder: Folder): Promise<void> {
    const present = () => this.folders.get(path) === folder;
    const changed = (event: string, name: string | null, watchedName: string) => {
      if (!present()) {
        return;
      }
      // Moving a parent need not send events to watches on its descendants.
      // A self-rename can arrive as "change" on macOS or name the watch
      // descriptor on Linux. In either case recheck the subtree.
      const self = !name || name.includes("\uFFFD") || name === watchedName || name === basename(path);
      void this.invalidate(folder, self ? undefined : name);
      // Keep changes through superseded reads. If the watch can't identify a
      // file or a burst outgrows the cache budget, reconsider every preview instead.
      if (self) {
        folder.watchStamp = undefined;
        folder.changedPreviews = "all";
      } else if (isPreviewName(name) && folder.changedPreviews !== "all" && folder.snapshot) {
        folder.changedPreviews ??= new Set();
        folder.changedPreviews.add(name);
        if (folder.changedPreviews.size > MAX_ENTRIES) {
          folder.changedPreviews = "all";
        }
      }
      if (self || event === "rename") {
        const prefix = path ? path + "/" : "";
        const child = prefix + name;
        this.folders.forEach((item, key) => {
          const affected = self ? key.startsWith(prefix) : key === child || key.startsWith(child + "/");
          if (key !== path && affected) {
            item.watchStamp = undefined;
            item.changedPreviews = "all";
            void this.invalidate(item);
          }
        });
      }
    };
    clearTimeout(folder.retry);
    // Linux need not report an unwatched intermediate directory moving.
    // Reopen deep paths periodically from the same root.
    // On macOS also cover missed events during watch setup.
    const verifyPath = process.platform === "darwin" || path.includes("/");
    // Home's Trash row follows what is in the Trash, which changes nothing of the account folder
    // itself: its few rows are looked at again each time.
    const checkStamp = !folder.dirty && folder.watcher && path !== HOME_PATH;
    folder.dirty = false;
    let snapshot: FolderSnapshot | undefined;
    let identity: string | undefined;
    let stamp: string | undefined;
    const list: ReadListing = async (directory, { dev, ino, mtimeNs, ctimeNs }) => {
      if (!present() || folder.dirty) {
        return;
      }
      identity = `${dev}:${ino}`;
      stamp = `${identity}:${mtimeNs}:${ctimeNs}`;
      if (checkStamp && !folder.isStale && stamp === folder.stamp && stamp === folder.watchStamp) {
        folder.pending?.resolve();
        folder.pending = undefined;
        if (verifyPath) {
          this.retry(path, folder);
        }
        return;
      }
      // A window can reopen after a replacement but before the watch fires.
      if (folder.stamp && folder.stamp !== stamp && (!folder.isStale || !folder.watcher)) {
        folder.changedPreviews = "all";
        folder.details?.invalidate();
      }
      folder.isStale = true;
      // Closing a watch can discard queued edits to siblings. Keep it across
      // reads of the same directory, but reattach before enumerating after
      // a possible move. A superseded read may already have changed the watch.
      if (folder.watchStamp !== stamp) {
        folder.sortReading?.stop();
        folder.watcher?.close();
        folder.watcher = undefined;
      }
      if (!present()) return;
      try {
        if (!folder.watcher && [...this.folders.values()].filter(item => item.watcher).length < MAX_FOLDERS) {
          const watchedName = basename(directory);
          const watcher = watch(directory, { persistent: false }, (event, name) => {
            changed(event, name, watchedName);
          });
          folder.watcher = watcher;
          folder.watchStamp = ino ? stamp : undefined;
          watcher.on("error", () => {
            if (folder.watcher === watcher && present()) {
              watcher.close();
              folder.watcher = undefined;
              folder.sortReading?.stop();
              folder.details?.invalidate();
              this.retry(path, folder);
            }
          });
        }
      } catch {
        // Watch limits must not prevent reading a folder.
      }
      // Keep the common path on Node's string reader. A replacement character
      // could be literal or decoded from an invalid byte. Re-read only then,
      // taking both names and kinds from the same byte enumeration.
      const decoded = await readdir(directory, { withFileTypes: true });
      if (!present() || folder.dirty) {
        return;
      }
      const raw = process.platform === "linux" && decoded.some(item => item.name.includes("\uFFFD"))
        ? await readdir(directory, { withFileTypes: true, encoding: "buffer" })
        : undefined;
      if (!present() || folder.dirty) return;
      const names = raw && byteNames(raw);
      const items = raw ?? decoded;
      if (path === HOME_PATH) {
        // The four places and nothing else that stands in the account folder.
        const present = new Set(decoded.filter(item => item.isDirectory()).map(item => item.name));
        const isFull = present.has("trash") && await this.isTrashFull();
        const rows = HOME_NAMES.filter(name => present.has(name))
          .map(name => name === "trash" && isFull ? FULL_TRASH_ROW : HOME_ROWS.get(name)!);
        const last = folder.snapshot;
        const isSame = stamp === folder.stamp && !!last && !last.error && last.entries.length === rows.length
          && rows.every((row, index) => row === last.entries[index]);
        return isSame ? last : { entries: rows };
      }
      // Most changes keep the same names at the same indices. Only build
      // an index when an insertion, deletion or move shifts the later rows.
      const previous = folder.identity === identity ? folder.snapshot : undefined;
      const changedPreviews = folder.changedPreviews;
      let byName: Map<string, FolderEntry> | undefined;
      // A different file can take the same name between a Save prompt
      // and Replace. Keep the rows but retire the old listing in that case.
      let isUnchanged = stamp === folder.stamp && previous?.entries.length === items.length && !previous.error;
      const entries = items.map((item, index): FolderEntry => {
        const name = names ? names[index].name : decoded[index].name;
        const label = names && names[index].label !== name ? names[index].label : undefined;
        const kind = item.isDirectory() ? "directory" : item.isFile() ? "file" : item.isSymbolicLink() ? "symlink" : "other";
        // A changed file needs a fresh row for Quick Look and any thumbnail.
        if (changedPreviews && kind === "file" && (changedPreviews === "all" ? isPreviewName(name) : changedPreviews.has(name))) {
          isUnchanged = false;
          return label ? { name, kind, label } : { name, kind };
        }
        const old = previous?.entries[index];
        if (old?.name === name && old.kind === kind && old.label === label) {
          return old;
        }
        isUnchanged = false;
        if (old && previous && old.name !== name) {
          byName ??= new Map(previous.entries.map(row => [row.name, row]));
        }
        const moved = byName?.get(name);
        if (moved?.kind === kind && moved.label === label) {
          return moved;
        }
        return label ? { name, kind, label } : { name, kind };
      });
      return isUnchanged && previous ? previous : { entries };
    };
    try {
      snapshot = await this.listDirectory(path, list);
    } catch (error) {
      folder.sortReading?.stop();
      folder.watcher?.close();
      folder.watcher = undefined;
      // Keep an unchanged failure stable. A new reader may still need to wake below.
      const code = (error as NodeJS.ErrnoException).code ?? "EIO";
      snapshot = folder.snapshot?.error === code ? folder.snapshot : { entries: [], error: code };
    }
    if (!snapshot || !present() || folder.dirty) {
      return;
    }
    const shouldNotify = folder.snapshot !== snapshot || folder.hasWaitingReader;
    // Even if the same row survives a replacement, observers need a
    // fresh subscription against the listing now being displayed.
    if (folder.snapshot !== snapshot) {
      folder.sortReading?.stop();
      folder.sortReading = undefined;
    }
    if (!present()) return;
    const retired = folder.snapshot !== snapshot ? folder.details : undefined;
    if (retired) {
      folder.details = undefined;
    }
    folder.isStale = false;
    folder.hasWaitingReader = false;
    folder.changedPreviews = undefined;
    folder.snapshot = snapshot;
    folder.stamp = snapshot.error ? undefined : stamp;
    folder.identity = snapshot.error ? undefined : identity;
    folder.pending?.resolve();
    folder.pending = undefined;
    if (!folder.watcher || verifyPath) {
      this.retry(path, folder);
    }
    retired?.invalidate();
    folder.sortReading?.advance();
    if (folder.details) {
      void this.readDetails(path, folder);
    }
    this.trim();
    if (shouldNotify) {
      folder.listeners.forEach(listener => listener());
    }
  }

  private retry(path: string, folder: Folder): void {
    clearTimeout(folder.retry);
    folder.retry = setTimeout(() => {
      if (folder.listeners.size || folder.details || folder.watcher) {
        this.request(folder);
      } else {
        this.drop(path, folder);
      }
    }, RETRY_MS).unref();
  }
}

// Takes ownership of one successful disks.open result. A browser and a
// chooser may subscribe together. After closing, even a surviving volume
// with the same opening number needs a fresh reader and selection.
export class VolumeFolders extends FolderListings {
  readonly volumeOpening: number;
  private readonly root: OpenedVolume["folder"];
  private readonly closing: AbortSignal;
  private draining?: Promise<void>;

  constructor(opened: OpenedVolume) {
    super();
    this.volumeOpening = opened.opening;
    this.root = opened.folder;
    this.closing = opened.untilClosing();
    if (this.closing.aborted) {
      this.retire();
    } else {
      this.closing.addEventListener("abort", this.retire, { once: true });
    }
  }

  private readonly retire = () => { void this.close().catch(() => {}); };

  // React can subscribe after a volume has gone between render and commit.
  // A hover hint or an opening visit can outlive its view too.
  override subscribe(path: string, listener: () => void) {
    return this.closed ? () => {} : super.subscribe(path, listener);
  }

  override preload(path: string) {
    return this.closed ? Promise.resolve() : super.preload(path);
  }

  override prepareForOpen(path: string) {
    return this.closed ? Promise.resolve() : super.prepareForOpen(path);
  }

  // Withdraw the snapshots synchronously. Publish the promise before any
  // callbacks can close again, and wait for Kit to drain the last use.
  override close(): Promise<void> {
    if (!this.draining) {
      this.closing.removeEventListener("abort", this.retire);
      this.draining = Promise.resolve().then(() => this.root.close());
      const retiring = [...this.folders.values()];
      super.close();
      retiring.forEach(folder => folder.listeners.forEach(notify => notify()));
    }
    return this.draining;
  }

  protected listDirectory(path: string, read: ReadListing) {
    return this.useDirectory(path, async (directory, folder) => read(directory, await statFile(folder.fd, { bigint: true })));
  }

  protected inspectDirectory(path: string, read: ReadDetails) {
    return this.useDirectory(path, async (directory, folder) => {
      if (!await read(directory) || this.closed) return;
      // A parent can move during a batch. Prove the same directory is
      // still there by looking it up again from this volume's root.
      return this.useDirectory(path, async (_, current) => {
        const [original, now] = await Promise.all([
          statFile(folder.fd, { bigint: true }), statFile(current.fd, { bigint: true }),
        ]);
        return matchingStamp(original, now);
      });
    });
  }

  // Keep the root in use until the child is closed, including while the
  // native open is pending. No Node path survives either use callback.
  private async useDirectory<T>(path: string, read: (name: string, folder: OpenFile) => Promise<T>) {
    if (this.closed) throw staleEntry();
    const used = await this.root.use(async root => {
      if (path === "") return read(root, this.root);
      const separator = path.lastIndexOf("/");
      const relative = path.includes("\0")
        ? originalPath(path.substring(0, separator), path.slice(separator + 1)) : path;
      if (!relative) throw new TypeError("Expected a relative folder key");
      const result = await openFolder(this.root, relative, { signal: this.closing });
      if (result.kind !== "opened") {
        const code = result.kind === "failed" ? result.code : result.kind === "missing" ? "ENOENT"
          : result.kind === "notFolder" ? "ENOTDIR" : result.kind === "outside" ? "EXDEV" : "EINVAL";
        throw Object.assign(new Error(), { code });
      }
      try {
        if (this.closed) throw staleEntry();
        const child = await result.folder.use(name => read(name, result.folder));
        if (child.kind !== "used") throw staleEntry();
        return child.value;
      } finally {
        await result.folder.close();
      }
    });
    if (used.kind === "retired") throw staleEntry();
    if (used.kind === "unsupported") throw Object.assign(new Error(), { code: "ENOTSUP" });
    return used.value;
  }
}

// One cache per Files process. The root is a trusted absolute directory. Only canonical
// Files-relative keys enter the cache. Never traverse a link for a navigation hint.
export class FolderCache extends FolderListings {
  private readonly home: string;
  private readonly identify: typeof identifyEntries;
  private readonly moveSource = sourceMoves();
  private readonly moveEntry: typeof moveWithoutReplacing;
  private readonly openFile: typeof openRegularFile;
  private readonly thumbnailOpening: "home" | UUID;
  private readonly thumbnails?: ThumbnailStore;

  readonly transfers: TransferQueue;

  // Moves to Trash, Put Back and removal from Trash take turns, across every window.
  private trashTail: Promise<unknown> = Promise.resolve();
  // The items this session has removed for good, each by name and identity.
  private readonly deletedItems = new Set<string>();
  private removals = 0;
  private readonly removalListeners = new Set<() => void>();
  private readonly ending = new AbortController();

  constructor(
    home: string, identify = identifyEntries, openFile = openRegularFile,
    moveEntry: typeof moveWithoutReplacing = process.platform === "linux"
      ? moveWithoutReplacing : async () => ({ kind: "unsupported" }),
    transferHost?: TransferHost,
    requests?: TransferRequests,
    thumbnails?: { readonly isHome: boolean; readonly store?: ThumbnailStore },
  ) {
    super();
    if (!isAbsolute(home)) {
      throw new TypeError("Expected an absolute Home path");
    }
    this.home = resolve(home);
    this.identify = identify;
    this.openFile = openFile;
    // Only the account's Files folder persists across openings. Give each other
    // root a fresh cache and key, even if the path and all file facts repeat.
    this.thumbnailOpening = thumbnails?.isHome ? "home" : randomUUID();
    this.thumbnails = thumbnails?.store;
    this.moveEntry = moveEntry;

    // Do not create a listing or revive a watcher just for a transfer.
    const produce: TransferProducer = process.platform === "linux"
      ? transferProducer(path => {
        if (this.closed) throw staleEntry();
        return this.openDirectory(path);
      }, this.refreshEdit.bind(this), this.moveSource, this.currentStamp.bind(this))
      : async () => ({ kind: "unsupported" });
    this.transfers = new TransferQueue(produce, undefined, transferHost, requests);
  }

  override close() {
    this.ending.abort();
    super.close();
  }

  /** Whether any window is removing items from Trash for good. */
  isRemovingFromTrash = () => this.removals > 0;

  subscribeRemoval = (notify: () => void) => {
    this.removalListeners.add(notify);
    return () => { this.removalListeners.delete(notify); };
  };

  private trashTurn<T>(run: () => Promise<T>) {
    const turn = this.trashTail.then(run);
    this.trashTail = turn.catch(() => {});
    return turn;
  }

  protected async listDirectory(path: string, read: ReadListing) {
    const { name, handle } = await this.directory(path);
    try {
      const info = handle ? await handle.stat({ bigint: true }) : await lstat(name, { bigint: true });
      return await read(name, info);
    } finally {
      await handle?.close();
    }
  }

  protected override async isTrashFull() {
    try {
      const trash = await opendir(join(dirname(this.home), "trash/files"));
      try {
        return await trash.read() !== null;
      } finally {
        await trash.close();
      }
    } catch {
      return false;
    }
  }

  protected async inspectDirectory(path: string, read: ReadDetails) {
    const parent = await this.pinFolder(path);
    try {
      const directory = process.platform === "linux" ? `/proc/self/fd/${parent.fd}` : accountPath(this.home, path);
      if (await read(directory)) {
        return await this.currentStamp(path, parent);
      }
    } finally {
      await parent.close();
    }
  }

  // Never let a delayed watch turn the replacement at a selected name
  // into the proof for the original. Check the accepted listing before
  // the batch and reopen its path after it, including every ancestor.
  private async readSelection(
    { path, selected }: Pick<WindowState, "path" | "selected">, signal: AbortSignal, identify: typeof identifyEntries,
    shown?: FolderSnapshot, mode?: "save" | "parent",
  ) {
    const folder = this.folders.get(path);
    const listing = folder?.snapshot;
    const stamp = folder?.stamp;
    if (!folder || !listing || !stamp || listing.error || (!selected.length && mode !== "parent")) return;
    if (shown && listing !== shown) return;
    // Mounting the first view resubscribes after prepareForOpen. Without a
    // watch that triggers another read, even for an unchanged directory.
    // Wait at most once for that read. Never accept a new listing or stamp.
    let waited = false;
    const current = async () => {
      if (!waited && !signal.aborted && !folder.watcher && folder.isStale && folder.pending) {
        waited = true;
        await folder.pending.promise;
      }
      return !signal.aborted && this.folders.get(path) === folder
        && !folder.isStale && folder.snapshot === listing && folder.stamp === stamp;
    };
    if (!await current()) return;

    const parent = await this.pinFolder(path);
    let result: DirectoryIdentities;
    let listed: ReturnType<typeof folderIndex>;
    try {
      const { dev, ino, mtimeNs, ctimeNs } = await parent.stat({ bigint: true });
      if (stamp !== `${dev}:${ino}:${mtimeNs}:${ctimeNs}` || !await current()) return;
      // Let the opening view prepare its index during the directory read.
      listed = folderIndex(listing);
      // Only Save may ask Kit about a name absent from this listing.
      const names = mode === "save" ? selected : selected.filter(name => listed.has(name));
      if ((!names.length && mode !== "parent") || (shown && names.length !== selected.length)) return;
      result = await identify(parent, names.map(name => name.startsWith("\0") ? nameBytes(name) : name));
      if (result.entries.length !== names.length) return;
      // Restoration needs a proven parent. A chooser also needs to know why
      // the parent is unproven, after the same stamp and path checks.
      if (!shown && (result.directory.kind !== "identified" || !result.directory.identity.length)) return;
      if (!await current() || await this.currentStamp(path, parent) !== stamp) return;
    } finally {
      await parent.close();
    }
    if (!await current()) return;
    return { listed, result };
  }

  async linkedFolders(
    path: string, snapshot: FolderSnapshot, keys: readonly string[], signal: AbortSignal, lookup: typeof linkedFolders,
  ) {
    const folder = this.folders.get(path);
    const stamp = folder?.stamp;
    if (!folder || !stamp || !keys.length || keys.length > 256
      || keys.some(key => folderIndex(snapshot).get(key)?.kind !== "symlink")) return;
    // A refresh can overlap each end of the lookup. Wait once at each
    // check because an unchanged listing gets no new visible range report.
    const current = async () => {
      if (!signal.aborted && folder.isStale && folder.pending) {
        await folder.pending.promise;
      }
      return !signal.aborted && this.folders.get(path) === folder
        && !folder.isStale && folder.snapshot === snapshot && folder.stamp === stamp;
    };
    if (!await current()) return;
    const within = await this.pinFolder("");
    try {
      const directory = await this.pinFolder(path);
      try {
        if (signal.aborted) return;
        const answers = await lookup(directory, keys.map(entryBytes), { within, signal });
        if (answers.length !== keys.length || signal.aborted || await this.currentStamp(path, directory) !== stamp
          || !await current()) return;
        return answers.map(answer => {
          if (answer.kind !== "folder" || answer.path.some(part => part.includes(0))) return;
          const parts = answer.path.map(part => nameKey(Buffer.from(part)));
          if (parts.every(isNameKey)) return parts.join("/");
        });
      } finally {
        await directory.close();
      }
    } finally {
      await within.close();
    }
  }

  async observeSelection(state: WindowState, signal: AbortSignal, identify: typeof identifyEntries) {
    const read = await this.readSelection(state, signal, identify);
    if (!read || signal.aborted) return;
    const { listed, result } = read;
    if (result.directory.kind !== "identified") return;
    const { selected } = state;
    let index = 0;
    // Only requested names consume answers. Keep the original positions
    // even if one name disappeared or another points to the same item.
    const items = selected.map(name => {
      if (!listed.has(name)) return;
      const entry = result.entries[index++];
      return entry?.kind === "identified" ? entry.identity : undefined;
    });
    return { parent: result.directory.identity, items };
  }

  async observeChoice(state: WindowState, shown: FolderSnapshot, signal: AbortSignal, identify: typeof identifyEntries) {
    const isCurrentFolder = !state.selected.length;
    const read = await this.readSelection(state, signal, identify, shown, isCurrentFolder ? "parent" : undefined);
    if (signal.aborted || !read) return;
    const { directory } = read.result;
    return isCurrentFolder ? { directory, entries: [directory] } : read.result;
  }

  // A permission change can leave both the directory stamp and every row
  // intact. Only an Open dialog showing access needs that notification.
  watchOpenAccess(path: string, shown: FolderSnapshot, invalidate: (refreshed: Promise<void>) => void) {
    const folder = this.folders.get(path);
    if (folder?.snapshot !== shown) {
      return () => {};
    }
    const readers = folder.accessReaders ??= new Set();
    readers.add(invalidate);
    if (folder.isStale && folder.pending) {
      invalidate(folder.pending.promise);
    }
    return () => {
      readers.delete(invalidate);
      if (!readers.size && folder.accessReaders === readers) {
        folder.accessReaders = undefined;
      }
    };
  }

  // Advisory only. Probe the live regular-file descriptor without opening
  // anything for writing. Unknown, inaccessible or changed is never a mark.
  async readOpenAccess(path: string, shown: FolderSnapshot, keys: readonly string[], signal: AbortSignal) {
    if (process.platform !== "linux" || signal.aborted) {
      return;
    }
    const status = new Map<string, "read" | "save">();
    const checked = await this.readSelection({ path, selected: keys }, signal, async (folder, names) => {
      const identities = await this.identify(folder, names);
      const parent = typeof folder === "number" ? folder : folder.fd;
      let next = 0;
      const read = async () => {
        while (!signal.aborted && next < names.length) {
          const index = next++;
          const identity = identities.entries[index];
          if (identity?.kind !== "identified" && identity?.kind !== "unavailable") {
            continue;
          }
          const name = names[index];
          try {
            const opened = await this.openFile(folder, name);
            if (opened.kind !== "opened") {
              continue;
            }
            const { file, facts } = opened;
            try {
              if (signal.aborted) {
                return;
              }
              const rights = await access(`/proc/self/fd/${file.fd}`, constants.W_OK).then(
                () => "save" as const,
                (error: NodeJS.ErrnoException) => {
                  // EPERM: the file carries the immutable attribute.
                  if (error.code === "EACCES" || error.code === "EROFS" || error.code === "EPERM") {
                    return "read" as const;
                  }
                },
              );
              if (rights && !signal.aborted) {
                const atName = Buffer.concat([Buffer.from(`/proc/self/fd/${parent}/`), Buffer.from(name)]);
                const current = await lstat(atName, { bigint: true });
                if (current.isFile() && sameFile(facts, current)) {
                  status.set(keys[index], rights);
                }
              }
            } finally {
              await file.close();
            }
          } catch {
            status.delete(keys[index]);
          }
        }
      };
      await Promise.all(Array.from({ length: Math.min(4, names.length) }, read));
      return identities;
    }, shown);
    return checked && !signal.aborted ? status : undefined;
  }

  async observeSaveName(
    path: string, name: string, shown: FolderSnapshot, signal: AbortSignal, identify: typeof identifyEntries,
  ) {
    if (!isTextName(name) || Buffer.byteLength(name) > 255) return;
    const read = await this.readSelection({ path, selected: [name] }, signal, identify, shown, "save");
    return signal.aborted ? undefined : read?.result;
  }

  // The caller cancels this preparation when its selection or visit changes.
  // After enqueue, the job belongs to the queue and outlives both views.
  async startTransfer(
    operation: TransferRequest["operation"],
    source: ListedFolder & { readonly entry: FolderEntry },
    destination: ListedFolder,
    signal: AbortSignal,
  ): Promise<{ kind: "queued"; id: string } | TransferRefusal> {
    const result = await this.startSelection(operation, source, source.entry, destination, signal);
    return result.kind === "queued" ? { kind: "queued", id: result.ids[0] } : result;
  }

  startCopies(source: SelectedFiles, destination: TransferDestination, signal: AbortSignal) {
    return this.startSelection("copy", source, source.entries, destination, signal);
  }

  startMoves(source: SelectedFiles, destination: TransferDestination, signal: AbortSignal) {
    return this.startSelection("move", source, source.entries, destination, signal);
  }

  // What was copied is only a wish: any program may have put those paths on the clipboard. Each item
  // is looked at now, and what is found now is what is copied. `files` are paths inside Files.
  /** What Show in Files asks for: the item of this name in this folder, with what proves which it
   *  is now. Nothing if it is not there. */
  async shownItem(folder: string, name: string, identity: string | undefined): Promise<ShownItem | undefined> {
    const parent = await this.pinFolder(folder).catch(() => undefined);
    if (!parent) { return undefined; }
    try {
      const bytes = (key: string) => key.startsWith("\0") ? nameBytes(key) : Buffer.from(key);
      const { directory, entries: [item] } = await identifyEntries(parent, [bytes(name)]);
      if (directory.kind !== "identified" || item?.kind !== "identified") { return undefined; }
      // Only that very item: another one under the name is not it, and one whose identity was
      // never saved is not found (D549).
      if (!identity || Buffer.from(item.identity).toString("hex") !== identity) { return undefined; }
      const parts = folder ? folder.split("/").map(part => bytes(part).toString("latin1")) : [];
      return {
        folder: Buffer.from(parts.join("/"), "latin1"), name: bytes(name),
        was: { folder: directory, item },
      };
    } finally {
      await parent.close();
    }
  }

  /** Whether anything can be put into this folder, for what a menu's Paste asks. */
  async takesFiles(path: string): Promise<boolean> {
    if (isLookOnly(path)) { return false; }
    const folder = await this.pinFolder(path).catch(() => undefined);
    if (!folder) { return false; }
    try {
      return await access(`/proc/self/fd/${folder.fd}`, constants.W_OK).then(() => true, () => false);
    } finally {
      await folder.close();
    }
  }

  async paste(
    files: readonly string[], target: string,
  ): Promise<{ kind: "queued"; ids: readonly string[] } | TransferRefusal> {
    if (!this.transfers.canEnqueue) return { kind: "canceled" };
    if (isLookOnly(target)) return refused;
    if (process.platform !== "linux") return { kind: "unsupported" };
    const stale = { kind: "staleListing" } as const;

    const sources = new Map<string, string[]>();
    for (const file of files) {
      // A path that leads out of Files begins with "..". What Apps and Config hold may be copied,
      // and comes as the place it is in (accountPlaces.ts). Not those folders themselves.
      const isPlace = file.startsWith("/");
      const parts = (isPlace ? file.slice(1) : file).split("/");
      if (!parts.every(isTextName) || isPlace && (parts.length < 2 || parts[0] !== "apps" && parts[0] !== "config")) {
        return { kind: "unsupported" };
      }
      const name = parts.pop()!;
      const folder = (isPlace ? "/" : "") + parts.join("/");
      const names = sources.get(folder);
      if (names) names.push(name);
      else sources.set(folder, [name]);
    }
    if (!sources.size) return stale;

    // The folder's listing is not asked to hold still: a copy that runs into it changes it, and
    // nothing here replaces what is there.
    const pins: FileHandle[] = [];
    try {
      const to = await this.pinFolder(target).catch(missingFolder);
      if (!to) return stale;
      pins.push(to);
      // Say it once, before any row: nothing can be put into this folder.
      await access(`/proc/self/fd/${to.fd}`, constants.W_OK);
      const { directory } = await identifyEntries(to, []);
      if (directory.kind === "failed") return directory;
      if (directory.kind !== "identified" || !directory.identity.length) return { kind: "unsupported" };

      const found: { request: TransferRequest; binding: TransferBinding; isBeside: boolean; isFolder: boolean }[] = [];
      for (const [source, names] of sources) {
        const from = await this.pinFolder(source).catch(missingFolder);
        if (!from) return stale;
        pins.push(from);
        for (let offset = 0; offset < names.length; offset += TRANSFER_BATCH) {
          const part = names.slice(offset, offset + TRANSFER_BATCH);
          const proof = await identifyEntries(from, part);
          if (proof.directory.kind === "failed") return proof.directory;
          if (proof.directory.kind !== "identified" || !proof.directory.identity.length
            || proof.entries.length !== part.length) return { kind: "unsupported" };
          const isBeside = Buffer.compare(proof.directory.identity, directory.identity) === 0;
          for (const [index, name] of part.entries()) {
            const item = proof.entries[index];
            if (item?.kind === "missing") return stale;
            if (item?.kind === "failed") return item;
            if (item?.kind !== "identified" || !item.identity.length) return { kind: "unsupported" };
            const at = `/proc/self/fd/${from.fd}/${name}`;
            const facts = await lstat(at);
            // The folder copy itself keeps a folder from going into itself.
            if (!facts.isFile() && !facts.isDirectory()) return { kind: "unsupported" };
            await access(at, constants.R_OK);
            found.push({
              request: { operation: "copy", source, destination: target, name },
              binding: { sourceParent: proof.directory.identity, destinationParent: directory.identity, item: item.identity },
              isBeside,
              isFolder: facts.isDirectory(),
            });
          }
        }
      }

      const present = found.some(item => item.isBeside)
        ? (await readdir(`/proc/self/fd/${to.fd}`, { encoding: "buffer" })).map(nameKey) : [];

      // Nothing is awaited from here: two pastes never choose the same name.
      // A copy beside its original takes the next name that nothing has or is about to have.
      const taken = new Set([...present, ...this.transfers.targets(target)]);
      const group = this.transfers.beginGroup();
      for (const { request, binding, isBeside, isFolder } of found) {
        let targetName = request.name;
        if (isBeside) {
          for (let number = 2; taken.has(targetName); number++) {
            targetName = numberedName(request.name, number, isFolder);
          }
          taken.add(targetName);
        }
        group.add({ ...request, targetName, ...(isFolder && { isFolder: true as const }) }, binding);
      }
      const ids = group.admit();
      return ids === undefined ? { kind: "canceled" } : { kind: "queued", ids };
    } catch (error) {
      if (!this.transfers.canEnqueue) return { kind: "canceled" };
      const { code } = error as NodeJS.ErrnoException;
      return code === "ENOENT" ? stale : { kind: "failed", code: code ?? "EIO" };
    } finally {
      await Promise.allSettled(pins.map(pin => pin.close()));
    }
  }

  // Check the whole selection before a copy or move changes either listing.
  private async startSelection(
    operation: TransferRequest["operation"],
    source: ListedFolder,
    selection: FolderEntry | readonly FolderEntry[],
    destination: TransferDestination,
    signal: AbortSignal,
  ): Promise<{ kind: "queued"; ids: readonly string[] } | TransferRefusal> {
    if (signal.aborted || !this.transfers.canEnqueue) return { kind: "canceled" };
    if (process.platform !== "linux") return { kind: "unsupported" };

    const { path, listing } = source;
    const { path: target, listing: shown } = destination;
    // Nothing goes into a place outside Files, nothing leaves one, and its own rows are no items.
    if (isLookOnly(target) || operation === "move" && isLookOnly(path) || path === HOME_PATH) return refused;
    const origin = this.folders.get(path);
    const arrival = this.folders.get(target);
    const sourceStamp = origin?.stamp;
    const targetStamp = arrival?.stamp;
    const stale = { kind: "staleListing" } as const;
    if (!origin || !arrival || !sourceStamp || !targetStamp) return stale;
    const current = () => this.folders.get(path) === origin && !origin.isStale && origin.snapshot === listing
      && origin.stamp === sourceStamp && this.folders.get(target) === arrival && !arrival.isStale
      && arrival.snapshot === shown && arrival.stamp === targetStamp;
    const interrupted = (): TransferRefusal | undefined => {
      if (signal.aborted || !this.transfers.canEnqueue) return { kind: "canceled" };
      return current() ? undefined : stale;
    };
    if (!current()) return stale;

    // The caller can change its selection while the index or proofs are
    // being prepared. Keep the original rows, order and chosen directory.
    const chosen = destination.chosenIdentity && new Uint8Array(destination.chosenIdentity);
    const isGroup = Array.isArray(selection);
    const entries: readonly FolderEntry[] = isGroup ? selection.slice() : [selection];
    if (!entries.length) return { kind: "failed", code: "EINVAL" };
    let listed = listing.entries.length <= TRANSFER_BATCH ? folderIndex(listing) : cachedFolderIndex(listing);
    if (!listed) {
      const index = new Map<string, FolderEntry>();
      for (const entry of listing.entries) {
        index.set(entry.name, entry);
        if (index.size % TRANSFER_BATCH === 0) {
          await nextTurn();
          const stopped = interrupted();
          if (stopped) return stopped;
        }
      }
      listed = index;
    }

    const names = new Set<string>();
    // An individual move can also rename a folder. A selection is files only.
    for (const entry of entries) {
      if (!entry || listed.get(entry.name) !== entry) return stale;
      if ((operation === "copy" || isGroup) && entry.kind !== "file") return { kind: "unsupported" };
      if (names.has(entry.name) || !isNameKey(entry.name)) return { kind: "failed", code: "EINVAL" };
      names.add(entry.name);
      if (names.size % TRANSFER_BATCH === 0) {
        await nextTurn();
        const stopped = interrupted();
        if (stopped) return stopped;
      }
    }

    let from: FileHandle | undefined;
    let to: FileHandle | undefined;
    try {
      from = await this.pinFolder(path).catch(missingFolder);
      if (!from) return stale;
      to = path === target ? from : await this.pinFolder(target).catch(missingFolder);
      if (!to) return stale;
      const beforeRead = interrupted();
      if (beforeRead) return beforeRead;
      const group = this.transfers.beginGroup();
      const ordered = [...names];
      let sourceIdentity: Uint8Array | undefined;
      let targetRead: Promise<DirectoryIdentities> | undefined;
      for (let offset = 0; offset < ordered.length; offset += TRANSFER_BATCH) {
        const part = ordered.length <= TRANSFER_BATCH ? ordered : ordered.slice(offset, offset + TRANSFER_BATCH);
        const selected = identifyEntries(from, part.map(entryBytes));
        targetRead ??= from === to ? selected : identifyEntries(to, []);
        const [originProof, targetProof] = await Promise.all([selected, targetRead]);
        const stopped = interrupted();
        if (stopped) return stopped;
        if (originProof.directory.kind === "failed") return originProof.directory;
        if (targetProof.directory.kind === "failed") return targetProof.directory;
        if (originProof.directory.kind !== "identified" || !originProof.directory.identity.length
          || targetProof.directory.kind !== "identified" || !targetProof.directory.identity.length
          || originProof.entries.length !== part.length) return { kind: "unsupported" };

        // Even a fresh listing and both stamps can belong to a replacement.
        if (chosen && Buffer.compare(targetProof.directory.identity, chosen) !== 0) return stale;
        sourceIdentity ??= originProof.directory.identity;
        if (Buffer.compare(originProof.directory.identity, sourceIdentity) !== 0) return stale;

        for (const [index, name] of part.entries()) {
          const item = originProof.entries[index];
          if (item?.kind === "missing") return stale;
          if (item?.kind === "failed") return item;
          if (item?.kind !== "identified" || !item.identity.length) return { kind: "unsupported" };
          group.add({ operation, source: path, destination: target, name }, {
            sourceParent: sourceIdentity,
            destinationParent: targetProof.directory.identity,
            item: item.identity,
          });
        }
      }

      // A delayed watch can still show the old listing. Reopen both paths,
      // including their ancestors, after the identity reads finish.
      const checked = this.currentStamp(path, from);
      const [seenSource, seenTarget] = await Promise.all([
        checked, from === to ? checked : this.currentStamp(target, to),
      ]);
      const beforeAdmission = interrupted();
      if (beforeAdmission) return beforeAdmission;
      if (seenSource !== sourceStamp || seenTarget !== targetStamp) return stale;
      const ids = group.admit();
      return ids === undefined ? { kind: "canceled" } : { kind: "queued", ids };
    } catch (error) {
      if (signal.aborted || !this.transfers.canEnqueue) return { kind: "canceled" };
      return { kind: "failed", code: (error as NodeJS.ErrnoException).code ?? "EIO" };
    } finally {
      await Promise.allSettled([from?.close(), from === to ? undefined : to?.close()]);
    }
  }

  // Save creates immediately. Only the exact listing checked against
  // the new handle can supply a selection after creation.
  async createFolder(path: string, name: string): Promise<FolderSnapshot | undefined> {
    const result = await this.transfers.runEdit(() => this.makeFolder(path, name));
    return typeof result === "string" ? undefined : result;
  }

  async prepareCreateFolder(path: string, shown: FolderSnapshot, signal: AbortSignal) {
    if (isLookOnly(path)) throw lookOnly();
    if (!shown) throw staleEntry();
    const proof = await this.readSelection({ path, selected: [] }, signal, this.identify, shown, "parent");
    if (!proof || signal.aborted) throw staleEntry();
    const { directory } = proof.result;
    if (directory.kind === "failed") throw Object.assign(new Error(), { code: directory.code });
    if (directory.kind !== "identified" || !directory.identity.length) {
      throw Object.assign(new Error(), { code: "ENOTSUP" });
    }
    const original = { identity: directory.identity, signal };
    return async (name: string) => {
      const result = await this.makeFolder(path, name, original);
      return typeof result === "string" ? result : "confirmed" as const;
    };
  }

  private async makeFolder(path: string, name: string, original?: { identity: Uint8Array; signal: AbortSignal }) {
    if (isLookOnly(path)) {
      throw lookOnly();
    }
    if (!isTextName(name)) {
      throw Object.assign(new TypeError(), { code: "EINVAL" });
    }
    if (process.platform !== "linux") {
      throw Object.assign(new Error(), { code: "ENOTSUP" });
    }
    const folder = this.folders.get(path);
    const identity = folder?.identity;
    if (!folder || !identity || folder.isStale) {
      throw Object.assign(new Error(), { code: "ESTALE" });
    }
    const handle = await this.openDirectory(path);
    let refreshed: FolderSnapshot | undefined;
    try {
      const { dev, ino } = await handle.stat({ bigint: true });
      if (identity !== `${dev}:${ino}` || identity !== folder.identity || this.folders.get(path) !== folder) {
        throw Object.assign(new Error(), { code: "ESTALE" });
      }
      if (original) {
        await this.checkEditParent(path, handle, original.identity);
        if (original.signal.aborted || this.closed) throw staleEntry();
      }
      const made = await createFolder(handle, name);
      switch (made.kind) {
        case "created": case "unproven": break;
        case "exists": throw Object.assign(new Error(), { code: "EEXIST" });
        case "invalidName": throw Object.assign(new TypeError(), { code: "EINVAL" });
        case "unsupported":
          // Kit made nothing. Only immediate Save can create without proof,
          // and that result must never be selected.
          if (original) throw Object.assign(new Error(), { code: "ENOTSUP" });
          if (!await this.currentStamp(path, handle) || this.closed || this.folders.get(path) !== folder
            || folder.identity !== identity || folder.isStale) throw staleEntry();
          await mkdir(`/proc/self/fd/${handle.fd}/${name}`);
          break;
        case "noSpace": throw Object.assign(new Error(), { code: "ENOSPC" });
        case "failed": throw Object.assign(new Error(), { code: made.code });
      }
      // Creation is final. Never retry or remove it by name.
      try {
        await this.refreshEdit(path, undefined, path, name);
        if (made.kind !== "created") return "unverified" as const;
        refreshed = folder.snapshot;
        if (!refreshed || refreshed.error || folderIndex(refreshed).get(name)?.kind !== "directory") {
          return "unverified" as const;
        }
        const { directory: child } = await this.identify(made.folder, []);
        if (child.kind !== "identified" || !child.identity.length) return "unverified" as const;
        // Keep the child open through the last comparison. A later action
        // still has to check its own target, as a name can change again.
        const status = await movedItem({ directory: handle, name }, child.identity, this.identify);
        if (status !== "confirmed") return status;
        if (!await this.currentStamp(path, handle)) return "unverified" as const;
      } catch {
        return "unverified" as const;
      } finally {
        if (made.kind === "created") await made.folder.close().catch(() => {});
      }
    } finally {
      await handle.close().catch(() => {});
    }
    // A late watch may be for our own write. Give it one read to confirm
    // the same listing, after the last identity read and both closes.
    if (folder.isStale && folder.pending) await folder.pending.promise;
    if (this.folders.get(path) !== folder || folder.isStale || folder.snapshot !== refreshed) {
      return "unverified" as const;
    }
    return refreshed;
  }

  private async checkEditParent(path: string, parent: FileHandle, identity: Uint8Array) {
    const { directory: now } = await this.identify(parent, []);
    if (now.kind === "failed") throw Object.assign(new Error(), { code: now.code });
    if (now.kind !== "identified" || !now.identity.length) throw Object.assign(new Error(), { code: "ENOTSUP" });
    if (Buffer.compare(identity, now.identity) !== 0 || !await this.currentStamp(path, parent)) throw staleEntry();
  }

  // Capture while the editor still shows this listing. Nothing remains
  // open across the prompt. Conflicts can reuse the proof, never the name alone.
  async prepareRename(path: string, key: string, shown: FolderSnapshot, signal: AbortSignal) {
    if (isLookOnly(path)) throw lookOnly();
    if (!shown || !isNameKey(key)) throw staleEntry();
    const proof = await this.readSelection({ path, selected: [key] }, signal, this.identify, shown);
    if (!proof || signal.aborted) throw staleEntry();
    const { directory, entries: [source] } = proof.result;
    if (directory.kind === "failed") throw Object.assign(new Error(), { code: directory.code });
    if (source?.kind === "failed") throw Object.assign(new Error(), { code: source.code });
    if (source?.kind === "missing") throw staleEntry();
    if (directory.kind !== "identified" || !directory.identity.length
      || source?.kind !== "identified" || !source.identity.length) {
      throw Object.assign(new Error(), { code: "ENOTSUP" });
    }
    const item = source.identity;
    return async (name: string) => {
      if (signal.aborted || this.closed) throw staleEntry();
      if (!isTextName(name)) throw Object.assign(new TypeError(), { code: "EINVAL" });
      const parent = await this.pinFolder(path).catch(missingFolder);
      if (!parent) throw staleEntry();
      try {
        await this.checkEditParent(path, parent, directory.identity);
        if (signal.aborted || this.closed) throw staleEntry();

        const target = { directory: parent, name };
        const result = await this.moveSource(directory.identity, key, () =>
          this.moveEntry({ directory: parent, name: entryBytes(key) }, target, { item }));
        switch (result.kind) {
          case "moved": break;
          case "exists": throw Object.assign(new Error(), { code: "EEXIST" });
          case "missing": throw Object.assign(new Error(), { code: "ENOENT" });
          case "otherItem": throw staleEntry();
          case "unsupported": throw Object.assign(new Error(), { code: "ENOTSUP" });
          case "invalidName": throw Object.assign(new TypeError(), { code: "EINVAL" });
          case "failed": throw Object.assign(new Error(), { code: result.code });
          default: throw Object.assign(new Error(), { code: "EIO" });
        }

        // The operation committed. No later failure can make it retryable.
        await this.refreshEdit(path, key, path, name).catch(() => {});
        if (!await this.currentStamp(path, parent).catch(() => undefined)) return "unverified" as const;
        return await movedItem(target, item, this.identify);
      } finally {
        await parent.close().catch(() => {});
      }
    };
  }

  // Direct move for the low-level checks. Browser commands use the bound
  // producer, which verifies the selected item and reserves its source.
  async move(path: string, key: string, destination: string): Promise<MoveResult> {
    if (isLookOnly(path) || isLookOnly(destination)) {
      return refused;
    }
    if (process.platform !== "linux") {
      return { kind: "unsupported" };
    }
    const source = this.folders.get(path);
    const target = this.folders.get(destination);
    const stamp = source?.stamp;
    const identity = target?.identity;
    if (!source || !target || !stamp || !identity || source.isStale || target.isStale) {
      throw staleEntry();
    }
    if (!source.snapshot?.entries.some(entry => entry.name === key)) {
      return { kind: "missing" };
    }
    const name = key.startsWith("\0") ? nameBytes(key) : key;
    const from = await this.openDirectory(path);
    let to: FileHandle | undefined;
    let result: MoveResult;
    try {
      to = await this.openDirectory(destination);
      const [origin, arrival] = await Promise.all([from.stat({ bigint: true }), to.stat({ bigint: true })]);
      // The source name could have changed before its watch fired. A new
      // sibling at the destination is harmless, but a new parent is not.
      if (this.folders.get(path) !== source || source.isStale || source.stamp !== stamp
        || stamp !== `${origin.dev}:${origin.ino}:${origin.mtimeNs}:${origin.ctimeNs}`
        || this.folders.get(destination) !== target || target.isStale || target.identity !== identity
        || identity !== `${arrival.dev}:${arrival.ino}`) {
        throw staleEntry();
      }
      result = await this.moveEntry({ directory: from, name }, { directory: to, name });
    } finally {
      // A failure closing either read-only handle must not hide a committed
      // move, prevent the other close or leave both listings unchanged.
      await Promise.allSettled([from.close(), to?.close()]);
    }
    if (result.kind === "moved") {
      await this.refreshEdit(path, key, destination, key);
    }
    return result;
  }

  // The account folder is one mount for the session, with files/ and trash/
  // in it. Both ends of a rename are reached through that folder. Only the
  // system makes a Trash: never create a substitute for a missing one.
  // The caller closes directory when finished.
  async openHomeTrash(
    volume = process.platform === "linux" ? accountFolder() : undefined,
    fs: HomeTrash["fs"] = { identifyEntries, moveToTrash, putBack, readTrashRecord, removeFromTrash },
  ): Promise<HomeTrash | undefined> {
    if (!volume || !isAbsolute(volume) || this.closed) return;
    try {
      if (process.platform !== "linux" && !(await lstat(volume)).isDirectory()) return;
      const files = await this.pinFolder("files", volume);
      try {
        const proof = await this.trashProof(fs, "", files, []);
        if (proof?.directory.kind !== "identified" || !await this.currentStamp("", files)) return;
      } finally {
        await files.close();
      }
      for (const path of ["trash/info", "trash/files"]) {
        const folder = await this.pinFolder(path, volume);
        await folder.close();
      }
      const directory = await this.pinFolder("trash", volume);
      if (!this.closed) return { directory, volume, fs };
      await directory.close();
    } catch (error) {
      return missingFolder(error as NodeJS.ErrnoException);
    }
  }

  // Borrow the verified Trash. Only payloads supply rows. A missing layout
  // gives no listing, and a change during the read invalidates the whole one.
  async listTrash(trash: HomeTrash, signal?: AbortSignal): Promise<readonly TrashEntry[] | undefined> {
    const check = () => {
      signal?.throwIfAborted();
      if (this.closed) throw staleEntry();
    };
    check();
    const path = join(trash.volume, "trash");
    const top = await trash.directory.stat({ bigint: true });
    const root = process.platform === "linux" ? `/proc/self/fd/${trash.directory.fd}` : path;
    const files = join(root, "files");
    const info = join(root, "info");
    try {
      if (!sameFile(top, await lstat(path, { bigint: true }))) return;
      const records = await lstat(info, { bigint: true });
      if (!records.isDirectory() || records.dev !== top.dev) return;
      const folder = await open(files, constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY);
      try {
        const before = await folder.stat({ bigint: true });
        if (before.dev !== top.dev) return;
        check();
        const directory = process.platform === "linux" ? `/proc/self/fd/${folder.fd}` : files;
        const entries = await readdir(directory, { withFileTypes: true, encoding: "buffer" });
        const rows: TrashEntry[] = [];
        for (let i = 0; i < entries.length; i += DETAIL_BATCH) {
          check();
          const batch = entries.slice(i, i + DETAIL_BATCH);
          const answers = await Promise.allSettled(batch.map(entry => trash.fs.readTrashRecord(trash.directory, entry.name)));
          check();
          const proof = await trash.fs.identifyEntries(folder, batch.map(entry => entry.name));
          for (const [index, answer] of answers.entries()) {
            if (answer.status === "rejected") throw answer.reason;
            if (answer.value.kind === "noTrash") return;
            const identity = proof.entries[index];
            if (identity.kind === "missing") throw staleEntry();
            rows.push(trashEntry(batch[index], identity, answer.value));
          }
        }
        for (const [name, original] of [[files, before], [info, records], [path, top]] as const) {
          if (!sameFile(original, await lstat(name, { bigint: true }))) throw staleEntry();
        }
        check();
        return rows;
      } finally {
        await folder.close();
      }
    } catch (error) {
      return missingFolder(error as NodeJS.ErrnoException);
    }
  }

  // Observe the item in the view the person used. Kit will compare that
  // exact item through the account folder just before moving it.
  private async trashProof(fs: HomeTrash["fs"], path: string, pinned: FileHandle, names: Buffer[]) {
    const home = await this.pinFolder(path).catch(missingFolder);
    if (!home) return;
    try {
      const shown = await fs.identifyEntries(home, names);
      if (shown.directory.kind !== "identified") return shown;
      const other = await fs.identifyEntries(pinned, []);
      if (other.directory.kind !== "identified") return other;
      if (shown.directory.identity.length && Buffer.from(shown.directory.identity).equals(other.directory.identity)) {
        return shown;
      }
    } finally {
      await home.close();
    }
  }

  // Several moves change their own listing. Before the first, note which
  // item each name shows, so that a later move cannot take a replacement.
  async identifyForTrash(
    trash: HomeTrash, path: string, listing: FolderSnapshot, names: readonly string[],
  ): Promise<readonly TrashProof[]> {
    if (isLookOnly(path)) return names.map(() => refused);
    const folder = this.folders.get(path);
    const stamp = folder?.stamp;
    if (!folder || !stamp || folder.snapshot !== listing || folder.isStale) throw staleEntry();
    const parent = await this.pinFolder(path ? "files/" + path : "files", trash.volume).catch(missingFolder);
    if (!parent) throw staleEntry();
    try {
      const proof = await this.trashProof(trash.fs, path, parent, names.map(entryBytes));
      if (!proof || await this.currentStamp(path, parent) !== stamp || this.folders.get(path) !== folder
        || folder.isStale || folder.snapshot !== listing) throw staleEntry();
      const { directory, entries } = proof;
      return names.map((_, index): TrashProof => {
        const item = entries[index];
        if (directory.kind === "failed") return directory;
        if (item?.kind === "failed" || item?.kind === "missing" || item?.kind === "invalidName") return item;
        if (directory.kind !== "identified" || !directory.identity.length
          || item?.kind !== "identified" || !item.identity.length) return { kind: "unsupported" };
        return { kind: "identified", parent: directory.identity, item: item.identity };
      });
    } finally {
      await parent.close().catch(() => {});
    }
  }

  // Pin the listed directory before asking Kit about this one item. A
  // changed listing must not transfer a selection to its replacement.
  moveToTrash(
    trash: HomeTrash, path: string, listing: FolderSnapshot, name: string, isCurrent?: () => boolean,
    expected?: { readonly parent: Uint8Array; readonly item: Uint8Array },
  ) {
    if (isLookOnly(path)) return Promise.resolve(refused);
    return this.trashTurn(() => this.trashListed(trash, path, listing, name, isCurrent, expected));
  }

  private async trashListed(
    trash: HomeTrash, path: string, listing: FolderSnapshot, name: string, isCurrent?: () => boolean,
    expected?: { readonly parent: Uint8Array; readonly item: Uint8Array },
  ): Promise<
    Exclude<TrashResult, { kind: "trashed" }> | { kind: "trashed"; undo: TrashItem }
    | { kind: "trashChanged" | "trashUnverified"; key: string }
  > {
    const original = originalPath(path, name);
    if (!original) return { kind: "invalidName" };
    const folder = this.folders.get(path);
    const stamp = folder?.stamp;
    if (!folder || !stamp || folder.snapshot !== listing || folder.isStale
      || !listing.entries.some(row => row.name === name)) throw staleEntry();

    const parent = await this.pinFolder(path ? "files/" + path : "files", trash.volume).catch(missingFolder);
    if (!parent) throw staleEntry();
    try {
      const bytes = entryBytes(name);
      const proof = await this.trashProof(trash.fs, path, parent, [bytes]);
      if (!proof) throw staleEntry();
      const { directory, entries: [item] } = proof;
      if (directory.kind === "failed") return directory;
      if (item?.kind === "failed" || item?.kind === "missing" || item?.kind === "invalidName") return item;
      if (directory.kind !== "identified" || !directory.identity.length
        || item?.kind !== "identified" || !item.identity.length) return { kind: "unsupported" };
      if (expected && (!Buffer.from(directory.identity).equals(expected.parent)
        || !Buffer.from(item.identity).equals(expected.item))) return { kind: "otherItem" };

      if (await this.currentStamp(path, parent) !== stamp || this.folders.get(path) !== folder
        || folder.isStale || folder.snapshot !== listing || folder.stamp !== stamp || isCurrent?.() === false) throw staleEntry();

      // Kit compares this identity before the no-replace move. The
      // comparison and the move are separate system calls in both directions.
      const result = await this.moveSource(directory.identity, name, () => trash.fs.moveToTrash(
        { directory: parent, name: bytes }, trash.directory, { path: original, deletedAt: new Date() }, { item: item.identity },
      ));
      if (result.kind !== "trashed") return result;
      const key = nameKey(Buffer.from(result.name));
      // The move committed. Its record describes the source before rename,
      // so check the actual arrival under the name Kit chose before offering Undo.
      await this.refreshEdit(path, name, path, name).catch(() => {});
      const files = await this.pinFolder("trash/files", trash.volume).catch(() => undefined);
      if (!files) return { kind: "trashUnverified", key };
      try {
        const status = await movedItem({ directory: files, name: result.name }, item.identity, trash.fs.identifyEntries);
        if (status !== "confirmed") return { kind: status === "changed" ? "trashChanged" : "trashUnverified", key };
        return { kind: "trashed", undo: { key, path, name, parent: directory.identity, item: item.identity } };
      } finally {
        await files.close().catch(() => {});
      }
    } finally {
      await parent.close().catch(() => {});
    }
  }

  // Undo and Put Back both re-read the record. Never let a new item in
  // the Trash inherit the original destination of an older one.
  putBack(trash: HomeTrash, target: TrashItem, isCurrent?: () => boolean, keptAs?: string) {
    return this.trashTurn(() => this.restoreEntry(trash, target, isCurrent, keptAs));
  }

  private async restoreEntry(trash: HomeTrash, target: TrashItem, isCurrent?: () => boolean, keptAs?: string): Promise<
    PutBackResult | { kind: "otherParent" | "noRecord" }
    | { kind: "restoreChanged" | "restoreUnverified"; isRecordLeft: boolean }
  > {
    if (this.closed) throw staleEntry();
    const { key, path, name, item, parent } = target;
    const record = await readTrashItem(trash, key);
    if (record.kind === "failed" || record.kind === "noTrash") return record;
    if (record.kind !== "read") return { kind: "noRecord" };
    if (!Buffer.from(record.target.item).equals(item)) return { kind: "otherItem" };
    if (record.target.path !== path || record.target.name !== name
      || !Buffer.from(record.target.parent).equals(parent)) return { kind: "otherParent" };

    if (this.closed) throw staleEntry();
    const destination = await this.pinFolder(path ? "files/" + path : "files", trash.volume).catch(missingFolder);
    if (!destination) return { kind: "otherParent" };
    try {
      const proof = await this.trashProof(trash.fs, path, destination, []);
      if (!proof) return { kind: "otherParent" };
      const { directory } = proof;
      if (this.closed) throw staleEntry();
      if (directory.kind === "failed") return directory;
      if (directory.kind !== "identified" || !Buffer.from(directory.identity).equals(parent)
        || !await this.currentStamp(path, destination)) {
        return { kind: "otherParent" };
      }
      if (this.closed || isCurrent?.() === false) throw staleEntry();
      // Keep Both asks for another name. The move itself refuses a taken one.
      const arrival = keptAs ?? name;
      const to = { directory: destination, name: entryBytes(arrival) };
      const result = await trash.fs.putBack(trash.directory, entryBytes(key), to, { item });
      if (result.kind !== "restored") return result;

      // Undo is spent. The pin still names the original folder even if it
      // moved, so a matching item there alone cannot confirm the path in Files.
      await this.refreshEdit(path, arrival, path, arrival).catch(() => {});
      const status = await movedItem(to, item, trash.fs.identifyEntries);
      const here = await this.currentStamp(path, destination).catch(() => undefined);
      if (here && status === "confirmed") return result;
      if (!here || status === "changed") {
        // The listing can have changed again during the final observation.
        await this.refreshEdit(path, arrival, path, arrival).catch(() => {});
      }
      const kind = here && status === "changed" ? "restoreChanged" : "restoreUnverified";
      return { kind, isRecordLeft: result.isRecordLeft };
    } finally {
      await destination.close().catch(() => {});
    }
  }

  // What the person is about to be asked about, and nothing that arrives later. Each row is the item
  // it was read from, by identity and kind: another one under its name is never removed, and neither is
  // a row that was read with no identity. Only the account's Trash is opened.
  async confirmTrash(
    shown: readonly { readonly id: string; readonly name: string; readonly kind: FolderEntry["kind"];
      readonly identity: Uint8Array | undefined }[],
  ): Promise<readonly ConfirmedTrash[] | undefined> {
    const trash = await this.openHomeTrash();
    if (!trash) return;
    const opened: FileHandle[] = [];
    try {
      const root = process.platform === "linux" ? `/proc/self/fd/${trash.directory.fd}` : join(trash.volume, "trash");
      for (const name of ["files", "info"]) {
        opened.push(await open(join(root, name), constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY));
      }
      const [files, info] = opened;
      const confirmed: ConfirmedTrash[] = [];
      for (let i = 0; i < shown.length; i += DETAIL_BATCH) {
        if (this.closed) throw staleEntry();
        // A key that is not one name in `files` is never looked at, so never removed.
        const batch = shown.slice(i, i + DETAIL_BATCH).filter(row => isNameKey(row.id));
        const names = batch.map(({ id }) => entryBytes(id));
        const items = await trash.fs.identifyEntries(files, names);
        const records = await trash.fs.identifyEntries(
          info, names.map(name => Buffer.concat([name, Buffer.from(".trashinfo")])),
        );
        const folder = process.platform === "linux" ? `/proc/self/fd/${files.fd}` : join(trash.volume, "trash/files");
        const kinds = await Promise.all(names.map(name => lstat(Buffer.concat([Buffer.from(folder + "/"), name]))
          .then(entryKind, () => undefined)));
        for (const [index, row] of batch.entries()) {
          const item = items.entries[index];
          const record = records.entries[index];
          if (item.kind === "missing" || item.kind === "invalidName") continue;
          const isChanged = item.kind === "identified" && !!row.identity
            && (!Buffer.from(row.identity).equals(item.identity) || kinds[index] !== row.kind);
          const proof = isChanged ? "changed"
            : !row.identity || item.kind !== "identified" || !item.identity.length || record.kind === "unavailable"
              || record.kind === "failed" && record.code !== "ENAMETOOLONG"
              ? "unsupported"
              : { item: item.identity, ...record.kind === "identified" && { record: record.identity } };
          confirmed.push({ key: row.id, name: row.name, isFolder: row.kind === "directory", proof });
        }
      }
      return confirmed;
    } finally {
      await Promise.all(opened.map(folder => folder.close().catch(() => {})));
      await trash.directory.close().catch(() => {});
    }
  }

  // Removes the confirmed items for good, one at a time. A signal or the end of the session stops
  // before the next entry. Nothing is ever tried twice.
  async removeTrashed(items: readonly ConfirmedTrash[], signal: AbortSignal): Promise<TrashRemoval> {
    const stop = AbortSignal.any([signal, this.ending.signal]);
    const count = (by: number) => {
      this.removals += by;
      this.removalListeners.forEach(notify => notify());
    };
    count(1);
    try {
      return await this.trashTurn(async () => {
        const removed: ConfirmedTrash[] = [];
        const left: TrashRemoval["left"][number][] = [];
        const gone: ConfirmedTrash[] = [];
        // Why no further item can be tried.
        let ended: RemovalReason | undefined;
        for (const item of items) {
          const keep = (reason: RemovalReason, isPartly = false) => { left.push({ item, reason, isPartly }); };
          ended ??= stop.aborted ? "stopped" : undefined;
          if (ended) { keep(ended); continue; }
          if (typeof item.proof === "string" || !isNameKey(item.key)) {
            keep(item.proof === "changed" ? "changed" : "failed");
            continue;
          }
          try {
            // Opened afresh for each item, as the removal asks.
            const trash = await this.openHomeTrash();
            if (!trash) {
              ended = "noTrash";
              keep(ended);
              continue;
            }
            let result;
            try {
              result = await trash.fs.removeFromTrash(trash.directory, entryBytes(item.key), { ...item.proof, signal: stop });
            } finally {
              await trash.directory.close().catch(() => {});
            }
            switch (result.kind) {
              case "removed":
                removed.push(item);
                this.deletedItems.add(deletedKey(item.key, item.proof.item));
                break;
              // Removed by this session's other window: deleted, as confirmed. Anything else is another's
              // doing, a Put Back or a removal, and is said.
              case "missing":
                (this.deletedItems.has(deletedKey(item.key, item.proof.item)) ? removed : gone).push(item);
                break;
              case "changed": keep("changed"); break;
              case "stopped": keep("stopped", result.removed > 0); break;
              case "partial":
                keep(result.reason === "failed" ? removalReason(result.code)
                  : result.reason === "kept" ? "kept" : "otherDisk", result.removed > 0);
                break;
              case "failed":
                if (result.reason === "noTrash") ended = "noTrash";
                keep(result.reason === "noTrash" ? "noTrash" : result.reason === "otherVolume" ? "otherDisk"
                  : result.reason === "system" ? removalReason(result.code) : "failed");
                break;
            }
          } catch {
            // No answer: it may have gone, whole or in part. Say so and stop. The rest were never tried.
            ended = "stopped";
            keep("unknown");
          }
        }
        return { removed, gone, left };
      });
    } finally {
      count(-1);
    }
  }

  private async pinFolder(path: string, root = this.home) {
    const directory = await this.directory(path, root);
    return directory.handle ?? open(directory.name, constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_DIRECTORY);
  }

  // A parent can move while Kit is reading identities. Check the path
  // again, but keep handing the original open directory to the operation.
  private async currentStamp(path: string, pinned: FileHandle) {
    const current = await this.pinFolder(path).catch(missingFolder);
    if (!current) return;
    try {
      const [original, now] = await Promise.all([pinned.stat({ bigint: true }), current.stat({ bigint: true })]);
      return matchingStamp(original, now);
    } finally {
      await current.close();
    }
  }

  private async refreshEdit(path: string, source: string | undefined, destination: string, name: string) {
    // A rename can move an entire cached subtree. Recheck both sides, even
    // if an unwatched path at the new location held a missing-folder error.
    if (source !== undefined) {
      const previous = path ? path + "/" + source : source;
      const next = destination ? destination + "/" + name : name;
      this.folders.forEach((item, key) => {
        if (key === previous || key.startsWith(previous + "/") || key === next || key.startsWith(next + "/")) {
          void this.invalidate(item);
        }
      });
    }
    // Supersede an in-flight read even when watches are unavailable.
    const current = this.folders.get(path);
    const target = destination !== path && this.folders.get(destination);
    await Promise.all([current && this.invalidate(current), target && this.invalidate(target)]);
  }

  // Quick Look takes ownership on handoff, even when the panel has gone.
  // It never waits for a thumbnail or a folder event.
  async openForQuickLook(path: string, entry: FolderEntry, signal: AbortSignal): Promise<OpenFile> {
    const source = await this.preview(path, entry, signal, "quickLook");
    if ("kind" in source) {
      throw staleEntry();
    }
    let handedOff = false;
    try {
      if (await source.recheck()) {
        throw staleEntry();
      }
      signal.throwIfAborted();
      handedOff = true;
      return source.file;
    } finally {
      if (!handedOff) {
        await source.file.close();
      }
    }
  }

  // A thumbnail reader only borrows the file. Even after cancellation it
  // keeps the file until it finishes. Never publish pixels for an old row.
  async readThumbnail<T>(
    path: string, entry: FolderEntry, signal: AbortSignal,
    read: (file: OpenFile, facts: FileFacts, opening: "home" | UUID, store?: ThumbnailStore) => Promise<T | undefined>,
  ): Promise<T | StaleListing | undefined> {
    const source = await this.preview(path, entry, signal, "thumbnail");
    if ("kind" in source) {
      return source;
    }
    try {
      signal.throwIfAborted();
      const picture = await read(source.file, source.facts, this.thumbnailOpening, this.thumbnails);
      return picture === undefined ? undefined : await source.recheck() ?? picture;
    } finally {
      await source.file.close();
    }
  }

  private async preview(path: string, entry: FolderEntry, signal: AbortSignal, purpose: "quickLook" | "thumbnail") {
    const folder = this.folders.get(path);
    const listing = folder?.snapshot;
    const identity = folder?.identity;
    const stamp = folder?.stamp;
    if (!folder || !listing || !identity || !stamp || entry.kind !== "file" || !listing.entries.includes(entry)) {
      throw staleEntry();
    }
    const key = entry.name;
    const name = key.startsWith("\0") ? nameBytes(key) : key;
    let needsCheck = purpose === "thumbnail";
    const check = (stampChanged = false): StaleListing | undefined => {
      signal.throwIfAborted();
      if (this.folders.get(path) !== folder || folder.identity !== identity
        || folder.changedPreviews === "all" || folder.changedPreviews?.has(key)
        || (folder.snapshot !== listing && !folder.snapshot?.entries.includes(entry))) {
        throw staleEntry();
      }
      if (!stampChanged && !folder.isStale && folder.snapshot === listing && folder.stamp === stamp) {
        return;
      }
      // An unrelated rename can precede its event. Check the selected
      // file twice in that case, without waiting or rescanning the folder.
      if (purpose === "quickLook") {
        needsCheck = true;
        return;
      }
      // A thumbnail can yield its slot. A refresh already in flight may
      // keep the same snapshot and therefore send no notification.
      const sameListing = folder.isStale
        ? folder.pending && sameAfterRefresh(folder.pending, signal, () => this.folders.get(path) === folder
          && !folder.isStale && folder.snapshot === listing)
        : folder.snapshot === listing && folder.stamp !== stamp ? Promise.resolve(true) : undefined;
      return { kind: "staleListing", sameListing };
    };

    const acquire = async (): Promise<Opened | StaleListing> => {
      const stale = check();
      if (stale) {
        return stale;
      }
      const location = await this.directory(path);
      const directory = location.handle ?? await open(location.name, constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY);
      const checkParent = async () => {
        const { dev, ino, mtimeNs, ctimeNs } = await directory.stat({ bigint: true });
        if (`${dev}:${ino}` !== identity) {
          throw staleEntry();
        }
        return check(stamp !== `${identity}:${mtimeNs}:${ctimeNs}`);
      };
      let opened: Opened | undefined;
      try {
        let changed: StaleListing | undefined;
        try {
          changed = await checkParent();
          if (changed) {
            return changed;
          }
          const result = await this.openFile(directory, name);
          if (result.kind !== "opened") {
            const code = result.kind === "missing" ? "ENOENT" : result.kind === "failed" ? result.code : "EINVAL";
            throw Object.assign(new Error(), { code });
          }
          opened = result;
          changed = await checkParent();
        } finally {
          await directory.close();
        }
        changed ??= check();
        if (changed) {
          return changed;
        }
        const source = opened;
        opened = undefined;
        return source;
      } finally {
        // Includes a failed parent close or cancellation during the open.
        await opened?.file.close();
      }
    };

    const source = await acquire();
    if (source.kind !== "opened") {
      return source;
    }
    const { file, facts } = source;
    const recheck = async () => {
      const stale = check();
      if (stale || !needsCheck) {
        return stale;
      }
      const current = await acquire();
      if (current.kind === "staleListing") {
        return current;
      }
      try {
        if (!sameFile(facts, current.facts) || !sameFile(facts, await statFile(file.fd, { bigint: true }))) {
          throw staleEntry();
        }
      } finally {
        await current.file.close();
      }
      return check();
    };
    return { file, facts, recheck };
  }

  // A confirmed chooser location belongs to this cache's folder. Keep each
  // Linux component in its original bytes, even when its label is ambiguous.
  folderBytes(place: string): Buffer {
    const [path, root] = this.locate(place, this.home);
    if (!path) return Buffer.from(root);
    const parts = path.split("/");
    if (!parts.every(isNameKey)) throw new TypeError("Invalid folder key");
    return Buffer.concat([Buffer.from(root), ...parts.flatMap(part => [Buffer.from("/"), entryBytes(part)])]);
  }

  // A launch names exactly one folder, in text or its original bytes.
  async prepareRequest(paths: readonly FilePath[], signal: AbortSignal): Promise<string | undefined> {
    if (!Array.isArray(paths) || paths.length !== 1) return;
    if (typeof paths[0] !== "string" && !types.isUint8Array(paths[0])) return;
    if (this.isTrash(paths[0])) {
      // A window on Trash holds the top of Files while it opens.
      return await this.prepareFolderHint(this.home, signal) === undefined ? undefined : TRASH_PATH;
    }
    return this.prepareFolderHint(paths[0], signal);
  }

  // The account's Trash stands beside Files, and is asked for by its own name and no other.
  private isTrash(target: FilePath) {
    const named = Buffer.from(join(dirname(this.home), "trash"));
    const bytes = Buffer.from(target);
    const end = bytes.length > named.length && bytes.at(-1) === 47 ? bytes.length - 1 : bytes.length;
    return bytes.subarray(0, end).equals(named);
  }

  // Test the root before splitting components. Never resolve away a parent step,
  // decode a display label, or accept an internal byte key from a caller.
  // Abort on cancellation or once the real listing subscription takes over.
  async prepareFolderHint(target: FilePath, signal: AbortSignal): Promise<string | undefined> {
    if (this.closed || signal.aborted) return;
    const bytes = Buffer.from(target);
    const home = Buffer.from(this.home);
    if ((typeof target === "string" && bytes.toString() !== target) || bytes.includes(0)
      || !bytes.subarray(0, home.length).equals(home)
      || (bytes.length > home.length && bytes[home.length] !== 47)) return;
    const parts: string[] = [];
    for (let start = home.length + 1; start < bytes.length;) {
      const slash = bytes.indexOf(47, start);
      const part = nameKey(bytes.subarray(start, slash < 0 ? bytes.length : slash));
      if (part === ".." || (process.platform !== "linux" && part.startsWith("\0"))) return;
      if (part && part !== ".") parts.push(part);
      if (slash < 0) break;
      start = slash + 1;
    }
    const path = parts.join("/");
    const release = this.subscribe(path, () => {});
    signal.addEventListener("abort", release, { once: true });
    await this.prepareForOpen(path);
    if (signal.aborted) {
      return undefined;
    }
    const snapshot = this.get(path);
    if (!snapshot || snapshot.error) {
      signal.removeEventListener("abort", release);
      release();
      return undefined;
    }
    return path;
  }

  // Pin each component so a rename cannot redirect the next open through a link.
  // A place outside Files is found from the account folder above it (accountPlaces.ts).
  private locate(path: string, root: string): readonly [string, string] {
    if (root !== this.home || !path.startsWith("/")) return [path, root];
    return [path === HOME_PATH ? "" : path.slice(1), dirname(root)];
  }

  private async openDirectory(place: string, base = this.home): Promise<FileHandle> {
    const [path, root] = this.locate(place, base);
    const flags = constants.O_DIRECTORY | constants.O_NOFOLLOW | constants.O_RDONLY;
    let handle = await open(root, flags);
    try {
      for (const part of path ? path.split("/") : []) {
        const parent = handle;
        const prefix = `/proc/self/fd/${parent.fd}/`;
        const target = part.startsWith("\0") ? Buffer.concat([Buffer.from(prefix), nameBytes(part)]) : prefix + part;
        handle = await open(target, flags);
        await parent.close();
      }
      return handle;
    } catch (error) {
      await handle.close();
      throw error;
    }
  }

  private async directory(place: string, base = this.home): Promise<{ name: string; handle?: FileHandle }> {
    if (process.platform === "linux") {
      const handle = await this.openDirectory(place, base);
      return { name: `/proc/self/fd/${handle.fd}`, handle };
    }
    const [path, root] = this.locate(place, base);
    let current = root;
    for (const part of path ? path.split("/") : []) {
      current = join(current, part);
      const info = await lstat(current);
      if (!info.isDirectory()) {
        throw Object.assign(new Error(), { code: info.isSymbolicLink() ? "ELOOP" : "ENOTDIR" });
      }
    }
    return { name: current };
  }
}
