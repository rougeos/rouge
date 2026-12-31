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
const PLACE_VERSION = 4;

function addPlaces(db: LiveDb) {
  db.raw.exec(`
    CREATE TABLE places (
      library_id INTEGER NOT NULL,
      note_id TEXT NOT NULL,
      place TEXT NOT NULL,
      PRIMARY KEY(library_id, note_id),
      FOREIGN KEY(library_id, note_id) REFERENCES notes(library_id, note_id) ON DELETE CASCADE
    ) STRICT;
    PRAGMA user_version = ${PLACE_VERSION};
  `);
}

export function prepareLibrary(db: LiveDb, shapeVersion = 0) {
  return db.transaction(() => {
    const version = db.get<{ user_version: number }>("PRAGMA user_version")?.user_version;
    const id = db.get<{ application_id: number }>("PRAGMA application_id")?.application_id;
    if ((version === DOCUMENT_VERSION || version === PLACE_VERSION) && id === NOTES_ID) {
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
      if (version === PLACE_VERSION) {
        return;
      }
      if (shapeVersion < PLACE_VERSION) {
        return "keep";
      }
      addPlaces(db);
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
    `);
    addPlaces(db);
  });
}

export async function openNotesDb(data = appFolders().data) {
  if (!data) {
    throw new Error("Notes requires its own data folder");
  }
  // Never replace a backup with a refused prototype. Only a recognized
  // document library needs a second open, with Kit's backup before migration.
  let shapeVersion = 0;
  for (;;) {
    const db = await LiveDb.open(join(data, "notes.sqlite"), { newestVersion: PLACE_VERSION, shapeVersion });
    if ("reason" in db) {
      return db;
    }
    try {
      if (prepareLibrary(db, shapeVersion) !== "keep") {
        return db;
      }
    } catch (error) {
      db.raw.close();
      throw error;
    }
    db.raw.close();
    shapeVersion = PLACE_VERSION;
  }
}
