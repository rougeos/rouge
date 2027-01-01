import { join } from "node:path";
import { LiveDb } from "@rouge-kit/live-query";
import { appFolders } from "@rouge-kit/system";

// The first library has a stable key within this database. Several libraries can
// use the same adapter. An adapter's note IDs need only be unique in its library.
export const LOCAL_LIBRARY = 1;

// Versions 1 and 2 of the prototype held separate plain fields. Their text
// cannot tell us whether a list marker is literal. Only initialize an empty
// database and never read those fields as DocumentEditor values.
const NOTES_ID = 0x4e4f5445; // NOTE
const DOCUMENT_VERSION = 3;

export function prepareLibrary(db: LiveDb) {
  db.transaction(() => {
    const version = db.get<{ user_version: number }>("PRAGMA user_version")?.user_version;
    const id = db.get<{ application_id: number }>("PRAGMA application_id")?.application_id;
    if (version === DOCUMENT_VERSION && id === NOTES_ID) {
      // Refuse an incomplete library at open, before mounting the editor.
      const local = db.get(
        `SELECT 1 FROM libraries l
         LEFT JOIN selections s USING (library_id)
         LEFT JOIN notes n USING (library_id, note_id)
         WHERE l.library_id = ? AND l.adapter = 'local'
         AND (s.note_id IS NULL OR (n.id IS NOT NULL AND n.document IS NOT NULL AND n.revision >= 0))`,
        [LOCAL_LIBRARY],
      );
      if (!local) {
        throw new Error("Missing local Notes library");
      }
      return;
    }
    if (version !== 0 || id !== 0 || db.get("SELECT 1 FROM sqlite_schema")) {
      throw new Error("Unsupported Notes database");
    }

    db.raw.exec(`
      CREATE TABLE libraries (
        library_id INTEGER PRIMARY KEY,
        adapter TEXT NOT NULL
      ) STRICT;
      INSERT INTO libraries VALUES (${LOCAL_LIBRARY}, 'local');

      CREATE TABLE notes (
        id INTEGER PRIMARY KEY,
        library_id INTEGER NOT NULL REFERENCES libraries,
        note_id TEXT NOT NULL,
        document TEXT NOT NULL,
        revision INTEGER NOT NULL DEFAULT 0,
        UNIQUE(library_id, note_id)
      ) STRICT;
      CREATE INDEX notes_by_library ON notes(library_id, id DESC);

      CREATE TABLE selections (
        library_id INTEGER PRIMARY KEY,
        note_id TEXT NOT NULL,
        FOREIGN KEY(library_id, note_id) REFERENCES notes(library_id, note_id)
      ) STRICT;

      PRAGMA application_id = ${NOTES_ID};
      PRAGMA user_version = ${DOCUMENT_VERSION};
    `);
  });

  // Earlier readers ignore this table. Keep the document format at 3
  // and let the library open even if there is no room for positions.
  try {
    db.transaction(() => {
      db.raw.exec(`
        CREATE TABLE IF NOT EXISTS places (
          library_id INTEGER NOT NULL,
          note_id TEXT NOT NULL,
          place TEXT NOT NULL,
          PRIMARY KEY(library_id, note_id),
          FOREIGN KEY(library_id, note_id) REFERENCES notes(library_id, note_id) ON DELETE CASCADE
        ) STRICT;
      `);
    });
  } catch {
    // An absent table just means opening notes at their start.
  }
}

export async function openNotesDb(data = appFolders().data) {
  if (!data) {
    throw new Error("Notes requires its own data folder");
  }
  // There is no migration from a prototype. Don't replace an earlier
  // backup with a library we will refuse.
  const db = await LiveDb.open(join(data, "notes.sqlite"), { newestVersion: DOCUMENT_VERSION, shapeVersion: 0 });
  if ("reason" in db) {
    return db;
  }
  try {
    prepareLibrary(db);
    return db;
  } catch (error) {
    db.raw.close();
    throw error;
  }
}
