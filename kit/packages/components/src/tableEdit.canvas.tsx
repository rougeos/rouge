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
  readonly isInvalid?: boolean;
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

const Status = tiwi.text`
  h-5

  ${{
    tone: {
      quiet: "text-secondary",
      refused: "text-danger",
    },
  }}
`;

//
// Component.
//

const RenameKey: FC<RenameKeyProps> = props => {
  const { isEnabled, onRename } = props;
  useCommandHandler(Rename, onRename, { isEnabled });
  return null;
};

const EditSample: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [items, setItems] = useState(ITEMS);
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
    isInvalid: problem !== undefined,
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
            selected={selected} sort={sort} edit={edit} testID="ten" onSelectionChange={setSelected} onSort={setSort} />
        </Box>
        <Status $tone={problem ? "refused" : "quiet"} testID="ten-status">
          {problem ?? (edit ? "Return to rename, Escape to cancel." : "Select an item and press Return.")}
        </Status>
      </Sample>
    </CommandWindow>
  );
};

const Still: FC<StillProps> = props => {
  const { caption, row, text, isInvalid } = props;
  const item = ITEMS.find(({ id }) => id === row)!;
  const rows = [ITEMS[0]!, item, ITEMS[3]!];
  const edit: TableEdit = {
    row, column: "name", label: "Name", text: text ?? item.name, initialSelection: stem(item), isInvalid, onCommit: NOTHING, onCancel: NOTHING,
  };

  return (
    <Column>
      <Caption>{caption}</Caption>
      <StillBox>
        <Table label="Files" rows={rows} rowKey={rowKey} columns={COLUMNS} rowHeight={26} isFramed selected={[row]} edit={edit}
          forceState={["focus"]} testID={`ten-still-${isInvalid ? "refused" : row}`} />
      </StillBox>
    </Column>
  );
};

//
// Entries.
//

export const TableEditName = entry("Table: a name edited in its row", () => (
  <Sides>
    <EditSample />
    <Preview>
      <Stills>
        <Still caption="Open" row="books" />
        <Still caption="A name that is taken" row="packing" text="Garden plan.pdf" isInvalid />
        <Still caption="A name longer than its column" row="minutes" />
      </Stills>
    </Preview>
  </Sides>
), { group: "Components/List and Table", size: "content", padding: 24 });
