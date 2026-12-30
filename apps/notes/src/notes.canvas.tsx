import { useLayoutEffect, useRef } from "react";
import { entry } from "@rouge-kit/canvas";
import { getDb, type LiveDb } from "@rouge-kit/live-query";
import { fake, Fakes, realOf, type Fake } from "@rouge-kit/react";
import { LOCAL_LIBRARY, prepareLibrary } from "./library.ts";
import { Notes } from "./notes.tsx";
import { useNotes } from "./useNotes.ts";

//
// Constants.
//

const SMALL = { width: 600, height: 390 } as const;
const SETTINGS = { group: "Apps/Notes", size: [908, 598], padding: 24, background: "sunken" } as const;
const COMPACT = { ...SETTINGS, size: [SMALL.width + 48, SMALL.height + 48] } as const;

// Every visit gets a fresh canvas database. Only these generated rows use the
// body as a DocumentEditor value. The separate plain title stays empty.
const EXAMPLES: readonly [string, string][] = [
  ["book", "Reading list\nFind a guide to the night sky and a history of local trails."],
  ["kitchen", "Lemon dressing\nOne lemon, olive oil, a spoonful of mustard.\nShake in a jar and add salt to taste."],
  ["window", "Window garden\nPlant basil and chives in the blue pots.\nLeave enough room for the mint."],
  ["train", `Saturday by the sea
Take the early train to the coast.

Walk from the station to the lighthouse before lunch. At low tide, follow the beach back to the pier.

Bring
- [x] A tide chart
- [ ] Two sandwiches
- [ ] A sketchbook and pencil

Last train home at 18:40.`],
  ["workshop", `Repair café
Sunday at the community hall

Bring the small toolbox and the blue tin of spare buttons. Leave the first table clear for visitors and put the kettle by the window.

09:00   Set up the room
- Open the curtains
- Put a chair on each side of every table
- Sort the spare parts into trays
- Leave space for bikes at the back

10:00   Doors open
Hand everyone a card with a number on it. Ask about the story behind each object and write it on the back.

On the mending table
- Needles and thread
- Iron-on patches
- Soft measuring tape
- Fabric scissors

On the bicycle stand
- Two spare tubes
- A tin of patches
- A floor pump

13:00   Lunch in the garden
Bring a loaf of bread and a pot of soup. The bowls are on the shelf above the sink.

15:30   Before closing
Match each object with its card. Photograph the repairs for the next poster and return the extra chairs.

Remember to water the fern on the windowsill.`],
  ["roll", "Film to develop\nTwo rolls from the winter walk and one from the market."],
];

const library = (selected: string) => (db: LiveDb) => {
  prepareLibrary(db);
  EXAMPLES.forEach(([id, value]) => {
    db.run("INSERT INTO notes (library_id, note_id, title, body) VALUES (?, ?, ?, ?)",
      [LOCAL_LIBRARY, id, "", value], ["notes"]);
  });
  db.run("INSERT INTO selections VALUES (?, ?)", [LOCAL_LIBRARY, selected], ["selections"]);
};

// Refuse one update in the disposable canvas database. The app keeps the
// draft and handles Retry with the same controller as a real write failure.
const UNSAVED: readonly Fake[] = [
  fake(useNotes, (libraryId, needsFullText) => {
    const db = getDb();
    const state = realOf(useNotes)(libraryId, needsFullText);
    const attempted = useRef(false);
    useLayoutEffect(() => {
      if (attempted.current || !state.note) {
        return;
      }
      attempted.current = true;
      db.raw.exec("CREATE TEMP TRIGGER refuse_edit BEFORE UPDATE ON notes BEGIN SELECT RAISE(ABORT, 'Sample refusal'); END");
      try {
        state.changeBody(state.note.body.replace("\n", "\nCheck the bus times before leaving.\n\n"));
      } finally {
        db.raw.exec("DROP TRIGGER refuse_edit");
      }
    }, [db, state]);
    return state;
  }),
];

//
// Entries.
//

export const Library = entry("Local library", () => <Notes isDocumentPreview testID="notes" />, {
  ...SETTINGS, db: library("train"),
});

export const Empty = entry("Empty library", () => <Notes isDocumentPreview testID="notes-empty" />, {
  ...SETTINGS, db: prepareLibrary,
});

export const Compact = entry("Local library at minimum size", () => (
  <Notes isDocumentPreview width={SMALL.width} height={SMALL.height} testID="notes-small" />
), { ...COMPACT, db: Library.db });

export const CompactEmpty = entry("Empty library at minimum size", () => (
  <Notes isDocumentPreview width={SMALL.width} height={SMALL.height} testID="notes-small-empty" />
), { ...COMPACT, db: prepareLibrary });

export const Unsaved = entry("Unsaved changes", () => (
  <Fakes fakes={UNSAVED}>
    <Notes isDocumentPreview testID="notes-unsaved" />
  </Fakes>
), { ...SETTINGS, db: Library.db });

export const CompactUnsaved = entry("Unsaved changes at minimum size", () => (
  <Fakes fakes={UNSAVED}>
    <Notes isDocumentPreview width={SMALL.width} height={SMALL.height} testID="notes-small-unsaved" />
  </Fakes>
), { ...COMPACT, db: Library.db });

export const Long = entry("Long note", () => <Notes isDocumentPreview testID="notes-long" />, {
  ...SETTINGS, db: library("workshop"),
});

export const CompactLong = entry("Long note at minimum size", () => (
  <Notes isDocumentPreview width={SMALL.width} height={SMALL.height} testID="notes-small-long" />
), { ...COMPACT, db: Long.db });
