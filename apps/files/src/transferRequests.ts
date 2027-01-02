// The UI commits a group. Only the Files session holding its original
// directory and item proofs can claim it. Older rows are evidence only.
import { randomUUID } from "node:crypto";
import type { LiveDb } from "@rouge-kit/live-query";
import type { ByItems } from "./transferProgress.ts";
import type { TransferAttempt, TransferResult } from "./transferQueue.ts";
import { isBusy, writeFilesDb } from "./writeFilesDb.ts";

const TABLES = ["transfer_requests"];
const READ = "SELECT session, state, request, progress, result FROM transfer_requests ORDER BY rowid";
// What a follower of the list watches: a number that moves with every write, by this connection or
// another. Watching the list itself would read every row again at each file's step (T3072).
const CHANGES = "SELECT total_changes() AS own, data_version AS other FROM pragma_data_version";

const KEPT_ROWS = 1000;

// A busy database prevented even trying the claim UPDATE.
export class ClaimBlocked extends Error {}

interface StoredAttempt {
  readonly request: TransferAttempt;
  readonly result?: TransferResult;
}

interface Progress {
  readonly phase: "discovering" | "copying" | "finalizing";
  readonly completedBytes: number;
  readonly totalBytes?: number;
  readonly items?: { readonly copied: number; readonly total?: number };
  readonly byItems?: ByItems;
  /** The folder a folder copy made, in hex (`FolderCopyProgress.item`). */
  readonly item?: string;
}

interface Row {
  readonly session: string;
  readonly state: "pending" | "claimed" | "answered";
  readonly request: string;
  readonly progress: string | null;
  readonly result: string | null;
}

export interface SavedTransfer extends StoredAttempt {
  readonly isCurrentSession: boolean;
  readonly state: Row["state"];
  readonly progress: Progress | undefined;
}

export class TransferRequests {
  private readonly db: LiveDb;
  private readonly session = randomUUID();
  private readonly batches = new WeakMap<TransferAttempt, string>();
  private readonly handingOff = new Set<() => boolean>();
  // What was made of each row last time, by its request's text.
  private made = new Map<string, { readonly row: Row; readonly saved: SavedTransfer }>();
  private rows: readonly Row[] = [];
  private saved: readonly SavedTransfer[] = [];
  private isPruned = false;

  constructor(db: LiveDb) {
    this.db = db;
  }

  // Exact Files-relative keys, including the NUL tag for raw bytes, travel
  // as JSON. A display label must never be decoded into a source or target.
  read(): readonly SavedTransfer[] {
    const rows: Row[] = this.db.current(this.db.entry(READ, [], TABLES));
    if (rows !== this.rows) {
      // Retain only the latest list here, so a dismissed request can be collected. A row that says
      // what it said is the same object as before.
      const made = new Map<string, { readonly row: Row; readonly saved: SavedTransfer }>();
      const saved = rows.map(row => {
        const previous = this.made.get(row.request);
        if (previous && previous.row.state === row.state && previous.row.progress === row.progress
          && previous.row.result === row.result && previous.row.session === row.session) {
          made.set(row.request, previous);
          return previous.saved;
        }
        const request = previous?.saved.request ?? Object.freeze(JSON.parse(row.request) as TransferAttempt);
        const progress = row.progress ? Object.freeze(JSON.parse(row.progress) as Progress) : undefined;
        const result = row.result ? Object.freeze(JSON.parse(row.result) as TransferResult) : undefined;
        if (result?.kind === "exists" && result.sizes) Object.freeze(result.sizes);
        const item = Object.freeze({ request, isCurrentSession: row.session === this.session,
          state: row.state, progress, result });
        made.set(row.request, { row, saved: item });
        return item;
      });
      // The same list of the same rows stays the same object.
      if (saved.length !== this.saved.length || saved.some((item, index) => item !== this.saved[index])) {
        this.saved = Object.freeze(saved);
      }
      this.made = made;
      this.rows = rows;
    }
    return this.saved;
  }

  // The saved list can publish just before the one-shot listener below
  // hands the very same batch to the engine.
  isHandingOff() {
    for (const committed of this.handingOff) {
      if (committed()) return true;
    }
    return false;
  }

  subscribe(notify: () => void) {
    return this.db.subscribe(this.db.entry(CHANGES, [], TABLES), notify);
  }

