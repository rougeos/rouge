// A name edited in its row of a table (T754): the interaction to try, over made-up names, and its
// states held still.
import { useMemo, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { command, CommandWindow, defineShortcuts, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { fileText, folder } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Table, type TableColumn, type TableEdit, type TableSort } from "./table.tsx";

//
// Constants.
//

interface Item {
  readonly id: string;
  readonly name: string;
  readonly kind: "Folder" | "Text" | "PDF";
}

const ITEMS: readonly Item[] = [
  { id: "projects", name: "Projects", kind: "Folder" },
  { id: "recipes", name: "Recipes", kind: "Folder" },
  { id: "books", name: "Book list.txt", kind: "Text" },
  { id: "garden", name: "Garden plan.pdf", kind: "PDF" },
  { id: "minutes", name: "Minutes of the spring meeting with the neighbors, second draft.txt", kind: "Text" },
  { id: "packing", name: "Packing.txt", kind: "Text" },
  { id: "weekend", name: "Weekend notes.txt", kind: "Text" },
];

// A folder as Files shows it at 680 by 360, with a "Projects" that a file is about to be named after.
const HOME: readonly Item[] = [
  { id: "desktop", name: "Desktop", kind: "Folder" },
  { id: "documents", name: "Documents", kind: "Folder" },
  { id: "downloads", name: "Downloads", kind: "Folder" },
  { id: "projects", name: "Projects", kind: "Folder" },
  { id: "books", name: "Book list.txt", kind: "Text" },
  { id: "garden", name: "Garden plan.pdf", kind: "PDF" },
  { id: "minutes", name: "Minutes of the spring meeting with the neighbors, second draft.txt", kind: "Text" },
  { id: "packing", name: "Packing.txt", kind: "Text" },
  { id: "weekend", name: "Weekend notes.txt", kind: "Text" },
];

const COLUMNS: readonly TableColumn<Item>[] = [
  {
    id: "name", title: "Name", value: item => item.name, isSortable: true, isIconFilled: true,
    icon: item => (item.kind === "Folder" ? folder : fileText),
    iconTone: item => (item.kind === "Folder" ? "accent" : "secondary"),
  },
  { id: "kind", title: "Kind", value: item => item.kind, width: 90, isSortable: true },
];

const Rename = command("file.rename", { title: "Rename" });
const KEYMAP = defineShortcuts([Rename], { "file.rename": "Enter" });

const NOTHING = () => {};

const rowKey = (item: Item) => item.id;

/** The name without its ending, for a file; a folder's whole name. */
function stem(item: Item) {
  const dot = item.kind === "Folder" ? -1 : item.name.lastIndexOf(".");
  return { start: 0, end: dot > 0 ? dot : item.name.length };
}

//
// Props.
//

interface StillProps {
  readonly caption: string;
  readonly row: string;
  readonly text?: string;
  readonly error?: string;
}

interface RefusalProps {
  readonly caption: string;
  readonly row: string;
  readonly text?: string;
  readonly error: string;
}

interface EditSampleProps {
  readonly initialItems: readonly Item[];
  readonly testID: string;
}

interface RenameKeyProps {
  readonly isEnabled: boolean;
  readonly onRename: () => void;
}

//
// Style.
//

const Sample = tiwi(Column)`
  gap-2
  w-[460px]
`;

const Box = tiwi(Column)`
  h-[240px]
`;

const StillBox = tiwi(Column)`
  h-[120px]
`;

const Stills = tiwi(Column)`
  gap-4
  w-[380px]
`;

const Sides = tiwi(Row)`
  gap-8
  items-start
`;

const Caption = tiwi.text`
  text-secondary
`;

const Hint = tiwi.text`
  h-5
  text-secondary
`;

const Listing = tiwi(Column)`
  h-[280px]
`;

const Refusals = tiwi(Column)`
  gap-6
`;

const Note = tiwi.text`
  w-[952px]
  whitespace-normal
  text-secondary
`;

//
// Component.
//

const RenameKey: FC<RenameKeyProps> = props => {
  const { isEnabled, onRename } = props;
  useCommandHandler(Rename, onRename, { isEnabled });
  return null;
};

const EditSample: FC<EditSampleProps> = props => {
  const { initialItems, testID } = props;
  const registry = useCommandRegistry(KEYMAP);
  const [items, setItems] = useState(initialItems);
  const [selected, setSelected] = useState<readonly string[]>(["books"]);
  const [sort, setSort] = useState<TableSort>({ column: "name", direction: "ascending" });
  const [editing, setEditing] = useState<string | undefined>(undefined);
  const [problem, setProblem] = useState<string | undefined>(undefined);
  const rows = useMemo(() => {
    const of = (item: Item) => (sort.column === "kind" ? item.kind : item.name);
    const sorted = [...items].sort((a, b) => of(a).localeCompare(of(b)));
    return sort.direction === "ascending" ? sorted : sorted.reverse();
  }, [items, sort]);

  const problemOf = (item: Item, name: string) => {
    if (name.trim() === "") {
      return "A name cannot be empty.";
    }
    const isTaken = items.some(other => other.id !== item.id && other.name.toLowerCase() === name.toLowerCase());
    return isTaken ? `\u201c${name}\u201d is already here. Choose another name.` : undefined;
  };
  const end = () => {
    setEditing(undefined);
    setProblem(undefined);
  };
  const item = items.find(({ id }) => id === editing);
  const edit: TableEdit | undefined = item && {
    row: item.id,
    column: "name",
    label: "Name",
    text: item.name,
    initialSelection: stem(item),
    error: problem,
    onChange: () => setProblem(undefined),
    onCommit: name => {
      const reason = problemOf(item, name);
      if (reason) {
        setProblem(reason);
        return;
      }
      setItems(items.map(other => (other.id === item.id ? { ...item, name } : other)));
      end();
    },
    onCancel: end,
  };

  return (
    <CommandWindow registry={registry}>
      <RenameKey isEnabled={selected.length === 1 && !edit} onRename={() => setEditing(selected[0])} />
      <Sample>
        <Box>
          <Table label="Files" rows={rows} rowKey={rowKey} columns={COLUMNS} rowHeight={26} isFramed
            selected={selected} sort={sort} edit={edit} testID={testID} onSelectionChange={setSelected} onSort={setSort} />
        </Box>
        <Hint testID={`${testID}-hint`}>{edit ? "Return to rename, Escape to cancel." : "Select an item and press Return."}</Hint>
      </Sample>
    </CommandWindow>
  );
};

const Still: FC<StillProps> = props => {
  const { caption, row, text, error } = props;
  const item = ITEMS.find(({ id }) => id === row)!;
  const rows = [ITEMS[0]!, item, ITEMS[3]!];
  const edit: TableEdit = {
    row, column: "name", label: "Name", text: text ?? item.name, initialSelection: stem(item), error, onCommit: NOTHING, onCancel: NOTHING,
  };

  return (
    <Column>
      <Caption>{caption}</Caption>
      <StillBox>
        <Table label="Files" rows={rows} rowKey={rowKey} columns={COLUMNS} rowHeight={26} isFramed selected={[row]} edit={edit}
          forceState={["focus"]} testID={`ten-still-${error ? "refused" : row}`} />
      </StillBox>
    </Column>
  );
};

/** Files' listing with a name refused, held still. */
const Refusal: FC<RefusalProps> = props => {
  const { caption, row, text, error } = props;
  const item = HOME.find(({ id }) => id === row)!;
  const edit: TableEdit = { row, column: "name", label: "Name", text: text ?? item.name, error, onCommit: NOTHING, onCancel: NOTHING };

  return (
    <Sample>
      <Caption>{caption}</Caption>
      <Listing>
        <Table label="Files" rows={HOME} rowKey={rowKey} columns={COLUMNS} rowHeight={26} isFramed selected={[row]} edit={edit}
          forceState={["focus"]} testID={`ter-${row}`} />
      </Listing>
    </Sample>
  );
};

//
// Entries.
//

export const TableEditName = entry("Table: a name edited in its row", () => (
  <Sides>
    <EditSample initialItems={ITEMS} testID="ten" />
    <Preview>
      <Stills>
        <Still caption="Open" row="books" />
        <Still caption="A name that is taken" row="packing" text="Garden plan.pdf" error="Name already in use." />
        <Still caption="A name longer than its column" row="minutes" />
      </Stills>
    </Preview>
  </Sides>
), { group: "Components/List and Table", size: "content", padding: 24 });

export const TableEditRefused = entry("Table: why a name is refused", () => (
  <Refusals>
    <Note>The reason stands under the field, over the rows below, and moves none of them. It takes more lines when it is long, and presses go through it to the rows. Where the window ends under the row, it goes above the field.</Note>
    <Preview>
      <Sides>
        <Refusal caption="A Short Reason" row="books" text="Projects" error="Name already in use." />
        <Refusal caption="A Long Name, and a Reason of Two Lines" row="minutes" error="A file with this name is already in this folder. Choose another name." />
      </Sides>
    </Preview>
    <Sides>
      <Preview>
        <Refusal caption="In Another Language, on the First Row" row="desktop" text="Dokumente"
          error="Dieser Name wird in diesem Ordner bereits verwendet. Bitte w&auml;hlen Sie einen anderen Namen." />
      </Preview>
      <Sample>
        <Caption>To Try: Press Return, Type Packing, Press Return</Caption>
        <EditSample initialItems={HOME} testID="ter-live" />
      </Sample>
    </Sides>
  </Refusals>
), { group: "Components/List and Table", size: "content", padding: 24 });
