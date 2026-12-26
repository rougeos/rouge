// The UI commits a group. Only the Files session holding its original
// directory and item proofs can claim it. Older rows are evidence only.
import { randomUUID } from "node:crypto";
import type { LiveDb } from "@rouge-kit/live-query";
import type { TransferAttempt, TransferResult } from "./transferQueue.ts";

const TABLES = ["transfer_requests"];
const READ = "SELECT session, state, request, progress, result FROM transfer_requests ORDER BY rowid";

interface StoredAttempt {
  readonly request: TransferAttempt;
  readonly result?: TransferResult;
}

interface Progress {
  readonly phase: "copying" | "finalizing";
  readonly completedBytes: number;
  readonly totalBytes?: number;
}

interface Row {
  readonly session: string;
  readonly state: "pending" | "claimed" | "answered";
  readonly request: string;
  readonly progress: string | null;
  readonly result: string | null;
}

export class TransferRequests {
  private readonly db: LiveDb;
  private readonly session = randomUUID();

  constructor(db: LiveDb) {
    this.db = db;
  }

  // Exact Home-relative keys, including the NUL tag for raw bytes, travel
  // as JSON. A display label must never be decoded into a source or target.
  read() {
    const rows: Row[] = this.db.current(this.db.entry(READ, [], TABLES));
    return rows.map(row => ({
      request: JSON.parse(row.request) as TransferAttempt,
      isCurrentSession: row.session === this.session,
      state: row.state,
      progress: row.progress ? JSON.parse(row.progress) as Progress : undefined,
      result: row.result ? JSON.parse(row.result) as TransferResult : undefined,
    }));
  }

  subscribe(notify: () => void) {
    return this.db.subscribe(this.db.entry(READ, [], TABLES), notify);
  }

  private write<T>(change: () => T) {
    return this.db.transaction(() => {
      if (this.db.get<{ user_version: number }>("PRAGMA user_version")?.user_version !== 5) {
        throw new Error("Unsupported Files database version");
      }
      return change();
    });
  }

  // A nested transaction can return after just a savepoint. A one-shot
  // live read hands off the bindings only after the outer commit. LiveDb
  // writes are synchronous, so even a silent rollback releases them this turn.
  submit(items: readonly StoredAttempt[], accept: () => void, previous?: StoredAttempt) {
    if (!items.length) return;
    const batch = randomUUID();
    const entry = this.db.entry("SELECT 1 FROM transfer_requests WHERE id = ? AND batch = ?",
      [items[0].request.id, batch], TABLES);
    const stop = this.db.subscribe(entry, () => {
      if (this.db.current(entry).length) {
        stop();
        accept();
      }
    });
    try {
      this.write(() => {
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
      queueMicrotask(stop);
    }
  }

  claim(request: TransferAttempt) {
    // A reader can re-enter the scheduler inside a transaction. An UPDATE
    // alone would then prove only that the inner savepoint succeeded.
    const key = [request.id, this.session, JSON.stringify(request)];
    const claimed = this.db.entry(`SELECT 1 FROM transfer_requests
      WHERE id = ? AND session = ? AND request = ? AND state = 'claimed'`, key, TABLES);
    if (this.db.current(claimed).length) return false;
    const changed = this.write(() => this.db.run(`UPDATE transfer_requests SET state = 'claimed'
      WHERE id = ? AND session = ? AND request = ? AND state = 'pending'`, key, TABLES).changes);
    return changed === 1 && this.db.current(claimed).length === 1;
  }

  progress(request: TransferAttempt, progress: Progress) {
    this.write(() => this.db.run(`UPDATE transfer_requests SET progress = ?
      WHERE id = ? AND session = ? AND request = ? AND state = 'claimed'`,
      [JSON.stringify(progress), request.id, this.session, JSON.stringify(request)], TABLES));
  }

  answer(request: TransferAttempt, result: TransferResult, state: Row["state"]) {
    this.write(() => this.db.run(`UPDATE transfer_requests SET state = 'answered', result = ?, progress = NULL
      WHERE id = ? AND session = ? AND request = ? AND state = ?`,
      [JSON.stringify(result), request.id, this.session, JSON.stringify(request), state], TABLES));
  }

  dismiss({ request, result }: StoredAttempt) {
    return this.write(() => this.db.run(`DELETE FROM transfer_requests
      WHERE id = ? AND session = ? AND request = ? AND state = 'answered' AND result = ?`,
      [request.id, this.session, JSON.stringify(request), JSON.stringify(result)], TABLES).changes === 1);
  }
}