  // A nested transaction can return after just a savepoint. A one-shot
  // live read hands off the bindings only after the outer commit. LiveDb
  // writes are synchronous, so even a silent rollback releases them this turn.
  submit(items: readonly StoredAttempt[], accept: () => void, previous?: StoredAttempt) {
    if (!items.length) return;
    const batch = randomUUID();
    const entry = this.db.entry("SELECT 1 FROM transfer_requests WHERE id = ? AND batch = ?",
      [items[0].request.id, batch], TABLES);
    const committed = () => this.db.current(entry).length > 0;
    const stop = this.db.subscribe(entry, () => {
      if (committed()) {
        stop();
        this.handingOff.delete(committed);
        for (const { request } of items) this.batches.set(request, batch);
        accept();
      }
    });
    this.handingOff.add(committed);
    try {
      writeFilesDb(this.db, () => {
        this.prune();
        for (const { request, result } of items) {
          const values = [batch, JSON.stringify(request), result ? "answered" : "pending",
            result ? JSON.stringify(result) : null, request.id, this.session];
          const change = previous
            ? this.db.run(`UPDATE transfer_requests SET batch = ?, request = ?, state = ?, result = ?, progress = NULL
                WHERE id = ? AND session = ? AND state = 'answered' AND request = ? AND result = ?`,
              [...values, JSON.stringify(previous.request), JSON.stringify(previous.result)], TABLES)
            : this.db.run("INSERT INTO transfer_requests (batch, request, state, result, id, session) VALUES (?, ?, ?, ?, ?, ?)",
              values, TABLES);
          if (change.changes !== 1) throw new Error("Transfer request changed");
        }
      });
    } finally {
      queueMicrotask(() => {
        stop();
        this.handingOff.delete(committed);
      });
    }
  }

  // What an earlier run finished has nothing left to say, and a list that only grows is read whole
  // at every change. Once it has grown long, with a run's first write of a transfer.
  private prune() {
    if (this.isPruned) { return; }
    this.isPruned = true;
    const saved = this.db.get<{ count: number }>("SELECT count(*) AS count FROM transfer_requests");
    if ((saved?.count ?? 0) <= KEPT_ROWS) { return; }
    this.db.run(`DELETE FROM transfer_requests WHERE session != ? AND state = 'answered'
      AND json_extract(result, '$.isFolderUnverified') IS NULL AND (json_extract(result, '$.kind') = 'copied'
        OR json_extract(result, '$.destinationStatus') = 'confirmed')`, [this.session], TABLES);
  }

  claim(request: TransferAttempt) {
    const batch = this.batches.get(request);
    if (!batch) return false;
    // A reader can re-enter the scheduler inside a transaction. An UPDATE
    // alone would then prove only that the inner savepoint succeeded.
    const key = [request.id, this.session, batch, JSON.stringify(request)];
    const claimed = this.db.entry(`SELECT 1 FROM transfer_requests
      WHERE id = ? AND session = ? AND batch = ? AND request = ? AND state = 'claimed'`, key, TABLES);
    if (this.db.current(claimed).length) return false;
    let attempted = false;
    try {
      const changed = writeFilesDb(this.db, () => {
        attempted = true;
        return this.db.run(`UPDATE transfer_requests SET state = 'claimed'
          WHERE id = ? AND session = ? AND batch = ? AND request = ? AND state = 'pending'
            AND result IS NULL AND progress IS NULL`, key, TABLES).changes;
      });
      return changed === 1 && this.db.current(claimed).length === 1;
    } catch (error) {
      if (!attempted && isBusy(error)) throw new ClaimBlocked();
      throw error;
    }
  }

  progress(request: TransferAttempt, progress: Progress) {
    return writeFilesDb(this.db, () => this.db.run(`UPDATE transfer_requests SET progress = ?
      WHERE id = ? AND session = ? AND request = ? AND state = 'claimed'`,
      [JSON.stringify(progress), request.id, this.session, JSON.stringify(request)], TABLES).changes === 1);
  }

  answer(request: TransferAttempt, result: TransferResult, state: "pending" | "claimed", previous?: TransferResult) {
    const batch = this.batches.get(request);
    if (!batch) return "changed";
    // Cancellation may arrive before the conflict was saved, or from a
    // reader notified of its commit. Only that exact answer can be replaced.
    const conflict = result.kind === "canceled" && previous?.kind === "exists" ? JSON.stringify(previous) : null;
    try {
      const changes = writeFilesDb(this.db, () => this.db.run(`UPDATE transfer_requests SET state = 'answered', result = ?, progress = NULL
        WHERE id = ? AND session = ? AND batch = ? AND request = ?
          AND ((state = ? AND result IS NULL AND (state = 'claimed' OR progress IS NULL))
            OR (state = 'answered' AND result = ?))`,
        [JSON.stringify(result), request.id, this.session, batch, JSON.stringify(request), state, conflict], TABLES).changes);
      return changes === 1 ? "matched" : "changed";
    } catch (error) {
      if (isBusy(error)) return "busy";
      throw error;
    }
  }

  // What an earlier run left unfinished, once the person has seen it.
  forget(request: TransferAttempt) {
    return writeFilesDb(this.db, () => this.db.run(`DELETE FROM transfer_requests
      WHERE id = ? AND session != ? AND request = ? AND state = 'claimed'`,
      [request.id, this.session, JSON.stringify(request)], TABLES).changes === 1);
  }

  dismiss({ request, result }: StoredAttempt) {
    return writeFilesDb(this.db, () => this.db.run(`DELETE FROM transfer_requests
      WHERE id = ? AND session = ? AND request = ? AND state = 'answered' AND result = ?`,
      [request.id, this.session, JSON.stringify(request), JSON.stringify(result)], TABLES).changes === 1);
  }
}
