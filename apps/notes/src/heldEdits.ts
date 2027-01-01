// Text that is typed and not yet written (T3099). A keystroke stays here; the database gets it after
// a short pause, and while the typing goes on, at least every two seconds. Every editor of the
// library shows it meanwhile, so the database's text never comes back over it. What must not wait
// (another note, Quit, a window that loses the keyboard) writes it at once with `writeHeld`.
import type { LiveDb } from "@rouge-kit/live-query";

/** The pause after the last key before the text is written, and the longest it waits while keys go
 *  on, which is also the most that a crash can lose. */
const QUIET = 400;
const AT_LATEST = 2000;

export interface Note {
  readonly libraryId: number;
  readonly noteId: string;
  readonly document: string;
  readonly revision: number;
}

export type Refusal = "save" | "conflict";

/** The editor that typed last hears what became of the text. */
export interface Writer {
  readonly written: () => void;
  /** The text was not saved. It stays here, on screen, until the editor shows it as its draft
   *  (`dropHeld`). */
  readonly refused: (kind: Refusal, note: Note, original: Note) => void;
}

export interface HeldEdit {
  /** The row as it was saved when the typing began: the write is made only over that. */
  readonly base: Note;
  /** The note as typed. */
  readonly note: Note;
  readonly writer: Writer;
  /** Its write failed: it is now its writer's draft, and is here only until that is drawn, saved, or
   *  its writer is gone. */
  readonly isRefused?: boolean;
}

interface Held extends HeldEdit {
  readonly since: number;
  readonly timer: ReturnType<typeof setTimeout>;
  readonly row: { saved?: Note };
  isRefused?: boolean;
}

const stores = new WeakMap<LiveDb, Map<number, Held>>();
const rows = new WeakMap<Note, Held["row"]>();
const readers = new Set<() => void>();

function changed() {
  readers.forEach(read => read());
}

export function update(db: LiveDb, edit: Note, original: Note) {
  // A replacement can reuse both key and revision. A checkbox can change
  // without changing a single word, so compare the whole editor value.
  return db.run(
    `UPDATE notes SET document = ?, revision = revision + 1
     WHERE library_id = ? AND note_id = ? AND revision = ? AND document = ?
     AND note_id = (SELECT note_id FROM selections WHERE library_id = ?)`,
    [edit.document, edit.libraryId, edit.noteId, original.revision, original.document, edit.libraryId], ["notes"],
  );
}

export function subscribeHeld(read: () => void) {
  readers.add(read);
  return () => {
    readers.delete(read);
  };
}

export function heldEdit(db: LiveDb, libraryId: number): HeldEdit | undefined {
  return stores.get(db)?.get(libraryId);
}

/** The row that a note, as an editor was shown it while it was held, has become. */
export function writtenAs(note: Note) {
  return rows.get(note)?.saved;
}

/** Writes what is held now: one library's, or every one's. */
export function writeHeld(db: LiveDb, libraryId?: number) {
  const store = stores.get(db);
  if (!store) {
    return;
  }
  for (const id of libraryId === undefined ? [...store.keys()] : [libraryId]) {
    const held = store.get(id);
    if (!held || held.isRefused) {
      continue;
    }
    clearTimeout(held.timer);
    let refusal: Refusal | undefined;
    // Out of the store before the write: its publication draws the saved row.
    store.delete(id);
    try {
      if (!update(db, held.note, held.base).changes) {
        refusal = "conflict";
      }
    } catch {
      refusal = "save";
    }
    if (refusal) {
      held.isRefused = true;
      store.set(id, held);
      held.writer.refused(refusal, held.note, held.base);
    } else {
      held.row.saved = { ...held.note, revision: held.base.revision + 1 };
      held.writer.written();
      changed();
    }
  }
}

export function holdEdit(db: LiveDb, base: Note, note: Note, writer: Writer) {
  let store = stores.get(db);
  if (!store) {
    stores.set(db, store = new Map());
  }
  const before = store.get(note.libraryId);
  clearTimeout(before?.timer);
  // A clock that is not set back or forward, which would change how long the text may wait.
  const since = before?.since ?? performance.now();
  const row = before?.row ?? {};
  rows.set(note, row);
  store.set(note.libraryId, {
    base, note, writer, since, row,
    timer: setTimeout(() => writeHeld(db, note.libraryId), Math.max(0, Math.min(QUIET, since + AT_LATEST - performance.now()))),
  });
  changed();
}

/** Forgets what is held without writing it: the editor has it as its draft. */
export function dropHeld(db: LiveDb, libraryId: number) {
  const store = stores.get(db);
  const held = store?.get(libraryId);
  if (held) {
    clearTimeout(held.timer);
    store?.delete(libraryId);
    changed();
  }
}
