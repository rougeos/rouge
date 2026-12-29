import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import { LiveDb } from "@rouge-kit/live-query";

// The first library has a stable key within this database. Several libraries can
// use the same adapter. An adapter's note IDs need only be unique in its library.
export const LOCAL_LIBRARY = 1;

const MIGRATIONS = [
  `CREATE TABLE libraries (
     library_id INTEGER PRIMARY KEY,
     adapter TEXT NOT NULL
   ) STRICT;
   INSERT INTO libraries VALUES (${LOCAL_LIBRARY}, 'local');

   CREATE TABLE notes (
     id INTEGER PRIMARY KEY,
     library_id INTEGER NOT NULL REFERENCES libraries,
     note_id TEXT NOT NULL,
     title TEXT NOT NULL,
     body TEXT NOT NULL,
     UNIQUE(library_id, note_id)
   ) STRICT;
   CREATE INDEX notes_by_library ON notes(library_id, id DESC);`,

  // A library without a saved selection starts on its newest note.
  `ALTER TABLE notes ADD COLUMN revision INTEGER NOT NULL DEFAULT 0;
   CREATE TABLE selections (
     library_id INTEGER PRIMARY KEY,
     note_id TEXT NOT NULL,
     FOREIGN KEY(library_id, note_id) REFERENCES notes(library_id, note_id)
   ) STRICT;
   INSERT INTO selections
     SELECT library_id, note_id FROM notes WHERE id IN (SELECT max(id) FROM notes GROUP BY library_id);`,
];

export function prepareLibrary(db: LiveDb) {
  db.transaction(() => {
    const version = db.get<{ user_version: number }>("PRAGMA user_version")?.user_version;
    if (version === undefined || version < 0 || version > MIGRATIONS.length) {
      throw new Error("Unsupported Notes database version");
    }
    if (version === 0 && db.get("SELECT 1 FROM sqlite_schema WHERE type = 'table'")) {
      throw new Error("Unrecognized Notes database");
    }
    if (version < MIGRATIONS.length) {
      MIGRATIONS.slice(version).forEach(sql => db.raw.exec(sql));
      db.raw.exec(`PRAGMA user_version = ${MIGRATIONS.length}`);
      if (db.get("PRAGMA foreign_key_check")) {
        throw new Error("Invalid Notes library references");
      }
    }
  });
}

export async function openNotesDb(home: string) {
  const data = join(home, "apps", "com.rougeos.Notes", "data");
  await mkdir(data, { recursive: true, mode: 0o700 });
  const db = await LiveDb.open(join(data, "notes.sqlite"));
  try {
    prepareLibrary(db);
    return db;
  } catch (error) {
    db.raw.close();
    throw error;
  }
}
