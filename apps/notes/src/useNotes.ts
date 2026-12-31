import { randomUUID } from "node:crypto";
import { useLayoutEffect, useRef, useState } from "react";
import { plural, t } from "@rouge-kit/intl";
import { getDb, useLiveQuery, type LiveDb } from "@rouge-kit/live-query";
import { controller, onClosing, type ClosingReason } from "@rouge-kit/react";

export const EXCERPT_LENGTH = 120;

interface NoteSummary {
  readonly noteId: string;
  readonly document: string;
}

interface Note {
  readonly libraryId: number;
  readonly noteId: string;
  readonly document: string;
  readonly revision: number;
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
  readonly failure: Failure["kind"] | undefined;
  readonly create: () => string | undefined;
  readonly select: (noteId: string) => void;
  readonly change: (document: string) => void;
  readonly retry: () => void;
}

interface QuitQuestion {
  readonly count: number;
  readonly cancel: () => void;
}

function update(db: LiveDb, edit: Note, original: Note) {
  // A replacement can reuse both key and revision. A checkbox can change
  // without changing a single word, so compare the whole editor value.
  return db.run(
    `UPDATE notes SET document = ?, revision = revision + 1
     WHERE library_id = ? AND note_id = ? AND revision = ? AND document = ?
     AND note_id = (SELECT note_id FROM selections WHERE library_id = ?)`,
    [edit.document, edit.libraryId, edit.noteId, original.revision, original.document, edit.libraryId], ["notes"],
  );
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
) {
  const drafts = new Set<Editor>();
  let hasEnded = false;
  let announced: number | undefined = 0;
  let question: QuitQuestion | undefined;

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
        onQuitRequest: ask,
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

export const useNotes = controller(function useNotes(
  libraryId: number, needsFullText = false, report?: ReturnType<typeof trackDrafts>, listen: typeof onClosing = onClosing,
): NotesController {
  const db = getDb();
  // Search needs every line. Otherwise take the full title, then a short
  // excerpt and one lookahead character for a line cut in the middle.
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
  useLayoutEffect(() => {
    pending.current = shown;
    return () => { pending.current = "closed"; };
  }, [shown]);

  // The ref identifies an editor even before its next render. Only the
  // count goes to Kit. The first end handler covers all retained editors.
  useLayoutEffect(() => {
    if (!report) {
      return;
    }
    if (pending.current && pending.current !== "closed") {
      report(pending, "retained");
    }
    const off = listen(reason => { report(pending, reason); });
    return () => {
      off();
      report(pending, "clear");
    };
  }, [listen, report]);

  let recovery = shown;
  let note: Note | undefined = shown?.draft ?? saved;

  const keep = (kind: "save" | "conflict", draft: Note) => {
    if (!note) {
      return;
    }
    recovery = { kind, draft, original: recovery?.original ?? note, db: recovery?.db ?? db };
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
    try {
      remember(noteId);
      setFailure(undefined);
    } catch {
      setFailure({ kind: "select" });
    }
  };

  const save = (edit: Note) => {
    if (!note || pending.current !== recovery) {
      return;
    }
    // A peer can change the selection while a rejected draft is still
    // visible here. Keep edits to that draft, but ignore late ordinary input.
    if (recovery?.kind === "conflict" || selected()?.noteId !== edit.noteId) {
      if (recovery) {
        keep("conflict", edit);
      }
      return;
    }
    // Native Quit can arrive while SQLite holds this thread. Keep the same
    // reservation if the write fails and the edit becomes a draft.
    if (report?.(pending, "saving") === false) {
      return;
    }
    let changes: number;
    try {
      ({ changes } = update(db, edit, recovery?.original ?? note));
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
    pending.current = recovery = undefined;
    note = selected();
    setFailure(undefined);
  };

  const retry = () => {
    if (!shown || pending.current !== shown) {
      return;
    }
    const { kind, draft } = shown;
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
    notes, note, failure: failure?.kind, create, select,
    change: document => {
      if (note) {
        save({ ...note, document });
      }
    },
    retry,
  };
});
