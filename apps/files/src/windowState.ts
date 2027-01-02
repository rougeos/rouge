import { randomUUID } from "node:crypto";
import { tellReaders, type LiveDb } from "@rouge-kit/live-query";
import type { ClosingReason, WindowSize } from "@rouge-kit/react";
import { isWindowPath } from "./accountPlaces.ts";
import { isNameKey } from "./byteNames.ts";
import type { FolderCache, FolderSnapshot } from "./folderCache.ts";
import { TRASH_PATH } from "./trashPath.ts";
import { confirmedSelection, selectionProof, type ObserveSelection } from "./selectionProof.ts";
import { FILES_DB_VERSION, requireFilesVersion, writeFilesDb } from "./writeFilesDb.ts";

export type FilesView = "icons" | "list" | "columns";

export interface SavedWindow {
  readonly key: string;
  readonly id: string;
  readonly run: string | null;
}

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

export { TRASH_PATH };

/** The folder of Files that a window reads while it shows a location. */
export function folderPath(path: string) {
  return path === TRASH_PATH ? "" : path;
}

// Saved as the top of Files with a first selected name too long for any disk, so that
// the database keeps its version and an earlier Files opens the row at its top.
export const TRASH_MARKER = "com.rougeos.Files.trash".padEnd(256, ".");

// A place outside Files (D577) is saved beside the path in the same way: an earlier Files opens the
// row at the top of Files, and what is inside Files is saved as it always was.
const PLACE_MARKER = "com.rougeos.Files.place:";

function placeMarker(path: string) {
  return (PLACE_MARKER + Buffer.from(JSON.stringify(path)).toString("base64url") + ".").padEnd(256, ".");
}

function markedPlace(marker: unknown): string | undefined {
  if (typeof marker === "string" && marker.startsWith(PLACE_MARKER)) {
    return JSON.parse(Buffer.from(marker.slice(PLACE_MARKER.length).split(".", 1)[0], "base64url").toString());
  }
}

const TABLES = ["open_windows"];
const READ = "SELECT path, selected, direction FROM open_windows WHERE window_key = ?";

// A navigation subscriber can cancel a pending desktop open. A layout
// change must not publish a new visit, even for the same window.
const READ_SIDEBAR = "SELECT sidebar_width, sidebar_hidden FROM open_windows WHERE window_key = ?";

function isSide(value: number | null): value is number {
  return value !== null && Number.isFinite(value) && value > 0;
}

function stored(path: string, selected: readonly string[]) {
  if (path === TRASH_PATH) {
    return ["", JSON.stringify([TRASH_MARKER, ...selected])] as const;
  }
  if (path.startsWith("/")) {
    return ["", JSON.stringify([placeMarker(path), ...selected])] as const;
  }
  return [path.includes("\0") ? "/" + JSON.stringify(path) : path, JSON.stringify(selected)] as const;
}

