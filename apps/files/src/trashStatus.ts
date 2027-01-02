// What the desktop is told of the Trash: never a name, a path or a size. One source for the
// process, with or without a window, from the first follower to the last. How it is sent is not
// decided (T2884).
import { setTimeout as setTimer } from "node:timers";
import { setTimeout } from "node:timers/promises";
import { log } from "@rouge-kit/react";
import type { FolderCache } from "./folderCache.ts";
import { TrashWatch } from "./trashWatch.ts";

/** Each is a whole message as it stands (T2884): a sender that waits on a write keeps the newest
 *  state alone. */
export type TrashState =
  /** The first read takes more than a second, or a read failed. */
  | { readonly state: "unknown" }
  /** No Trash can be had on this computer. */
  | { readonly state: "unavailable" }
  | { readonly state: "empty" }
  /** From 1 to TRASH_COUNT_LIMIT, which means that many or more. */
  | { readonly state: "full"; readonly count: number };

export const TRASH_COUNT_LIMIT = 1000;
// Between two reads, so that at most four changes a second are told.
const READ_PAUSE = 250;
// How long a first read may take before its state is said to be unknown.
const FIRST_READ = 1000;
const UNKNOWN: TrashState = { state: "unknown" };
const UNAVAILABLE: TrashState = { state: "unavailable" };

interface Source {
  readonly stop: AbortController;
  readonly watches: TrashWatch;
  isDirty: boolean;
  isReading: boolean;
  readonly overdue: NodeJS.Timeout;
}

export class TrashStatus {
  /** Undefined until there is something to tell. */
  private state?: TrashState;
  private readonly followers = new Set<(state: TrashState) => void>();
  private source?: Source;
  private isClosed = false;

  /** `volume`: the account folder, where there is one. */
  constructor(
    private readonly volume: string | undefined,
    private readonly cache: Pick<FolderCache, "openHomeTrash" | "countTrash">,
  ) {}

  /** Tells the state as soon as it is known, then each change. Returns what stops it. */
  follow(onState: (state: TrashState) => void): () => void {
    // Its own function, so that one handed in twice is two followers.
    const follower = (state: TrashState) => onState(state);
    this.followers.add(follower);
    if (this.state) this.give(follower);
    if (!this.source && !this.isClosed) this.start();
    return () => {
      if (this.followers.delete(follower) && !this.followers.size) this.stop();
    };
  }

  close() {
    this.isClosed = true;
    this.followers.clear();
    this.stop();
  }

  private start() {
    const source: Source = {
      stop: new AbortController(),
      watches: new TrashWatch(() => { void this.read(source); }),
      isDirty: false,
      isReading: false,
      overdue: setTimer(() => { if (!this.state) this.tell(UNKNOWN); }, FIRST_READ).unref(),
    };
    this.source = source;
    void this.read(source);
  }

  private stop() {
    clearTimeout(this.source?.overdue);
    this.source?.stop.abort();
    this.source?.watches.close();
    this.source = undefined;
    // What was last read is not known to hold any longer.
    this.state = undefined;
  }

  // One read at a time. Changes that arrive meanwhile make one more, after the pause.
  private async read(source: Source) {
    source.isDirty = true;
    if (source.isReading) return;
    source.isReading = true;
    const { signal } = source.stop;
    while (source.isDirty && !signal.aborted) {
      source.isDirty = false;
      let next: TrashState | undefined;
      try {
        next = await this.load(source);
      } catch (error) {
        // A change reported during the read explains it: the next one answers.
        if ((error as NodeJS.ErrnoException).code !== "ESTALE" || !source.isDirty) next = UNKNOWN;
      }
      if (next && !signal.aborted) this.tell(next);
      await setTimeout(READ_PAUSE, undefined, { signal }).catch(() => {});
    }
    source.isReading = false;
    // A read that was stopped can have set its watches after that.
    if (signal.aborted) source.watches.close();
  }

  private async load({ watches, stop }: Source): Promise<TrashState> {
    if (!this.volume) return UNAVAILABLE;
    const isWatched = await watches.follow(this.volume, stop.signal);
    const trash = await this.cache.openHomeTrash(this.volume);
    if (!trash) return UNAVAILABLE;
    try {
      const count = await this.cache.countTrash(trash, TRASH_COUNT_LIMIT, stop.signal);
      if (count === undefined) return UNAVAILABLE;
      // A count that would not be kept up to date is not given.
      if (!isWatched) return UNKNOWN;
      return count ? { state: "full", count } : { state: "empty" };
    } finally {
      await trash.directory.close().catch(() => {});
    }
  }

  private tell(next: TrashState) {
    const last = this.state;
    if (next.state === last?.state && (next.state !== "full" || next.count === (last as typeof next).count)) return;
    this.state = next;
    this.followers.forEach(follower => this.give(follower));
  }

  private give(follower: (state: TrashState) => void) {
    try {
      follower(this.state!);
    } catch {
      log("[Files] A follower of the Trash failed");
    }
  }
}
