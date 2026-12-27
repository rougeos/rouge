// Disposable thumbnails, separate from window state (D513, D558). One lazy worker for
// the session, shared by the two visible readers and one optional save.
import { join } from "node:path";
import { Worker } from "node:worker_threads";
import type { DecodedPixels } from "@rouge-kit/react";
import { appFolders } from "@rouge-kit/system";
import type { ThumbnailStore } from "./visiblePictures.ts";

type Key = Parameters<ThumbnailStore["get"]>[0];
type Reply = DecodedPixels | undefined;

// All views and openings share this one account file, including its indexes.
const MAX_BYTES = 100_000_000;

export function thumbnailStore(bytes = MAX_BYTES): (ThumbnailStore & { close: () => Promise<void> }) | undefined {
  const { cache } = appFolders();
  if (!cache || !Number.isSafeInteger(bytes) || bytes < 8192 || bytes > MAX_BYTES) {
    return;
  }

  const path = join(cache, "thumbnails.sqlite");
  let worker: Worker | undefined;
  const replies = new Map<number, (pixels: Reply) => void>();
  let sequence = 0;
  let stopped!: () => void;
  const finished = new Promise<void>(resolve => { stopped = resolve; });
  let isClosed = false;
  let isWriting = false;

  function finish() {
    isClosed = true;
    replies.forEach(send => send(undefined));
    replies.clear();
    stopped();
  }

  function request(key: Key, pixels?: DecodedPixels): Promise<Reply> | undefined {
    // Never queue another decode's lookup behind a stalled save.
    if (isClosed || isWriting || !key.opening || replies.size >= 3) {
      return;
    }
    try {
      if (!worker) {
        // Like Kit's running-app reader, run the function from its own
        // text: the production app is bundled into a single module.
        worker = new Worker(`(${serve})()`, {
          eval: true, execArgv: [], workerData: { path, bytes },
        });
        worker.on("message", ({ id, answer }: { id: number; answer: Reply }) => {
          replies.get(id)?.(answer);
          replies.delete(id);
          if (!replies.size && !isClosed) {
            worker?.unref();
          }
        });
        worker.on("error", finish);
        worker.on("exit", finish);
      }
      worker.ref();
      const id = ++sequence;
      worker.postMessage({ id, key, pixels });
      return new Promise(resolve => replies.set(id, resolve));
    } catch {
      finish();
      void worker?.terminate();
    }
  }

  return {
    async get(key, signal) {
      if (!signal.aborted) {
        return request(key);
      }
    },
    async put(key, pixels) {
      const saved = request(key, pixels);
      if (saved) {
        isWriting = true;
        await saved;
        isWriting = false;
      }
    },
    close() {
      if (!worker) {
        finish();
      } else if (!isClosed) {
        worker.ref();
        worker.postMessage(undefined);
      }
      isClosed = true;
      return finished;
    },
  };
}

// Self-contained worker. A process exit can interrupt a save. Keep the
// rollback journal in memory, check each result, and drop back to ordinary
// decoding on any database error. No other files share this database.
function serve() {
  const { parentPort, workerData } = process.getBuiltinModule("node:worker_threads");
  const { DatabaseSync } = process.getBuiltinModule("node:sqlite");
  const { createHash } = process.getBuiltinModule("node:crypto");
  const { pathToFileURL } = process.getBuiltinModule("node:url");
  const { lstatSync } = process.getBuiltinModule("node:fs");
  const { path, bytes } = workerData;
  const existing = lstatSync(path, { throwIfNoEntry: false });
  if (existing && (!existing.isFile() || existing.nlink !== 1 || existing.size > bytes)) {
    return;
  }
  if (["-journal", "-wal", "-shm"].some(end => lstatSync(path + end, { throwIfNoEntry: false }))) {
    return;
  }

  const db = new DatabaseSync(`${pathToFileURL(path).href}?vfs=unix-excl`);
  db.exec("PRAGMA page_size=1024");
  const pageSize = Number(db.prepare("PRAGMA page_size").get()!.page_size);
  const pages = Math.floor(bytes / pageSize);
  if (pages < 8 || db.prepare("PRAGMA journal_mode=MEMORY").get()!.journal_mode !== "memory"
    || Number(db.prepare(`PRAGMA max_page_count=${pages}`).get()!.max_page_count) !== pages) {
    db.close();
    return;
  }
  db.exec(`
    PRAGMA temp_store=MEMORY;
    CREATE TABLE IF NOT EXISTS pictures (
      key BLOB PRIMARY KEY, width INTEGER, height INTEGER, rgba BLOB, digest BLOB, recent INTEGER
    );
    CREATE INDEX IF NOT EXISTS oldest ON pictures(recent);
  `);
  // Use a fixed-width range for the sequence so hits do not grow a row.
  let recent = Number(db.prepare("SELECT coalesce(max(recent), 4294967296) AS n FROM pictures").get()!.n);
  const find = db.prepare(`SELECT width,height,rgba,digest FROM pictures WHERE key = ?
    AND width BETWEEN 1 AND ? AND height BETWEEN 1 AND ? AND length(rgba) = width * height * 4`);
  const touch = db.prepare("UPDATE pictures SET recent = ? WHERE key = ?");
  const insert = db.prepare("INSERT OR REPLACE INTO pictures VALUES (?, ?, ?, ?, ?, ?)");
  const used = db.prepare("SELECT page_count - freelist_count AS n FROM pragma_page_count, pragma_freelist_count");
  const evict = db.prepare("DELETE FROM pictures WHERE rowid = (SELECT rowid FROM pictures ORDER BY recent LIMIT 1)");

  parentPort!.on("message", (job: { id: number; key: Key; pixels?: DecodedPixels } | undefined) => {
    if (!job) {
      db.close();
      parentPort!.close();
      return;
    }
    const { opening, path, name, size, facts: f } = job.key;
    const exact = JSON.stringify([opening, path, name, size.width, size.height,
      ...[f.dev, f.ino, f.size, f.mtimeNs, f.ctimeNs].map(String)]);
    const key = createHash("sha256").update(exact).digest();
    const digest = ({ width, height, rgba }: DecodedPixels) =>
      createHash("sha256").update(exact).update(JSON.stringify([width, height])).update(rgba).digest();

    let answer: Reply;
    if (job.pixels) {
      const { width, height, rgba } = job.pixels;
      const checksum = digest(job.pixels);
      if (rgba.length + 4 * pageSize <= bytes) {
        while (true) {
          try {
            insert.run(key, width, height, rgba, checksum, ++recent);
            break;
          } catch (error) {
            // SQLITE_FULL can also mean the volume is full. Stop if
            // there is room in our budget for the pixels and index pages.
            if ((error as { errcode?: number }).errcode !== 13 ||
                (pages - Number(used.get()!.n) - 4) * pageSize >= rgba.length || !evict.run().changes) {
              throw error;
            }
          }
        }
      }
    } else {
      const hit = find.get(key, size.width, size.height) as (DecodedPixels & { digest: Uint8Array }) | undefined;
      if (hit && digest(hit).equals(hit.digest)) {
        touch.run(++recent, key);
        answer = { width: hit.width, height: hit.height, rgba: hit.rgba };
      }
    }
    parentPort!.postMessage({ id: job.id, answer });
  });
}
