// example:start
import { useState } from "react";
import { Column, List, Sidebar, Text, Toolbar, ToolbarTitle, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { fileText, inbox } from "@rouge-kit/icons";
import { useLiveQuery } from "@rouge-kit/live-query";

interface Note { id: number; title: string; body: string }

const FOLDERS: SidebarSection[] = [{
  id: "folders",
  items: [
    { id: "all", label: "All Notes", icon: inbox },
    { id: "work", label: "Work", icon: fileText },
    { id: "home", label: "Home", icon: fileText },
  ],
}];

export function NotesApp() {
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
      <view className="flex flex-row w-full h-full">
        <view className="w-48 shrink-0">
          <Sidebar label="Folders" sections={FOLDERS} selected={folder} onSelect={setFolder} />
        </view>
        <WindowContent>
          <view className="flex flex-row w-full h-full">
            <view className="w-60 shrink-0 border-r border-line-0">
              <List
                label="Notes"
                items={notes.map((n) => ({ id: String(n.id), title: n.title, subtitle: n.body }))}
                selected={selected}
                onSelectionChange={setSelected}
              />
            </view>
            <Column $gap="2" className="grow p-6">
              <Text $size="lg" $weight="semibold">{note ? note.title : "No Note Selected"}</Text>
              {note ? <Text $tone="secondary" className="whitespace-normal">{note.body}</Text> : null}
            </Column>
          </view>
        </WindowContent>
      </view>
    </WindowFrame>
  );
}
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
