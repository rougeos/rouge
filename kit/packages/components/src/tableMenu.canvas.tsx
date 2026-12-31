// The menu of a table's rows (T1670): the interaction to try, over made-up names, and its two states
// held still, a press on a row that is not selected and one on a selected row.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { ContextMenu } from "./contextMenu.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { Preview } from "./preview.tsx";
import { Table, type TableColumn } from "./table.tsx";

//
// Constants.
//

interface Item {
  readonly id: string;
  readonly name: string;
  readonly kind: "Folder" | "Text" | "PDF";
}

const ITEMS: readonly Item[] = [
  { id: "music", name: "Music", kind: "Folder" },
  { id: "projects", name: "Projects", kind: "Folder" },
  { id: "books", name: "Book list.txt", kind: "Text" },
  { id: "garden", name: "Garden plan.pdf", kind: "PDF" },
  { id: "notes", name: "Notes.txt", kind: "Text" },
  { id: "shared", name: "Shared by somebody else.txt", kind: "Text" },
];

const COLUMNS: readonly TableColumn<Item>[] = [
  {
    id: "name", title: "Name", value: item => item.name, isIconFilled: true,
    icon: item => (item.kind === "Folder" ? folder : fileText),
    iconTone: item => (item.kind === "Folder" ? "accent" : "secondary"),
  },
  { id: "kind", title: "Kind", value: item => item.kind, width: 90 },
];

const NOTHING = () => {};

const rowKey = (item: Item) => item.id;
const isShared = (item: Item) => item.id === "shared";
const nameOf = (id: string) => ITEMS.find(item => item.id === id)?.name ?? id;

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
      <Caption testID="row-menu-status">{done}</Caption>
      <Box>
        <ContextMenu
          label="File"
          entries={menuFor}
          shouldFill
          testID="row-menu"
          onAction={(value, rows) => setDone(`${value}: ${rows.map(nameOf).join(", ") || "this folder"}`)}
        >
          <Table label="Files" rows={ITEMS} rowKey={rowKey} columns={COLUMNS} isFramed isDisabled={isShared}
            selected={selected} testID="row-menu-files" onSelectionChange={setSelected} />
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
          <Table label="Files" rows={ITEMS} rowKey={rowKey} columns={COLUMNS} isFramed isDisabled={isShared}
            selected={selected} forceState={["focus"]} testID={`${testID}-files`} />
        </ContextMenu>
      </Box>
    </Column>
  );
};

//
// Entries.
//

export const TableRowMenu = entry("Table: a menu for its rows", () => (
  <Samples>
    <MenuSample />
    <Preview>
      <Still caption="On a row that is not selected: the menu is about that row alone" selected={["notes"]} rows={["music"]} at={[180, 354]} testID="row-menu-one" />
      <Still caption="On one of the selected rows: about all of them" selected={["projects", "books", "garden"]} rows={["projects", "books", "garden"]} at={[180, 665]} testID="row-menu-several" />
    </Preview>
  </Samples>
), { group: "Components/List and Table", size: [468, 830], padding: 24 });
