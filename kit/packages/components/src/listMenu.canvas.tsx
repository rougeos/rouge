// The menu of a list's rows (T2539), as the table's (tableMenu.canvas.tsx): one to try, over made-up
// names, and two states held still, a press on a row that is not selected and one on a selected row.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { ContextMenu } from "./contextMenu.tsx";
import { List, type ListItem } from "./list.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { Preview } from "./preview.tsx";

//
// Constants.
//

const ITEMS: readonly ListItem[] = [
  { id: "music", title: "Music", icon: folder, iconTone: "accent", isIconFilled: true },
  { id: "projects", title: "Projects", icon: folder, iconTone: "accent", isIconFilled: true },
  { id: "books", title: "Book list.txt", icon: fileText, iconTone: "secondary" },
  { id: "garden", title: "Garden plan.pdf", icon: fileText, iconTone: "secondary" },
  { id: "notes", title: "Notes.txt", icon: fileText, iconTone: "secondary" },
  { id: "shared", title: "Shared by somebody else.txt", icon: fileText, iconTone: "secondary", isDisabled: true },
];

const nameOf = (id: string) => String(ITEMS.find(item => item.id === id)?.title ?? id);

const NOTHING = () => {};

function menuFor(rows: readonly string[]): MenuEntry[] {
  if (rows.length === 0) {
    return [{ value: "new", label: "New Folder" }];
  }
  return [
    { value: "open", label: "Open" },
    { value: "rename", label: "Rename", isDisabled: rows.length > 1 },
    { separator: true },
    { value: "trash", label: rows.length === 1 ? `Move \u201c${nameOf(rows[0]!)}\u201d to Trash` : `Move ${rows.length} Items to Trash` },
  ];
}

//
// Props.
//

interface StillProps {
  readonly caption: string;
  readonly selected: readonly string[];
  readonly rows: readonly string[];
  /** Where the menu is, in the entry. */
  readonly at: [number, number];
  readonly testID: string;
}

//
// Style.
//

const Samples = tiwi(Column)`
  gap-4
  w-[420px]
`;

const Box = tiwi(Column)`
  h-[230px]
`;

const Caption = tiwi.text`
  text-secondary
`;

//
// Component.
//

const MenuSample: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>(["notes"]);
  const [done, setDone] = useState("Press a row with the right button, or press Shift F10.");

  return (
    <Column>
      <Caption testID="list-menu-status">{done}</Caption>
      <Box>
        <ContextMenu
          label="File"
          entries={menuFor}
          shouldFill
          testID="list-menu"
          onAction={(value, rows) => setDone(`${value}: ${rows.map(nameOf).join(", ") || "this folder"}`)}
        >
          <List label="Files" items={ITEMS} selectionMode="multiple"
            selected={selected} onSelectionChange={setSelected} testID={"list-menu-files"} />
        </ContextMenu>
      </Box>
    </Column>
  );
};

const Still: FC<StillProps> = props => {
  const { caption, selected, rows, at, testID } = props;

  return (
    <Column>
      <Caption>{caption}</Caption>
      <Box>
        <ContextMenu label="File" entries={menuFor} defaultAt={at} defaultRows={rows} shouldFill testID={testID} onAction={NOTHING}>
          <List label="Files" items={ITEMS} selectionMode="multiple"
            selected={selected} forceState={["focus"]} testID={`${testID}-files`} />
        </ContextMenu>
      </Box>
    </Column>
  );
};

//
// Entries.
//

export const ListRowMenu = entry("List: a menu for its rows", () => (
  <Samples>
    <MenuSample />
    <Preview>
      <Still caption="On a row that is not selected: the menu is about that row alone" selected={["notes"]} rows={["music"]} at={[180, 354]} testID="list-menu-one" />
      <Still caption="On one of the selected rows: about all of them" selected={["projects", "books", "garden"]} rows={["projects", "books", "garden"]} at={[180, 665]} testID="list-menu-several" />
    </Preview>
  </Samples>
), { group: "Components/List and Table", size: [468, 830], padding: 24 });
