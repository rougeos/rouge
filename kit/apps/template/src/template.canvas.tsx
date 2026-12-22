// The app on the canvas, in its own subgroup of Apps (kit/apps/canvas/README.md): the window over
// a fixture database (the real controller), the same with no notes, and with two hundred notes
// from a fake of the controller (kit/docs/app-structure.md, "How fakes are supplied"). The notes
// are made up.
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { Template } from "./template.tsx";
import { NOTES_TABLE, useNotes } from "./useNotes.ts";

//
// Constants.
//

const GROUP = "Apps/Template";
const SETTINGS = { group: GROUP, size: [528, 608], padding: 24, background: "sunken" } as const;

const FIXTURE = `${NOTES_TABLE}
  INSERT INTO notes (title, created_at) VALUES ('Ideas for the trip', 1), ('Call the plumber', 2), ('Buy bread', 3);`;

// More notes than a fixture is worth writing by hand: the list scrolls.
const MANY: readonly Fake[] = [
  fake(useNotes, () => ({
    notes: Array.from({ length: 200 }, (_, i) => ({ id: 200 - i, title: `Note ${200 - i}` })),
    add: () => {},
    remove: () => {},
  })),
];

//
// Entries.
//

export const Filled = entry("Notes", () => <Template testID="template" />, { ...SETTINGS, db: FIXTURE });

export const Empty = entry("No notes", () => <Template testID="template-empty" />, { ...SETTINGS, db: NOTES_TABLE });

export const Many = entry("Two hundred notes", () => (
  <Fakes fakes={MANY}>
    <Template testID="template-many" />
  </Fakes>
), SETTINGS);
