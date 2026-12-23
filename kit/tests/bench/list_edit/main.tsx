// The fixture for one edit in a long list (tests/bench/list_edit.py, T926): notes in SQLite, read
// whole by a live query and given to a List as an app does it, an item made for each at every render.
// Pressing `edit` renames one note that is in view. `edited` shows its title beside the list, from
// the same query, so the frame that shows it is the one that shows the row's.
import { useMemo, type FC } from "react";
import { List } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { getDb, LiveDb, setDb, useLiveQuery } from "@rouge-kit/live-query";
import { render } from "@rouge-kit/react";
import { openSqliteSync } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Note {
  readonly id: number;
  readonly title: string;
  readonly preview: string;
}

//
// Constants.
//

const COUNT = Number(process.env.LIST_EDIT_NOTES ?? 3000);
const EDITED = COUNT - 3;
const BODY = "The footpath reaches the river just before the old bridge. We stopped for hot tea and a sketch. ".repeat(6);

const db = new LiveDb(openSqliteSync(":memory:"));
db.raw.exec("CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL)");
db.transaction(() => {
  for (let i = 1; i <= COUNT; i++) {
    // Every tenth has no title, and its row shows a localized one.
    db.raw.run("INSERT INTO notes (id, title, body) VALUES (?, ?, ?)", [i, i % 10 ? `River walk ${i}` : "", BODY + i]);
  }
});
setDb(db);

let edits = 0;

const edit = () => {
  edits += 1;
  getDb().run("UPDATE notes SET title = ? WHERE id = ?", [`Edit ${edits}.`, EDITED], ["notes"]);
};

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  w-full
  h-full
  bg-white
`;

const Button = tiwi.view`
  h-7
  px-3
  rounded
  bg-gray-200
  items-center
  justify-center
`;

const Label = tiwi.text`
  text-xs
  text-gray-900
`;

//
// Component.
//

const App: FC = () => {
  const notes = useLiveQuery<Note>("SELECT id, title, substr(body, 1, 120) AS preview FROM notes ORDER BY id DESC", [], ["notes"]);
  const items = useMemo(() => notes.map(n => ({ id: String(n.id), title: n.title || t`Untitled`, subtitle: n.preview })), [notes]);
  const edited = notes[COUNT - EDITED]!.title;
  return (
    <Page>
      <Button testID="edit" role="button" aria-label="Edit" onPress={edit}><Label>Edit</Label></Button>
      <Label testID="edited" aria-label={edited}>{edited}</Label>
      <List label="Notes" testID="notes" items={items} rowHeight={46} />
    </Page>
  );
};

render(<App />);
