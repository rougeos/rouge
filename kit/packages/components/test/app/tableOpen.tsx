// A small file chooser (test/table_open.py): a folder, a link to a folder, two files and a link to a
// file, which is disabled. What the app does with a row is under test, by the pointer, the keyboard
// and an assistive client: a folder or a link to one is entered, and only a file is ever chosen.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Row {
  readonly id: string;
  readonly name: string;
  readonly kind: "folder" | "folder link" | "file" | "file link";
}

//
// Constants.
//

const ROWS: readonly Row[] = [
  { id: "music", name: "Music", kind: "folder" },
  { id: "projects", name: "Projects", kind: "folder link" },
  { id: "report", name: "report.txt", kind: "file" },
  { id: "notes", name: "notes.txt", kind: "file" },
  { id: "old", name: "old.txt", kind: "file link" },
];
const COLUMNS: readonly TableColumn<Row>[] = [
  { id: "name", title: "Name", value: (r) => r.name },
  { id: "kind", title: "Kind", value: (r) => r.kind, width: 110 },
];

const keyOf = (row: Row) => row.id;
const isFileLink = (row: Row) => row.kind === "file link";

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[420px]
  h-[200px]
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const App: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>([]);
  const [entered, setEntered] = useState<readonly string[]>([]);
  const [chosen, setChosen] = useState<readonly string[]>([]);
  const picked = ROWS.filter((row) => selected.includes(row.id));
  const isPlace = picked.length === 1 && picked[0]!.kind.startsWith("folder");
  const isAnswer = picked.length > 0 && picked.every((row) => row.kind === "file");

  const open = (keys: readonly string[]) => {
    const [first] = ROWS.filter((row) => keys.includes(row.id));
    if (keys.length === 1 && first?.kind.startsWith("folder")) {
      setEntered((was) => [...was, first.id]);
    } else {
      setChosen(keys);
    }
  };

  return (
    <Page>
      <Pane>
        <Table testID="v" label="Files" rows={ROWS} rowKey={keyOf} columns={COLUMNS} className="grow" shouldAutoFocus
          isDisabled={isFileLink} selected={selected} onSelectionChange={setSelected} onOpen={open} />
      </Pane>
      <Button testID="open" isDefault isDisabled={!isPlace && !isAnswer} onPress={() => open(selected)}>Open</Button>
      <Out id="out-selected" value={selected.join(",")} />
      <Out id="out-entered" value={entered.join(",")} />
      <Out id="out-chosen" value={chosen.join(",")} />
    </Page>
  );
};

render(<App />);
