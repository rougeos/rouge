// The menu of a grid of icons's items (T2539), as the table's (tableMenu.canvas.tsx): one to try, over made-up
// names, and two states held still, a press on an item that is not selected and one on a selected item.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { ContextMenu } from "./contextMenu.tsx";
import { IconGrid } from "./iconGrid.tsx";
import type { MenuEntry } from "./menu-entry.ts";
import { Preview } from "./preview.tsx";

//
// Constants.
//

interface Item {
  readonly id: string;
  readonly name: string;
  readonly isFolder: boolean;
}

const ITEMS: readonly Item[] = [
  { id: "music", name: "Music", isFolder: true },
  { id: "projects", name: "Projects", isFolder: true },
  { id: "books", name: "Book list.txt", isFolder: false },
  { id: "garden", name: "Garden plan.pdf", isFolder: false },
  { id: "notes", name: "Notes.txt", isFolder: false },
  { id: "shared", name: "Shared by somebody else.txt", isFolder: false },
];

const keyOf = (item: Item) => item.id;
const titleOf = (item: Item) => item.name;
const iconOf = (item: Item) => (item.isFolder ? folder : fileText);
const toneOf = (item: Item) => (item.isFolder ? "accent" : "secondary");
const isShared = (item: Item) => item.id === "shared";
const nameOf = (id: string) => ITEMS.find(item => item.id === id)?.name ?? id;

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
  h-[260px]
`;

const Caption = tiwi.text`
  text-secondary
`;

//
// Component.
//

const MenuSample: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>(["notes"]);
  const [done, setDone] = useState("Press an item with the right button, or press Shift F10.");

  return (
    <Column>
      <Caption testID="grid-menu-status">{done}</Caption>
      <Box>
        <ContextMenu
          label="File"
          entries={menuFor}
          shouldFill
          testID="grid-menu"
          onAction={(value, rows) => setDone(`${value}: ${rows.map(nameOf).join(", ") || "this folder"}`)}
        >
          <IconGrid label="Files" items={ITEMS} itemKey={keyOf} title={titleOf} icon={iconOf} iconTone={toneOf} isIconFilled isDisabled={isShared}
            selected={selected} onSelectionChange={setSelected} testID={"grid-menu-files"} />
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
          <IconGrid label="Files" items={ITEMS} itemKey={keyOf} title={titleOf} icon={iconOf} iconTone={toneOf} isIconFilled isDisabled={isShared}
            selected={selected} forceState={["focus"]} testID={`${testID}-files`} />
        </ContextMenu>
      </Box>
    </Column>
  );
};

//
// Entries.
//

export const IconGridMenu = entry("Icon grid: a menu for its items", () => (
  <Samples>
    <MenuSample />
    <Preview>
      <Still caption="On an item that is not selected: the menu is about that item alone" selected={["notes"]} rows={["music"]} at={[185, 383]} testID="grid-menu-one" />
      <Still caption="On one of the selected items: about all of them" selected={["projects", "books", "garden"]} rows={["projects", "books", "garden"]} at={[185, 723]} testID="grid-menu-several" />
    </Preview>
  </Samples>
), { group: "Components/Icon Grid", size: [468, 920], padding: 24 });
