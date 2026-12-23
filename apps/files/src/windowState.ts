import { randomUUID } from "node:crypto";
import type { LiveDb } from "@rouge-kit/live-query";
import type { ClosingReason } from "@rouge-kit/react";
import { nameBytes } from "./byteNames.ts";
import type { FolderCache } from "./folderCache.ts";

export interface WindowState {
  readonly path: string;
  readonly selected: readonly string[];
  readonly direction: "ascending" | "descending";
}

type FileEdit =
  | { readonly kind: "createFolder"; readonly name: string }
  | { readonly kind: "rename"; readonly key: string; readonly name: string };

interface WindowRow {
  readonly path: string;
  readonly selected: string;
  readonly direction: string;
}

const TABLES = ["open_windows"];
const READ = "SELECT path, selected, direction FROM open_windows WHERE window_key = ?";

function validName(value: unknown): value is string {
  if (typeof value === "string" && value.startsWith("\0")) {
    nameBytes(value);
    return true;
  }
  return typeof value === "string" && value.length > 0 && value !== "." && value !== ".."
    && !value.includes("/") && !value.includes("\0");
}

function storedPath(path: string) {
  return path.includes("\0") ? "/" + JSON.stringify(path) : path;
}

function validate(path: string, selected: unknown, direction: string): WindowState {
  if ((path !== "" && !path.split("/").every(validName)) ||
      !Array.isArray(selected) || !selected.every(validName) ||
      (direction !== "ascending" && direction !== "descending")) {
    throw new Error("Invalid Files window state");
  }
  return { path, selected, direction };
}

// Resolve saved names against the current listing and search, keeping the
// saved choice intact while a directory is unavailable.
export function visibleSelection(state: WindowState, visible: ReadonlyMap<string, unknown>) {
  return state.selected.filter(name => visible.has(name));
}

// One store for the app's private database. The caller closes the database on
// quit. Only an explicit window close retires a key.
export class FilesWindows {
  private readonly db: LiveDb;
  private readonly decoded = new Map<string, { row: WindowRow; state: WindowState }>();

  constructor(db: LiveDb) {
    this.db = db;
    db.transaction(() => {
      const version = db.get<{ user_version: number }>("PRAGMA user_version")?.user_version;
      if (version === 0) {
        db.raw.exec(`
          CREATE TABLE open_windows (
            window_key TEXT PRIMARY KEY,
            path TEXT NOT NULL,
            selected TEXT NOT NULL,
            direction TEXT NOT NULL CHECK (direction IN ('ascending', 'descending'))
          ) STRICT;
          PRAGMA user_version = 1;
        `);
      } else if (version !== 1) {
        throw new Error("Unsupported Files database version");
      }
    });
  }

  // Bind once at startup, outside a write transaction. Only an explicit key
  // restores an existing window. A fresh launch never borrows another key.
  open(key = this.create()) {
    const entry = this.db.entry(READ, [key], TABLES);
    const get = () => {
      const row = this.db.current(entry)[0];
      if (!row) {
        throw new Error("Unknown Files window");
      }
      return this.decode(key, row);
    };
    get();
    // Keep the entry live through async preload, before React subscribes.
    const listeners = new Set<() => void>();
    // A visit away and back can leave identical values in SQLite. Observe
    // each committed change while following the result of a file operation.
    let following: { readonly row: WindowRow } | undefined;
    const stop = this.db.subscribe(entry, () => {
      if (following) {
        const row = this.db.current(entry)[0];
        if (row?.path !== following.row.path || row.selected !== following.row.selected) {
          following = undefined;
        }
      }
      listeners.forEach(notify => notify());
    });
    let finished = false;
    return {
      key,
      get,
      subscribe(notify: () => void) {
        listeners.add(notify);
        return () => { listeners.delete(notify); };
      },
      update: (change: Partial<WindowState>) => {
        if (finished) {
          throw new Error("Files window no longer open");
        }
        if (change.path !== undefined || change.selected !== undefined) {
          following = undefined;
        }
        this.save(key, { ...get(), ...change });
      },
      // Keep file errors intact. Once the change succeeds, a
      // selection write failure must never invite repeating the operation.
      edit: async (
        cache: Pick<FolderCache, "createFolder" | "rename">, change: FileEdit,
      ): Promise<"selected" | "superseded" | "notSaved"> => {
        if (finished) {
          throw new Error("Files window no longer open");
        }
        const { path, selected } = get();
        if (change.kind === "rename" && (selected.length !== 1 || selected[0] !== change.key)) {
          throw Object.assign(new Error("Selection changed"), { code: "ESTALE" });
        }
        const { name } = change;
        const operation = { row: this.db.current(entry)[0] };
        following = operation;
        try {
          if (change.kind === "rename") {
            await cache.rename(path, change.key, name);
          } else {
            await cache.createFolder(path, name);
          }
          if (following !== operation) {
            return "superseded";
          }
          try {
            this.save(key, { ...get(), selected: [name] });
            return "selected";
          } catch {
            return "notSaved";
          }
        } finally {
          if (following === operation) {
            following = undefined;
          }
        }
      },
      finish: (reason: ClosingReason) => {
        if (finished) {
          return;
        }
        finished = true;
        following = undefined;
        stop();
        listeners.clear();
        if (reason === "closed") {
          this.retire(key);
        }
      },
    };
  }

  keys(): string[] {
    return this.db.raw.all<{ window_key: string }>("SELECT window_key FROM open_windows ORDER BY rowid")
      .map(row => row.window_key);
  }

  create(path = ""): string {
    validate(path, [], "ascending");
    const key = randomUUID();
    this.db.run("INSERT INTO open_windows VALUES (?, ?, '[]', 'ascending')", [key, storedPath(path)], TABLES);
    return key;
  }

  get(key: string): WindowState | undefined {
    // An initial read can happen inside a transaction. Seeding a live query
    // there would retain the tentative row if the transaction rolls back.
    const row = this.db.get<WindowRow>(READ, [key]);
    if (!row) {
      this.decoded.delete(key);
      return undefined;
    }
    return this.decode(key, row);
  }

  private decode(key: string, row: WindowRow): WindowState {
    // Preserve snapshot identity without letting a memoized value override SQLite.
    const cached = this.decoded.get(key);
    if (cached && cached.row.path === row.path && cached.row.selected === row.selected
      && cached.row.direction === row.direction) {
      return cached.state;
    }
    // Stored paths were always relative. Reserve a slash tag for JSON paths
    // so SQLite text never has an embedded NUL. Selection is already JSON.
    const path = row.path.startsWith('/"') ? JSON.parse(row.path.slice(1)) : row.path;
    const state = validate(path, JSON.parse(row.selected), row.direction);
    Object.freeze(state.selected);
    Object.freeze(state);
    this.decoded.set(key, { row, state });
    return state;
  }

  subscribe(key: string, notify: () => void): () => void {
    return this.db.subscribe(this.db.entry(READ, [key], TABLES), notify);
  }

  save(key: string, state: WindowState): void {
    const { path, selected, direction } = validate(state.path, state.selected, state.direction);
    const result = this.db.run(
      "UPDATE open_windows SET path = ?, selected = ?, direction = ? WHERE window_key = ?",
      [storedPath(path), JSON.stringify(selected), direction, key], TABLES,
    );
    if (!result.changes) {
      throw new Error("Files window no longer open");
    }
  }

  retire(key: string): void {
    this.db.run("DELETE FROM open_windows WHERE window_key = ?", [key], TABLES);
    this.decoded.delete(key);
  }
}
