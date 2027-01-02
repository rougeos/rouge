import { randomUUID } from "node:crypto";
import { useContext, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import type { DocumentPlace } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { getDb, useLiveQuery, type LiveDb } from "@rouge-kit/live-query";
import {
  addWindowSignalListener, controller, onClosing, quit as quitApp, SurfaceContext, type ClosingReason,
} from "@rouge-kit/react";
import {
  dropHeld, heldEdit, holdEdit, subscribeHeld, update, writeHeld, writtenAs, type Note, type Writer,
} from "./heldEdits.ts";

export const EXCERPT_LENGTH = 120;

interface NoteSummary {
  readonly noteId: string;
  readonly document: string;
}

interface RejectedEdit {
  readonly kind: "save" | "conflict";
  readonly draft: Note;
  readonly original: Note;
  readonly db: LiveDb;
}

type Failure = { readonly kind: "create" | "select" } | RejectedEdit;
type Editor = { readonly current: Failure | "closed" | undefined };

export interface NotesController {
  readonly notes: readonly NoteSummary[];
  readonly note: Note | undefined;
  readonly place: DocumentPlace | undefined;
  readonly failure: Failure["kind"] | undefined;
  readonly create: () => string | undefined;
  readonly select: (noteId: string) => void;
  readonly change: (document: string) => void;
  readonly keepPlace: (place: DocumentPlace) => void;
  /** Writes what is typed and waits to be written. */
  readonly flush: () => void;
  readonly retry: () => void;
}

interface QuitQuestion {
  readonly count: number;
  readonly cancel: () => void;
}

function isOffset(value: number) {
  return Number.isSafeInteger(value) && value >= 0;
}

function isPlace(value: DocumentPlace) {
  const selection = value?.selection;
  const top = value?.top;
  return isOffset(selection?.start) && isOffset(selection.end) && selection.start <= selection.end
    && (top === undefined || (isOffset(top?.at) && typeof top.into === "number" && Number.isFinite(Math.fround(top.into))));
}

function saveAtEnd(editors: Set<Editor>) {
  const unique = new Map<string, RejectedEdit | undefined>();
  for (const { current } of editors) {
    if (!current || current === "closed" || !("draft" in current)) {
      continue;
    }
    const key = `${current.draft.libraryId}:${current.draft.noteId}`;
    // Even a known conflict rules out picking a winner for the same note.
    unique.set(key, unique.has(key) ? undefined : current);
  }
  for (const edit of unique.values()) {
    if (edit?.kind !== "save") {
      continue;
    }
    try {
      if (edit.db !== getDb() || edit.db.get<{ timeout: number }>("PRAGMA busy_timeout")?.timeout !== 0) {
        continue;
      }
      update(edit.db, edit.draft, edit.original);
    } catch {
      // A closed or still unwritable library gets no retry. Continue with the others.
    }
  }
}

// One per app, shared by its editors. Only callers that can present the
// question supply Kit's setUnfinishedWork.
export function trackDrafts(
  setUnfinishedWork: (work: { readonly summary: string; readonly onQuitRequest: () => void } | undefined) => boolean,
  setQuestion: (question: QuitQuestion | undefined) => void,
  quit: () => void = quitApp,
) {
  const drafts = new Set<Editor>();
  let hasEnded = false;
  let announced: number | undefined = 0;
  let question: QuitQuestion | undefined;

  // Text that only waits to be written is no question: it is written, and the app
  // ends. One whose write fails is a draft, and that is asked about.
  function request() {
    if (hasEnded) {
      return;
    }
    const count = drafts.size;
    writeHeld(getDb());
    if (count && !drafts.size) {
      return quit();
    }
    ask();
  }

  function ask() {
    if (hasEnded) {
      return;
    }
    const count = drafts.size;
    // A host that missed the clear can still ask about completed work.
    if (!count) {
      return announce();
    }
    if (question?.count === count) {
      return;
    }
    const next = {
      count,
      cancel() {
        if (question !== next) {
          return;
        }
        question = undefined;
        setQuestion(undefined);
      },
    };
    question = next;
    setQuestion(next);
  }

  function announce(isSaving = false) {
    const count = drafts.size;
    // Quit may have been accepted since a previous save with the same count.
    if (!isSaving && count === announced) {
      return;
    }
    try {
      const allowed = setUnfinishedWork(count ? {
        summary: t.string`${plural(count, { one: "# unsaved draft", other: "# unsaved drafts" })}`,
        onQuitRequest: request,
      } : undefined);
      if (allowed === false) {
        return false;
      }
      announced = count;
    } catch {
      // An exception leaves the answer unknown. Still try to save the edit
      // and report the result again, even if the count did not change.
      announced = undefined;
    }
  }

  return (editor: Editor, state: "saving" | "retained" | "clear" | ClosingReason) => {
    if (hasEnded) {
      return false;
    }
    if (state === "closed" || state === "quit" || state === "ended") {
      // Teardown must not announce the remaining editors as new work.
      hasEnded = true;
      if (state === "ended") {
        saveAtEnd(drafts);
      }
      drafts.clear();
      return;
    }
    const hadDraft = drafts.has(editor);
    if (state === "clear") {
      drafts.delete(editor);
    } else {
      drafts.add(editor);
    }
    const result = announce(state === "saving");
    if (state === "saving") {
      if (result === false && !hadDraft) {
        drafts.delete(editor);
      }
      return result;
    }
    if (question) {
      if (drafts.size) {
        ask();
      } else {
        question.cancel();
      }
    }
  };
}

const SELECTED = `SELECT library_id AS libraryId, note_id AS noteId, document, revision
  FROM notes JOIN selections USING (library_id, note_id) WHERE library_id = ?`;
const SELECTED_TABLES = ["notes", "selections"];

/** What the list reads of a note: its title line, then a short excerpt and one
 *  lookahead character for a line cut in the middle. SQLite counts code points. */
export function excerptOf(document: string) {
  const end = document.indexOf("\n");
  if (end < 0) {
    return document;
  }
  const rest = document.slice(end + 1, end + 1 + 2 * (EXCERPT_LENGTH + 1));
  return document.slice(0, end + 1) + Array.from(rest).slice(0, EXCERPT_LENGTH + 1).join("");
}

export const useNotes = controller(function useNotes(
  libraryId: number, needsFullText = false, report?: ReturnType<typeof trackDrafts>, listen: typeof onClosing = onClosing,
  hearWindow: typeof addWindowSignalListener = addWindowSignalListener,
): NotesController {
  const db = getDb();
  // Search needs every line. Otherwise take the excerpt (`excerptOf`).
  const excerpt = `CASE WHEN instr(document, char(10)) = 0 THEN document
    ELSE substr(document, 1, instr(document, char(10)) + ${EXCERPT_LENGTH + 1}) END`;
  const notes = useLiveQuery<NoteSummary>(
    `SELECT id, note_id AS noteId, ${needsFullText ? "document" : excerpt} AS document
     FROM notes WHERE library_id = ? ORDER BY id DESC`,
    [libraryId], ["notes"],
  );
  const [saved] = useLiveQuery<Note>(SELECTED, [libraryId], SELECTED_TABLES);
  const selected = (): Note | undefined => db.current(db.entry(SELECTED, [libraryId], SELECTED_TABLES))[0];

  // Only a rejected edit needs its original text and the draft.
  const [failure, setFailure] = useState<Failure>();
  // Recovery belongs to the draft the action was shown for. A retained
  // callback must not copy it twice or clear a more recent edit.
  const shown = failure && "draft" in failure && failure.draft.libraryId === libraryId ? failure : undefined;
  const pending = useRef<Failure | "closed" | undefined>(shown);
  // A refused write's draft, until it is drawn: keys that come first belong to it.
  const late = useRef<RejectedEdit>(undefined);
  // First, so that its cleanup still finds the editor open.
  useLayoutEffect(() => () => {
    writeHeld(db, libraryId);
    // A refused write's text must not stay over the library once its editor is gone.
    if (heldEdit(db, libraryId)?.writer === writer) {
      dropHeld(db, libraryId);
    }
  }, []);
  useLayoutEffect(() => {
    pending.current = shown;
    late.current = undefined;
    if (shown && heldEdit(db, libraryId)?.writer === writer) {
      dropHeld(db, libraryId);
    }
    return () => { pending.current = "closed"; };
  }, [shown]);

  // The ref identifies an editor even before its next render. Only the
  // count goes to Kit. The first end handler covers all retained editors.
  useLayoutEffect(() => {
    if (pending.current && pending.current !== "closed") {
      report?.(pending, "retained");
    }
    const off = listen(reason => {
      writeHeld(db);
      report?.(pending, reason);
    });
    return () => {
      off();
      report?.(pending, "clear");
    };
  }, [listen, report]);

  // A window that loses the keyboard (another one, a minimize) writes at once.
  const surface = useContext(SurfaceContext);
  useLayoutEffect(() => {
    if (surface) {
      return hearWindow(({ kind }) => {
        if (kind === "blur") {
          writeHeld(db);
        }
      }, surface);
    }
  }, [surface, hearWindow]);

  // How this editor hears of the text it typed last. One object for its life.
  const [writer] = useState<Writer>(() => ({
    written: () => {
      report?.(pending, "clear");
    },
    refused: (kind, draft, original) => {
      if (pending.current === "closed") {
        return;
      }
      const edit = { kind, draft, original, db };
      pending.current = late.current = edit;
      report?.(pending, "retained");
      setFailure(edit);
    },
  }));
  const typed = useSyncExternalStore(subscribeHeld, () => heldEdit(db, libraryId)?.note);

  let recovery = shown;
  let note: Note | undefined = shown?.draft ?? typed ?? saved;

  // The editor reads its place only when it opens. A move in another
  // window should neither move this editor nor refresh its document.
  const noteId = note?.noteId;
  const place = useMemo(() => {
    if (noteId === undefined) {
      return;
    }
    try {
      const row = db.get<{ place: string }>(
        "SELECT place FROM places WHERE library_id = ? AND note_id = ?", [libraryId, noteId],
      );
      if (!row) {
        return;
      }
      const value: DocumentPlace = JSON.parse(row.place);
      return isPlace(value) ? value : undefined;
    } catch {
      // An unreadable place still opens the note at its start.
    }
  }, [db, libraryId, noteId]);

  const keepPlace = (to: DocumentPlace) => {
    // The last move can arrive as the editor goes away, after selection
    // changed. Use its own key and write only if the note still exists.
    if (noteId === undefined || db !== getDb() || !isPlace(to)) {
      return;
    }
    try {
      db.run(
        `INSERT INTO places (library_id, note_id, place)
         SELECT library_id, note_id, ? FROM notes WHERE library_id = ? AND note_id = ?
         ON CONFLICT(library_id, note_id) DO UPDATE SET place = excluded.place`,
        [JSON.stringify(to), libraryId, noteId], ["places"],
      );
    } catch {
      // Losing a move leaves the text, including any draft and Retry, alone.
    }
  };

  const keep = (kind: "save" | "conflict", draft: Note, original = note) => {
    if (!original) {
      return;
    }
    recovery = { kind, draft, original: recovery?.original ?? original, db: recovery?.db ?? db };
    note = draft;
    pending.current = recovery;
    report?.(pending, "retained");
    setFailure(recovery);
  };

  const remember = (noteId: string) => {
    db.run(
      `INSERT INTO selections (library_id, note_id) VALUES (?, ?)
       ON CONFLICT(library_id) DO UPDATE SET note_id = excluded.note_id`,
      [libraryId, noteId], ["selections"],
    );
  };

  const insert = (document: string) => {
    const noteId = randomUUID();
    db.transaction(() => {
      db.run(
        "INSERT INTO notes (library_id, note_id, document) VALUES (?, ?, ?)",
        [libraryId, noteId, document], ["notes"],
      );
      remember(noteId);
    });
    return noteId;
  };

  const create = () => {
    if (recovery || pending.current) {
      return;
    }
    writeHeld(db);
    // The text that could not be saved stays in front.
    if (pending.current) {
      return;
    }
    try {
      const noteId = insert("");
      setFailure(undefined);
      return noteId;
    } catch {
      setFailure({ kind: "create" });
    }
  };

  const select = (noteId: string) => {
    if (recovery || pending.current || noteId === saved?.noteId) {
      return;
    }
    writeHeld(db);
    if (pending.current) {
      return;
    }
    try {
      remember(noteId);
      setFailure(undefined);
    } catch {
      setFailure({ kind: "select" });
    }
  };

  // A keystroke of an editor with nothing refused: held, not written.
  const hold = (edit: Note) => {
    if (!note) {
      return;
    }
    const now = heldEdit(db, libraryId);
    const held = now && !now.isRefused && now.note.noteId === edit.noteId ? now : undefined;
    const row = selected();
    // Ignore late ordinary input after another note was chosen.
    if (!held && row?.noteId !== edit.noteId) {
      return;
    }
    // Native Quit can arrive at any time: the text counts as work from here on.
    if (held?.writer !== writer && report?.(pending, "saving") === false) {
      return;
    }
    const base = held?.base ?? writtenAs(note) ?? note;
    // Changed or taken away meanwhile: nothing is written over it.
    if (row?.noteId !== edit.noteId || row.revision !== base.revision || row.document !== base.document) {
      if (held) {
        dropHeld(db, libraryId);
      }
      keep("conflict", edit, base);
    } else {
      holdEdit(db, base, edit, writer);
      // Several keys can use this render's handlers: the next one goes on from here.
      note = edit;
    }
    if (held && held.writer !== writer) {
      held.writer.written();
    }
  };

  // A draft is written at once, as each key comes.
  const save = (edit: Note) => {
    if (late.current && late.current === pending.current) {
      recovery = late.current;
      note = recovery.draft;
    }
    if (!note || pending.current !== recovery) {
      return;
    }
    if (!recovery) {
      return hold(edit);
    }
    // Another editor's text goes first.
    writeHeld(db, libraryId);
    // A peer can change the selection while a rejected draft is still
    // visible here. Keep edits to that draft.
    if (recovery.kind === "conflict" || selected()?.noteId !== edit.noteId) {
      return keep("conflict", edit);
    }
    // Native Quit can arrive while SQLite holds this thread. Keep the same
    // reservation if the write fails and the edit becomes a draft.
    if (report?.(pending, "saving") === false) {
      return;
    }
    let changes: number;
    try {
      ({ changes } = update(db, edit, recovery.original));
    } catch {
      keep("save", edit);
      return;
    }
    // Several input events can use this render's handlers. Advance their
    // reference to the very same snapshot the next render will read.
    if (!changes) {
      return keep("conflict", edit);
    }
    report?.(pending, "clear");
    pending.current = late.current = recovery = undefined;
    // A refused write that was never drawn is still held: it would stay over every note.
    if (heldEdit(db, libraryId)?.isRefused) {
      dropHeld(db, libraryId);
    }
    note = selected();
    setFailure(undefined);
  };

  const retry = () => {
    if (!shown || pending.current !== shown) {
      return;
    }
    const { kind, draft } = shown;
    writeHeld(db, libraryId);
    if (kind === "conflict") {
      if (report?.(pending, "saving") === false) {
        return;
      }
      pending.current = undefined;
      try {
        insert(draft.document);
      } catch {
        pending.current = shown;
        report?.(pending, "retained");
        return;
      }
      report?.(pending, "clear");
      setFailure(undefined);
    } else {
      save(draft);
    }
  };

  return {
    notes, note, place, failure: failure?.kind, create, select,
    change: document => {
      if (note) {
        save({ ...note, document });
      }
    },
    keepPlace, retry,
    flush: () => writeHeld(db, libraryId),
  };
});
