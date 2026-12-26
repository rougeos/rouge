import { randomUUID } from "node:crypto";
import { tellReaders, type LiveDb } from "@rouge-kit/live-query";
import type { ClosingReason, WindowSize } from "@rouge-kit/react";
import { isNameKey } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { confirmedSelection, selectionProof, type ObserveSelection } from "./selectionProof.ts";

export interface WindowState {
  readonly path: string;
  readonly selected: readonly string[];
  readonly direction: "ascending" | "descending";
}

interface WindowRow {
  readonly path: string;
  readonly selected: string;
  readonly direction: string;
}

interface SidebarLayout {
  readonly width: number;
  readonly isCollapsed: boolean;
}

const TABLES = ["open_windows"];
const READ = "SELECT path, selected, direction FROM open_windows WHERE window_key = ?";

// A navigation subscriber can cancel a pending desktop open. A layout
// change must not publish a new visit, even for the same window.
const READ_SIDEBAR = "SELECT sidebar_width, sidebar_hidden FROM open_windows WHERE window_key = ?";

function isSide(value: number | null): value is number {
  return value !== null && Number.isFinite(value) && value > 0;
}

function storedPath(path: string) {
  return path.includes("\0") ? "/" + JSON.stringify(path) : path;
}

function validate(path: string, selected: unknown, direction: string): WindowState {
  if ((path !== "" && !path.split("/").every(isNameKey)) ||
      !Array.isArray(selected) || !selected.every(isNameKey) ||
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
        `);
      }
      if (version === 0 || version === 1) {
        db.raw.exec(`
          ALTER TABLE open_windows ADD COLUMN selection_proof TEXT;
          -- An already open v1 connection can still update these columns.
          -- It cannot invalidate a proof or pending marker on its own.
          CREATE TRIGGER forget_selection AFTER UPDATE OF path, selected ON open_windows
          WHEN OLD.selection_proof IS NOT NULL AND NEW.selection_proof IS OLD.selection_proof
            AND (NEW.path <> OLD.path OR NEW.selected <> OLD.selected)
          BEGIN
            UPDATE open_windows SET selection_proof = NULL WHERE window_key = NEW.window_key;
          END;
          PRAGMA user_version = 2;
        `);
      }
      if (version === 0 || version === 1 || version === 2) {
        db.raw.exec(`
          ALTER TABLE open_windows ADD COLUMN sidebar_width INTEGER NOT NULL DEFAULT 200 CHECK (sidebar_width > 0);
          ALTER TABLE open_windows ADD COLUMN sidebar_hidden INTEGER NOT NULL DEFAULT 0 CHECK (sidebar_hidden IN (0, 1));
          PRAGMA user_version = 3;
        `);
      }
      if (version === 0 || version === 1 || version === 2 || version === 3) {
        db.raw.exec(`
          ALTER TABLE open_windows ADD COLUMN window_width REAL;
          ALTER TABLE open_windows ADD COLUMN window_height REAL;
          PRAGMA user_version = 4;
        `);
      }
      if (version === 0 || version === 1 || version === 2 || version === 3 || version === 4) {
        db.raw.exec(`
          CREATE TABLE transfer_requests (
            id TEXT PRIMARY KEY,
            session TEXT NOT NULL,
            batch TEXT NOT NULL,
            request TEXT NOT NULL,
            state TEXT NOT NULL CHECK (state IN ('pending', 'claimed', 'answered')),
            progress TEXT,
            result TEXT
          ) STRICT;
          PRAGMA user_version = 5;
        `);
      } else if (version !== 5) {
        throw new Error("Unsupported Files database version");
      }
    });
  }

  // Check while holding the write transaction. Another process may
  // have upgraded this database since this connection opened it.
  private write(sql: string, values: (string | number | null)[]) {
    return this.db.transaction(() => {
      if (this.db.get<{ user_version: number }>("PRAGMA user_version")?.user_version !== 5) {
        throw new Error("Unsupported Files database version");
      }
      return this.db.run(sql, values, TABLES);
    });
  }

  // Bind once at startup, outside a write transaction. Only an explicit key
  // restores an existing window. A fresh launch never borrows another key.
  open(key = this.create(), observe?: ObserveSelection) {
    const entry = this.db.entry(READ, [key], TABLES);
    const saved = () => {
      const row = this.db.current(entry)[0];
      if (!row) {
        throw new Error("Unknown Files window");
      }
      return this.decode(key, row);
    };
    // Keep the original names on disk if the folder is offline. They
    // must never reach the view until each item has been confirmed.
    const initial = saved();
    // Sorting changes the snapshot, but not which names the proof covers.
    const sameSelection = (state: WindowState) => state.path === initial.path
      && state.selected.length === initial.selected.length
      && state.selected.every((name, index) => initial.selected[index] === name);
    let visible: readonly string[] | undefined = initial.selected.length ? [] : undefined;
    let shown: WindowState | undefined;
    let last: WindowState | undefined;
    const get = () => {
      const current = saved();
      if (!visible) return current;
      if (!shown || last !== current) {
        last = current;
        shown = Object.freeze({ ...current, selected: Object.freeze(sameSelection(current) ? visible : []) });
      }
      return shown;
    };
    // Keep the entry live through async preload, before React subscribes.
    const listeners = new Set<() => void>();
    let revision = 0;
    // A visit away and back can leave identical values in SQLite. Observe
    // each committed change while following the result of a file operation.
    let following: { readonly row: WindowRow; readonly controller: AbortController } | undefined;
    const stopFollowing = () => {
      const previous = following;
      following = undefined;
      previous?.controller.abort();
    };
    const stop = this.db.subscribe(entry, () => {
      revision++;
      try {
        if (following) {
          // A failed read may hide a visit away. Keep following only after
          // confirming that the path and selection still match.
          const operation = following;
          let row;
          try {
            row = this.db.current(entry)[0];
          } finally {
            if (row?.path !== operation.row.path || row.selected !== operation.row.selected) stopFollowing();
          }
        }
      } finally {
        tellReaders(listeners);
      }
    });
    const lifetime = new AbortController();
    const closed = lifetime.signal;
    const sidebar = this.db.entry(READ_SIDEBAR, [key], TABLES);
    const sidebarListeners = new Set<() => void>();
    const stopSidebar = this.db.subscribe(sidebar, () => tellReaders(sidebarListeners));
    let layout: SidebarLayout | undefined;
    const getSidebar = () => {
      const row = this.db.current(sidebar)[0];
      if (!row) {
        throw new Error("Unknown Files window");
      }
      const width = row.sidebar_width;
      const isCollapsed = row.sidebar_hidden === 1;
      if (!layout || layout.width !== width || layout.isCollapsed !== isCollapsed) {
        layout = Object.freeze({ width, isCollapsed });
      }
      return layout;
    };
    let pending = new AbortController();
    const restore = async (signal: AbortSignal) => {
      if (!visible || !observe) return;
      try {
        const row = this.db.get<{ selection_proof: string | null }>(
          "SELECT selection_proof FROM open_windows WHERE window_key = ?", [key],
        );
        const proof = row?.selection_proof;
        if (!proof) return;
        const confirmed = await confirmedSelection(initial, proof, observe, signal);
        if (signal.aborted || !confirmed.length || !sameSelection(saved()) || !this.db.get(
          "SELECT 1 FROM open_windows WHERE window_key = ? AND selection_proof = ?", [key, proof],
        )) return;
        visible = confirmed;
        shown = undefined;
      } catch {
        return; // Keep unconfirmed names hidden.
      }
      tellReaders(listeners);
    };
    const update = (change: Partial<WindowState>) => {
      if (closed.aborted) {
        throw new Error("Files window no longer open");
      }
      if (change.path === undefined && change.selected === undefined) {
        if (change.direction) {
          this.write("UPDATE open_windows SET direction = ? WHERE window_key = ?", [change.direction, key]);
        }
        return;
      }
      stopFollowing();
      const beforeWrite = revision;
      const before = get();
      const next = { ...before, ...change };
      if (next.path !== before.path && !change.selected) next.selected = [];
      // A marker cannot restore anything. Only this capture can replace
      // it, even if an old process switches A → B → A while we wait.
      const marker = observe && next.selected.length ? randomUUID() : null;
      const masked = visible;
      visible = undefined;
      const prior = pending;
      pending = new AbortController();
      const capture = pending.signal;
      try {
        this.persist(key, next, marker);
      } catch (error) {
        visible = masked;
        pending = prior;
        throw error;
      }
      prior.abort();
      // Saving the same hidden names may change only the view. Check for
      // a notification instead of reading a possibly failed refresh.
      if (masked && beforeWrite === revision) tellReaders(listeners);
      if (capture.aborted || !observe || !marker) return;
      const remember = async () => {
        const current = saved();
        const result = await observe(current, capture);
        if (capture.aborted) return;
        const proof = result && selectionProof(current, result);
        this.write("UPDATE open_windows SET selection_proof = ? WHERE window_key = ? AND selection_proof = ?",
          [proof ?? null, key, marker]);
      };
      void remember().catch(() => { /* Keeping the marker cannot restore a selection. */ });
    };
    // Start before the naming prompt. Dismissal cancels even the initial read.
    const beginEdit = <Status extends "confirmed" | "changed" | "unverified">(
      prepare: (signal: AbortSignal) => Promise<(name: string) => Promise<Status>>,
    ) => {
      if (closed.aborted) throw new Error("Files window no longer open");
      stopFollowing();
      const operation = { row: this.db.current(entry)[0], controller: new AbortController() };
      following = operation;
      const cancel = () => {
        if (following === operation) stopFollowing();
      };
      // Once the edit succeeds, a selection write failure must never
      // invite repeating the operation.
      const select = (name: string): "selected" | "superseded" | "notSaved" => {
        if (following !== operation) return "superseded";
        try {
          update({ selected: [name] });
          return "selected";
        } catch {
          return "notSaved";
        }
      };
      const { signal } = operation.controller;
      const prepared = prepare(signal);
      const ready = prepared.then(() => {});
      // The editor can close without awaiting the initial read.
      void ready.catch(cancel);
      let submitting = false;
      return {
        ready,
        cancel,
        // Only a rejection means nothing was written. A changed or unverified
        // destination is final and must not receive a new selection.
        async confirm(name: string) {
          if (submitting) throw Object.assign(new Error(), { code: "ESTALE" });
          submitting = true;
          try {
            const apply = await prepared;
            if (signal.aborted) throw Object.assign(new Error(), { code: "ESTALE" });
            const status = await apply(name);
            return status === "confirmed" ? select(name) : status;
          } catch (error) {
            // A corrected name uses the original capture, never a new one.
            const code = (error as NodeJS.ErrnoException).code;
            if (code === "EEXIST" || code === "EINVAL" || code === "ENAMETOOLONG") submitting = false;
            throw error;
          } finally {
            if (submitting) cancel();
          }
        },
      };
    };
    return {
      restored: restore(pending.signal),
      key,
      // A closed view can still have a saved row until the next render.
      get isOpen() { return !closed.aborted; },
      closed,
      get,
      cancelRestore() {
        if (visible) pending.abort();
      },
      subscribe(notify: () => void) {
        listeners.add(notify);
        return () => { listeners.delete(notify); };
      },
      update,
      sidebar: {
        get: getSidebar,
        subscribe(notify: () => void) {
          sidebarListeners.add(notify);
          return () => { sidebarListeners.delete(notify); };
        },
        // Compare in SQLite. Inside a transaction the live result still
        // shows the last commit, even after an earlier resize in that batch.
        resize: (width: number) => {
          if (closed.aborted || !Number.isSafeInteger(width) || width <= 0) return;
          this.write("UPDATE open_windows SET sidebar_width = ? WHERE window_key = ? AND sidebar_width <> ?",
            [width, key, width]);
        },
        setCollapsed: (isCollapsed: boolean) => {
          if (closed.aborted) return;
          const hidden = isCollapsed ? 1 : 0;
          this.write("UPDATE open_windows SET sidebar_hidden = ? WHERE window_key = ? AND sidebar_hidden <> ?",
            [hidden, key, hidden]);
        },
      },
      beginCreateFolder: (cache: Pick<FolderCache, "prepareCreateFolder">, shown: FolderSnapshot) => {
        return beginEdit(signal => cache.prepareCreateFolder(get().path, shown, signal));
      },
      beginRename: (cache: Pick<FolderCache, "prepareRename">, shown: FolderSnapshot, key: string) => {
        const { path, selected } = get();
        if (selected.length !== 1 || selected[0] !== key) {
          throw Object.assign(new Error("Selection changed"), { code: "ESTALE" });
        }
        return beginEdit(signal => cache.prepareRename(path, key, shown, signal));
      },
      finish: (reason: ClosingReason) => {
        if (closed.aborted) {
          return;
        }
        lifetime.abort();
        stopFollowing();
        pending.abort();
        stop();
        stopSidebar();
        listeners.clear();
        sidebarListeners.clear();
        if (reason === "closed") {
          this.retire(key);
        }
      },
    };
  }

  // The very first render needs the preferred size, before the folder is ready.
  // A resize must not notify navigation or change the sidebar's saved width.
  size(key: string): WindowSize | undefined {
    const row = this.db.get<{ width: number | null; height: number | null }>(
      "SELECT window_width AS width, window_height AS height FROM open_windows WHERE window_key = ?", [key],
    );
    if (!row || !isSide(row.width) || !isSide(row.height)) return undefined;
    return { width: row.width, height: row.height };
  }

  resize(key: string, { width, height }: WindowSize): void {
    if (!isSide(width) || !isSide(height)) return;
    this.write("UPDATE open_windows SET window_width = ?, window_height = ? WHERE window_key = ?", [width, height, key]);
  }

  keys(): string[] {
    return this.db.raw.all<{ window_key: string }>("SELECT window_key FROM open_windows ORDER BY rowid")
      .map(row => row.window_key);
  }

  create(path = "", key = randomUUID()): string {
    validate(path, [], "ascending");
    this.write("INSERT INTO open_windows (window_key, path, selected, direction) VALUES (?, ?, '[]', 'ascending')",
      [key, storedPath(path)]);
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
    this.persist(key, state, null);
  }

  private persist(key: string, state: WindowState, marker: string | null) {
    const { path, selected, direction } = validate(state.path, state.selected, state.direction);
    const result = this.write(
      "UPDATE open_windows SET path = ?, selected = ?, direction = ?, selection_proof = ? WHERE window_key = ?",
      [storedPath(path), JSON.stringify(selected), direction, marker, key],
    );
    if (!result.changes) {
      throw new Error("Files window no longer open");
    }
  }

  retire(key: string): void {
    this.write("DELETE FROM open_windows WHERE window_key = ?", [key]);
    this.decoded.delete(key);
  }
}