function validate(path: string, selected: unknown, direction: string): WindowState {
  if (!isWindowPath(path) ||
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
  private readonly run: string | null;
  private readonly closed = new Set<string>();
  // Bound controllers include one preparing its first render, but no dormant rows.
  private mounted = 0;
  private readonly decoded = new Map<string, { row: WindowRow; state: WindowState }>();

  constructor(db: LiveDb, run?: string) {
    this.db = db;
    this.run = run ?? null;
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
      }
      if (version !== undefined && version >= 0 && version <= 5) {
        db.raw.exec(`
          ALTER TABLE open_windows ADD COLUMN placement_id TEXT;
          CREATE TABLE last_closed_window (
            slot INTEGER PRIMARY KEY CHECK (slot = 1),
            placement_id TEXT NOT NULL
          ) STRICT;
          PRAGMA user_version = 6;
        `);
      }
      if (version !== undefined && version >= 0 && version <= 6) {
        db.raw.exec(`
          ALTER TABLE open_windows ADD COLUMN folder_view TEXT NOT NULL DEFAULT 'list'
            CHECK (folder_view IN ('icons', 'list', 'columns'));
          CREATE TABLE last_active_window (
            slot INTEGER PRIMARY KEY CHECK (slot = 1),
            window_key TEXT,
            folder_view TEXT NOT NULL,
            sidebar_width INTEGER NOT NULL
          ) STRICT;
          INSERT INTO last_active_window VALUES (1, NULL, 'list', 200);
          PRAGMA user_version = 7;
        `);
      }
      if (version !== undefined && version >= 0 && version <= 7) {
        db.raw.exec(`
          ALTER TABLE open_windows ADD COLUMN run_id TEXT;
          ALTER TABLE open_windows ADD COLUMN is_closed INTEGER NOT NULL DEFAULT 0 CHECK (is_closed IN (0, 1));
          PRAGMA user_version = 8;
        `);
      } else {
        requireFilesVersion(version);
      }
    });
  }

  private write(sql: string, values: (string | number | null)[]) {
    return writeFilesDb(this.db, () => this.db.run(sql, values, TABLES));
  }

  // Bind once at startup, outside a write transaction. Only an explicit key
  // restores an existing window. A fresh launch never borrows another key.
  open(
    key = this.create(), observe?: ObserveSelection, folders?: Pick<FolderCache, "deferUntilReadable" | "transfers">,
    onActivate?: () => void,
  ) {
    const id = this.placement(key);
    const owner = id === undefined ? undefined : this.restoreKeys([id])[0];
    if (id === undefined || owner?.key !== key) {
      throw new Error("Unknown Files window");
    }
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
    let maskedSelection = initial;
    // Sorting changes the snapshot, but not which names the proof covers.
    const sameSelection = (state: WindowState) => state.path === maskedSelection.path
      && state.selected.length === maskedSelection.selected.length
      && state.selected.every((name, index) => maskedSelection.selected[index] === name);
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
    const subscribe = (notify: () => void) => {
      listeners.add(notify);
      return () => { listeners.delete(notify); };
    };
    // A completed identity check updates the screen without superseding
    // an Open or Show already preparing a new visit.
    let revision = Symbol();
    // A visit away and back can leave identical values in SQLite. Observe
    // each committed change while following the result of a file operation.
    let following: { readonly row: WindowRow; readonly controller: AbortController } | undefined;
    const stopFollowing = () => {
      const previous = following;
      following = undefined;
      previous?.controller.abort();
    };
    const stop = this.db.subscribe(entry, () => {
      revision = Symbol();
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
    const view = this.db.entry("SELECT folder_view FROM open_windows WHERE window_key = ?", [key], TABLES);
    const viewListeners = new Set<() => void>();
    const stopView = this.db.subscribe(view, () => tellReaders(viewListeners));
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
    const restore = async (signal: AbortSignal, originalProof?: string) => {
      if (!visible || !observe || signal.aborted) return;
      try {
        const row = this.db.get<{ selection_proof: string | null }>(
          "SELECT selection_proof FROM open_windows WHERE window_key = ?", [key],
        );
        const proof = row?.selection_proof;
        if (!proof || (originalProof !== undefined && proof !== originalProof)) return;
        // Only a failed first listing defers the original check. A missing
        // identity or a mismatch on a readable listing is final.
        if (originalProof === undefined && folders?.deferUntilReadable(
          initial.path, signal, () => { void restore(signal, proof); },
        )) {
          return;
        }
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
    const update = (change: Partial<WindowState>, matched?: string) => {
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
      // Trash selections are never confirmed again, so a reopened window shows none.
      const marker = !matched && observe && next.selected.length && next.path !== TRASH_PATH ? randomUUID() : null;
      const masked = visible;
      visible = undefined;
      const prior = pending;
      pending = new AbortController();
      const capture = pending.signal;
      try {
        this.persist(key, next, matched ?? marker);
      } catch (error) {
        visible = masked;
        pending = prior;
        throw error;
      }
      prior.abort();
      // Saving the same hidden names may change only the view. Check for
      // a notification instead of reading a possibly failed refresh.
      if (masked && beforeWrite === revision) {
        revision = Symbol();
        tellReaders(listeners);
      }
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
            const write = async () => {
              const apply = await prepared;
              if (signal.aborted) throw Object.assign(new Error(), { code: "ESTALE" });
              const status = await apply(name);
              return status === "confirmed" ? select(name) : status;
            };
            return await (folders ? folders.transfers.runEdit(write) : write());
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
    this.mounted++;
    return {
      restored: restore(pending.signal),
      id,
      key,
      // A closed view can still have a saved row until the next render.
      get isOpen() { return !closed.aborted; },
      closed,
      get,
      // A listing refresh can narrow this visit without saving a new choice.
      // Keep the original identities, even for replacements still highlighted.
      retainSelection(state: WindowState, names: ReadonlySet<string>) {
        if (closed.aborted || get() !== state) return;
        const retained = state.selected.filter(name => names.has(name));
        if (retained.length === state.selected.length) return;
        maskedSelection = saved();
        visible = retained;
        shown = undefined;
        revision = Symbol();
        tellReaders(listeners);
      },
      cancelRestore() {
        if (visible) pending.abort();
      },
      subscribe,
      get visit() { return revision; },
      subscribeVisit(notify: () => void) {
        let seen = revision;
        return subscribe(() => {
          if (seen !== revision) {
            seen = revision;
            notify();
          }
        });
      },
      update: (change: Partial<WindowState>) => update(change),
      // Save exactly what was matched. Looking up the same name a second
      // time could save an identity that belongs to a replacement.
      reveal(path: string, name: string, proof: string) {
        update({ path, selected: [name] }, proof);
      },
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
      // Only actual window focus changes the source of a new browser's layout.
      // A restored row may be mounted and updated in the background.
      activate: () => {
        if (closed.aborted) return;
        onActivate?.();
        writeFilesDb(this.db, () => this.db.run(`
          UPDATE last_active_window SET window_key = ?
          WHERE window_key IS NOT ? AND EXISTS (SELECT 1 FROM open_windows WHERE window_key = ?)
        `, [key, key, key], ["last_active_window"]));
      },
      view: {
        get: (): FilesView => {
          const row = this.db.current(view)[0];
          if (!row) throw new Error("Unknown Files window");
          return row.folder_view;
        },
        subscribe(notify: () => void) {
          viewListeners.add(notify);
          return () => { viewListeners.delete(notify); };
        },
        set: (next: FilesView) => {
          if (closed.aborted) return;
          this.write("UPDATE open_windows SET folder_view = ? WHERE window_key = ? AND folder_view <> ?",
            [next, key, next]);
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
        this.mounted--;
        lifetime.abort();
        stopFollowing();
        pending.abort();
        stop();
        stopView();
        viewListeners.clear();
        stopSidebar();
        listeners.clear();
        sidebarListeners.clear();
        if (reason === "closed") {
          this.retire(key, "closed", owner);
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

  // The desktop forgets an app's windows at a Quit, so Files remembers which
  // rows to bring back itself, front first. The table stands beside the
  // versioned schema: an older Files passes over it and still opens the rows.
  keepForQuit(key: string, position: number): void {
    writeFilesDb(this.db, () => {
      this.db.raw.exec(`CREATE TABLE IF NOT EXISTS quit_windows (
        window_key TEXT PRIMARY KEY, position INTEGER NOT NULL) STRICT`);
      this.db.run("INSERT OR REPLACE INTO quit_windows (window_key, position) VALUES (?, ?)",
        [key, position], ["quit_windows"]);
    });
  }

  // One reopening takes them all, as one desktop offer does. A later Quit
  // keeps again whatever is still open or on its way. They join this run:
  // the person's Quit closed them, whatever became of the run that kept them.
  takeKept(): SavedWindow[] {
    if (!this.db.get("SELECT 1 FROM sqlite_master WHERE name = 'quit_windows'")) return [];
    const read = () => this.restoreKeys(this.db.raw.all<{ id: string }>(`
      SELECT COALESCE(placement_id, window_key) AS id FROM quit_windows
      JOIN open_windows USING (window_key) ORDER BY position, quit_windows.rowid
    `).map(row => row.id));
    try {
      return writeFilesDb(this.db, () => {
        if (this.run) {
          this.db.run("UPDATE open_windows SET run_id = ? WHERE window_key IN (SELECT window_key FROM quit_windows)",
            [this.run], TABLES);
        }
        const rows = read();
        this.db.run("DELETE FROM quit_windows", [], ["quit_windows"]);
        return rows;
      });
    } catch {
      // They open all the same.
      return read();
    }
  }

  // Until a placement is reused, it is the original window key, including
  // for rows saved by older versions. Writes always use the lifetime key.
  placement(key: string): string | undefined {
    return this.db.get<{ id: string }>(
      "SELECT COALESCE(placement_id, window_key) AS id FROM open_windows WHERE window_key = ?", [key],
    )?.id;
  }

  // The desktop offers placements from front to back. A fresh row may
  // be using a closed window's place, so its own key need not be on the list.
  restoreKeys(placements: readonly string[]): SavedWindow[] {
    return Array.from(new Set(placements)).flatMap(id => {
      const [row, other] = this.db.raw.all<{ key: string; run: string | null; isClosed: number }>(
        `SELECT window_key AS key, run_id AS run, is_closed AS isClosed FROM open_windows
         WHERE COALESCE(placement_id, window_key) = ? LIMIT 2`, [id],
      );
      if (!row || other || row.isClosed || this.closed.has(row.key)) { return []; }
      return [{ id, key: row.key, run: row.run }];
    });
  }

  matches({ id, key, run }: SavedWindow): boolean {
    if (this.db.get<{ user_version: number }>("PRAGMA user_version")?.user_version !== FILES_DB_VERSION) {
      return false;
    }
    const [saved] = this.restoreKeys([id]);
    return saved?.key === key && saved.run === run;
  }

  // Check the offer again under the write lock. A delayed request cannot
  // claim the next browser that reused the placement.
  claim(saved: SavedWindow): SavedWindow | undefined {
    if (saved.run === this.run) { return this.matches(saved) ? saved : undefined; }
    if (!this.run) { return undefined; }
    return writeFilesDb(this.db, () => {
      if (!this.matches(saved)) { return undefined; }
      const result = this.db.run("UPDATE open_windows SET run_id = ? WHERE window_key = ?",
        [this.run, saved.key], TABLES);
      if (!result.changes) { throw new Error("Unable to change the saved window owner"); }
      return { ...saved, run: this.run };
    });
  }

  // Even if deletion failed, keep this key out of late offers in this
  // process. A smaller independent write may survive a restart too.
  rememberClose({ id, key, run }: SavedWindow) {
    this.closed.add(key);
    this.write(`UPDATE open_windows SET is_closed = 1
      WHERE window_key = ? AND COALESCE(placement_id, window_key) = ? AND run_id IS ?`, [key, id, run]);
  }

  // A restore may come later. Leave unrelated saved rows alone and
  // never take a placement already claimed by one of them.
  // A second window can finish loading first. Only the one that reserved
  // the last closed place may still use it once a sibling has mounted.
  nextPlacement(reserved?: string): string | undefined {
    if (this.mounted && reserved === undefined) return undefined;
    const id = this.db.get<{ placement_id: string }>(`
      SELECT placement_id FROM last_closed_window AS last
      WHERE NOT EXISTS (
        SELECT 1 FROM open_windows WHERE COALESCE(placement_id, window_key) = last.placement_id
      )
    `)?.placement_id;
    return reserved === undefined || reserved === id ? id : undefined;
  }

  create(path = "", key = randomUUID(), reservedPlacement?: string): string {
    validate(path, [], "ascending");
    // Check again under the write lock after any asynchronous folder read.
    writeFilesDb(this.db, () => this.db.run(`
      INSERT INTO open_windows (window_key, path, selected, direction, placement_id, run_id, folder_view, sidebar_width)
      SELECT ?, ?, ?, 'ascending', ?, ?,
        COALESCE(active.folder_view, last.folder_view), COALESCE(active.sidebar_width, last.sidebar_width)
      FROM last_active_window AS last LEFT JOIN open_windows AS active USING (window_key)
    `, [key, ...stored(path, []), this.nextPlacement(reservedPlacement) ?? null, this.run], TABLES));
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
    let path = row.path.startsWith('/"') ? JSON.parse(row.path.slice(1)) : row.path;
    let selected = JSON.parse(row.selected);
    if (path === "" && Array.isArray(selected) && selected[0] === TRASH_MARKER) {
      path = TRASH_PATH;
      selected = selected.slice(1);
    }
    const place = path === "" && Array.isArray(selected) ? markedPlace(selected[0]) : undefined;
    if (place !== undefined) {
      path = place;
      selected = selected.slice(1);
    }
    const state = validate(path, selected, row.direction);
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
      [...stored(path, selected), direction, marker, key],
    );
    if (!result.changes) {
      throw new Error("Files window no longer open");
    }
  }

  retire(key: string, reason: "closed" | "failed" = "closed", expected?: SavedWindow): void {
    writeFilesDb(this.db, () => {
      if (expected && (key !== expected.key || !this.matches(expected))) { return; }
      const id = this.placement(key);
      // While open the browser row is authoritative. Preserve just its two
      // choices on retirement, independently of which placement closes last.
      if (id !== undefined) {
        this.db.run(`
          UPDATE last_active_window SET window_key = NULL, (folder_view, sidebar_width) =
            (SELECT folder_view, sidebar_width FROM open_windows WHERE window_key = ?)
          WHERE window_key = ?
        `, [key, key], ["last_active_window"]);
      }
      const deleted = this.db.run("DELETE FROM open_windows WHERE window_key = ?", [key], TABLES);
      if (expected && !deleted.changes) {
        throw new Error("Unable to remove the saved window");
      }
      if (reason === "closed" && deleted.changes && id !== undefined) {
        this.db.run("INSERT OR REPLACE INTO last_closed_window (slot, placement_id) VALUES (1, ?)",
          [id], ["last_closed_window"]);
      }
    });
    this.decoded.delete(key);
  }
}
