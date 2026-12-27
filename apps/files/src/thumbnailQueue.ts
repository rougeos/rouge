// One window's visible rows only. A decoder must recheck its source before
// returning pixels. A folder watcher cannot see every in-place write.
import { thumbnailKind } from "./fileKinds.ts";
import type { FolderEntry, FolderSnapshot, StaleListing } from "./folderCache.ts";

export type DecodeThumbnail<Picture> = (
  path: string, entry: FolderEntry, signal: AbortSignal,
) => Promise<Picture | StaleListing | undefined>;

function isStaleListing(result: unknown): result is StaleListing {
  return typeof result === "object" && result !== null && "kind" in result && result.kind === "staleListing";
}

interface Request<Picture> {
  controller?: AbortController;
  picture?: Picture;
  retry?: "waiting" | "ready" | "used";
}

type NextThumbnail = () => Promise<void> | undefined;

// One turn per listing, independent of the number of visible pictures or
// scroll events. Only background thumbnails use these slots. A foreground
// viewer calls the picture provider directly.
export class ThumbnailPool {
  private readonly limit: number;
  private readonly waiting = new Set<NextThumbnail>();
  private active = 0;
  private scheduled = false;

  constructor(limit: number) {
    if (!Number.isSafeInteger(limit) || limit < 1) {
      throw new RangeError("Expected a positive thumbnail limit");
    }
    this.limit = limit;
  }

  schedule(next: NextThumbnail) {
    this.waiting.add(next);
    if (!this.scheduled && this.active < this.limit) {
      this.scheduled = true;
      queueMicrotask(this.start);
    }
  }

  remove(next: NextThumbnail) {
    this.waiting.delete(next);
  }

  private start = () => {
    this.scheduled = false;
    // Set iteration visits a reinserted item at the tail. Pull from the
    // latest visible rows only when a slot is actually available.
    for (const next of this.waiting) {
      if (this.active === this.limit) {
        break;
      }
      this.waiting.delete(next);
      const work = next();
      if (work) {
        this.active++;
        this.waiting.add(next);
        void work.finally(() => {
          // Even on abort the provider settles only after the helper exits.
          this.active--;
          this.start();
        });
      }
    }
  };
}

const listingPool = new ThumbnailPool(2);

export class ThumbnailQueue<Picture> {
  private readonly decode: DecodeThumbnail<Picture>;
  private readonly notify: () => void;
  private readonly pool: ThumbnailPool;
  private readonly discard?: (picture: Picture) => void;
  private path?: string;
  private listing?: FolderSnapshot;
  private revision = 0;
  private visible = new Map<FolderEntry, Request<Picture>>();
  private isClosed = false;

  constructor(
    decode: DecodeThumbnail<Picture>, notify: () => void, pool = listingPool, discard?: (picture: Picture) => void,
  ) {
    this.discard = discard;
    this.decode = decode;
    this.notify = notify;
    this.pool = pool;
  }

  picture(path: string, entry: FolderEntry): Picture | undefined {
    return path === this.path ? this.visible.get(entry)?.picture : undefined;
  }

  // Call on either change: the table's visible keys or the listing itself.
  // A replacement can keep the same key. FolderCache gives it a new entry.
  update(path: string, byName: ReadonlyMap<string, FolderEntry>, keys: readonly string[], listing?: FolderSnapshot) {
    if (this.isClosed) {
      return;
    }
    // Filtering or sorting rebuilds the index without completing a listing.
    const refreshed = listing !== undefined && listing !== this.listing;
    if (refreshed) {
      this.listing = listing;
      this.revision++;
    }
    const next = new Map<FolderEntry, Request<Picture>>();
    keys.forEach(key => {
      const entry = byName.get(key);
      if (entry?.kind === "file" && thumbnailKind(entry.name)) {
        const previous = path === this.path ? this.visible.get(entry) : undefined;
        if (refreshed && previous?.retry === "waiting") {
          this.retry(entry, previous);
        }
        next.set(entry, previous ?? {});
      }
    });
    const previous = this.visible;
    this.visible = next;
    this.path = path;
    let didRemovePicture = false;
    previous.forEach((request, entry) => {
      if (next.get(entry) !== request) {
        request.controller?.abort();
        didRemovePicture ||= request.picture !== undefined;
      }
    });
    if (didRemovePicture) {
      this.notify();
    }
    this.pool.schedule(this.next);
  }

  close() {
    this.isClosed = true;
    this.listing = undefined;
    this.pool.remove(this.next);
    this.visible.forEach(request => request.controller?.abort());
    this.visible.clear();
  }

  private retry(entry: FolderEntry, request: Request<Picture>) {
    if (this.visible.get(entry) !== request || request.retry !== "waiting") {
      return;
    }
    request.retry = "ready";
    // A new listing can start the retry before the previous refresh answers.
    request.controller?.abort();
    // Another listing already waiting for a turn goes first.
    this.pool.remove(this.next);
    this.pool.schedule(this.next);
  }

  private next = () => {
    for (const [entry, request] of this.visible) {
      if ((!request.controller || request.retry === "ready") && this.path !== undefined) {
        if (request.retry === "ready") {
          request.retry = "used";
        }
        request.controller = new AbortController();
        return this.load(this.path, entry, request, request.controller.signal);
      }
    }
  };

  private async load(path: string, entry: FolderEntry, request: Request<Picture>, signal: AbortSignal) {
    const revision = this.revision;
    let picture: Picture | StaleListing | undefined;
    try {
      if (signal.aborted) {
        return;
      }
      picture = await this.decode(path, entry, signal);
    } catch {
      // Keep the ordinary icon. A new entry or another visit can try again.
    }
    if (picture === undefined) {
      return;
    }
    if (signal.aborted) {
      // Retired before publication. A published picture, in contrast,
      // may be held by Quick Look after its table row scrolls away.
      if (!isStaleListing(picture)) {
        this.discard?.(picture);
      }
      return;
    }
    if (!isStaleListing(picture)) {
      request.picture = picture;
      this.notify();
      return;
    }
    if (request.retry === "used") {
      return;
    }
    request.retry = "waiting";
    if (revision !== this.revision) {
      this.retry(entry, request);
    } else {
      // Never occupy a decoder slot while waiting for an existing refresh.
      void picture.sameListing?.then(same => {
        if (same) {
          this.retry(entry, request);
        }
      }, () => {});
    }
  }
}
