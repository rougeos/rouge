// The notes, newest first, and adding and removing one: the window's controller
// (kit/docs/app-structure.md). It is the only file that names the database; a canvas entry
// replaces it with a fake for the states its fixture cannot reach.
import { getDb, useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";

/** The table the notes are kept in. The app's root makes it in a new database, and the canvas's
 *  fixtures start from it. */
export const NOTES_TABLE = "CREATE TABLE IF NOT EXISTS notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL, created_at INTEGER NOT NULL);";

export interface Note {
  readonly id: number;
  readonly title: string;
}

export interface NotesController {
  readonly notes: readonly Note[];
  readonly add: (title: string) => void;
  readonly remove: (id: number) => void;
}

export const useNotes = controller(function useNotes(): NotesController {
  const notes = useLiveQuery<Note>("SELECT id, title FROM notes ORDER BY created_at DESC, id DESC", [], ["notes"]);
  const add = (title: string) => {
    getDb().run("INSERT INTO notes (title, created_at) VALUES (?, ?)", [title, Date.now()], ["notes"]);
  };
  const remove = (id: number) => {
    getDb().run("DELETE FROM notes WHERE id = ?", [id], ["notes"]);
  };
  return { notes, add, remove };
});
