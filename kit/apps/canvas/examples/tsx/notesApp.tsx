// example:start
import { useState, type FC } from "react";
import { Column, List, Row, Sidebar, Toolbar, ToolbarTitle, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { fileText, inbox } from "@rouge-kit/icons";
import { useLiveQuery } from "@rouge-kit/live-query";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Note {
  readonly id: number;
  readonly title: string;
  readonly body: string;
}

//
// Constants.
//

const FOLDERS: SidebarSection[] = [{
  id: "folders",
  items: [
    { id: "all", label: "All Notes", icon: inbox },
    { id: "work", label: "Work", icon: fileText },
    { id: "home", label: "Home", icon: fileText },
  ],
}];

//
// Style.
//

const Split = tiwi(Row)`
  items-stretch
  w-full
  h-full
`;

const FolderPane = tiwi.view`
  w-48
  shrink-0
`;

const ListPane = tiwi.view`
  w-60
  shrink-0
  border-r
  border-line-0
`;

const Detail = tiwi(Column)`
  grow
  gap-2
  p-6
`;

const NoteTitle = tiwi.text`
  text-lg
  font-semibold
  text-primary
`;

const NoteBody = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const NotesApp: FC = () => {
  const [folder, setFolder] = useState("all");
  const [selected, setSelected] = useState<string[]>([]);
  const notes = useLiveQuery<Note>(
    "SELECT id, title, body FROM notes WHERE ? = 'all' OR folder = ? ORDER BY title",
    [folder, folder],
    ["notes"],
  );
  const note = notes.find((n) => String(n.id) === selected[0]);

  return (
    <WindowFrame title="Notes" width={760} height={420} layout="unified" toolbar={<Toolbar><ToolbarTitle title="Notes" /></Toolbar>}>
      <Split>
        <FolderPane>
          <Sidebar label="Folders" sections={FOLDERS} selected={folder} onSelect={setFolder} />
        </FolderPane>
        <WindowContent>
          <Split>
            <ListPane>
              <List
                label="Notes"
                items={notes.map((n) => ({ id: String(n.id), title: n.title, subtitle: n.body }))}
                selected={selected}
                onSelectionChange={setSelected}
              />
            </ListPane>
            <Detail>
              <NoteTitle>{note ? note.title : "No Note Selected"}</NoteTitle>
              {note ? <NoteBody>{note.body}</NoteBody> : undefined}
            </Detail>
          </Split>
        </WindowContent>
      </Split>
    </WindowFrame>
  );
};
// example:end

/** The canvas's fixture database for this example (the `db` setting of its entry). */
export const NOTES_FIXTURE = `
  CREATE TABLE notes (id INTEGER PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL, folder TEXT NOT NULL);
  INSERT INTO notes (title, body, folder) VALUES
    ('Groceries', 'Eggs, flour, two lemons and the good olive oil.', 'home'),
    ('Quarterly plan', 'Ship the code view; review the developer experience notes.', 'work'),
    ('Book club', 'Chapter 7 by Thursday. Bring the questions.', 'home'),
    ('Standup', 'Blocked on the clipboard service; asked the platform team.', 'work');
`;
