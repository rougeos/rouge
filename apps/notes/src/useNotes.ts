import { randomUUID } from "node:crypto";
import { useState } from "react";
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

interface NoteSummary {
  readonly noteId: string;
  readonly title: string;
  readonly preview: string;
}

interface Note {
  readonly libraryId: number;
  readonly noteId: string;
  readonly title: string;
  readonly body: string;
  readonly revision: number;
}

type Failure =
  | { readonly kind: "create" | "select" }
  | { readonly kind: "save" | "conflict"; readonly draft: Note };

export interface NotesController {
  readonly notes: readonly NoteSummary[];
  readonly note: Note | undefined;
  readonly failure: Failure["kind"] | undefined;
  readonly create: () => string | undefined;
  readonly select: (noteId: string) => void;
  readonly changeTitle: (title: string) => void;
  readonly changeBody: (body: string) => void;
  readonly retry: () => void;
}

const SELECTED = `SELECT library_id AS libraryId, note_id AS noteId, title, body, revision
  FROM notes JOIN selections USING (library_id, note_id) WHERE library_id = ?`;
const SELECTED_TABLES = ["notes", "selections"];

export const useNotes = controller(function useNotes(libraryId: number, needsFullText = false): NotesController {
  const db = getDb();
  // Only the disposable canvas needs the whole document for each row. The
  // plain library still reads only the first 120 characters of other notes.
  const notes = useLiveQuery<NoteSummary>(
    `SELECT id, note_id AS noteId, title, ${needsFullText ? "body" : "substr(body, 1, 120)"} AS preview
     FROM notes WHERE library_id = ? ORDER BY id DESC`,
    [libraryId], ["notes"],
  );
  const [saved] = useLiveQuery<Note>(SELECTED, [libraryId], SELECTED_TABLES);
  const selected = (): Note | undefined => db.current(db.entry(SELECTED, [libraryId], SELECTED_TABLES))[0];

  // The only text outside the live queries is an edit SQLite refused.
  const [failure, setFailure] = useState<Failure>();
  let draft = failure && "draft" in failure && failure.draft.libraryId === libraryId ? failure.draft : undefined;
  let note: Note | undefined = draft ?? saved;

  const remember = (noteId: string) => {
    db.run(
      `INSERT INTO selections (library_id, note_id) VALUES (?, ?)
       ON CONFLICT(library_id) DO UPDATE SET note_id = excluded.note_id`,
      [libraryId, noteId], ["selections"],
    );
  };

  const insert = (title: string, body: string) => {
    const noteId = randomUUID();
    db.transaction(() => {
      db.run(
        "INSERT INTO notes (library_id, note_id, title, body) VALUES (?, ?, ?, ?)",
        [libraryId, noteId, title, body], ["notes"],
      );
      remember(noteId);
    });
    return noteId;
  };

  const create = () => {
    if (draft) {
      return;
    }
    try {
      const noteId = insert("", "");
      setFailure(undefined);
      return noteId;
    } catch {
      setFailure({ kind: "create" });
    }
  };

  const select = (noteId: string) => {
    if (draft || noteId === saved?.noteId) {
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
    // Input for a field that unmounted during a switch must not reopen it.
    if (selected()?.noteId !== edit.noteId) {
      return;
    }
    let changes: number;
    try {
      ({ changes } = db.run(
        `UPDATE notes SET title = ?, body = ?, revision = revision + 1
         WHERE library_id = ? AND note_id = ? AND revision = ?
         AND note_id = (SELECT note_id FROM selections WHERE library_id = ?)`,
        [edit.title, edit.body, libraryId, edit.noteId, edit.revision, libraryId], ["notes"],
      ));
    } catch {
      draft = note = edit;
      setFailure({ kind: "save", draft });
      return;
    }
    // Several input events can use this render's handlers. Advance their
    // reference to the very same snapshot the next render will read.
    draft = changes ? undefined : edit;
    note = draft ?? selected();
    setFailure(draft ? { kind: "conflict", draft } : undefined);
  };

  const retry = () => {
    if (!draft) {
      return;
    }
    if (failure?.kind === "conflict") {
      try {
        insert(draft.title, draft.body);
        setFailure(undefined);
      } catch {
        // Keep the unsaved text and the option to save it as a copy.
      }
    } else {
      save(draft);
    }
  };

  return {
    notes, note, failure: failure?.kind, create, select,
    changeTitle: title => {
      if (note) {
        save({ ...note, title });
      }
    },
    changeBody: body => {
      if (note) {
        save({ ...note, body });
      }
    },
    retry,
  };
});
