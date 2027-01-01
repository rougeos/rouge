// A small file chooser (test/table_open.py): a folder, a link to a folder, two files and a link to a
// file, which is disabled. The link to a folder is drawn as one whose item is not there (`isAbsent`),
// which changes nothing it does. What the app does with a row is under test, by the pointer, the keyboard
// and an assistive client: a folder or a link to one is entered, and only a file is ever chosen.
// "Places only" makes the table open folders alone (`isOpenable`), "Music shut" takes that from one of
// them, under the same key, and "Rename" edits a name until Escape. Under it a plain List, which opens
// all its rows but the letter, and notes each time it does.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, List, Row as Line, Table, type ListItem, type TableColumn } from "../../src/index.ts";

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

const PLACES: readonly ListItem[] = [
  { id: "albums", title: "Albums" },
  { id: "books", title: "Books" },
  { id: "letter", title: "Letter" },
];

const isNoLetter = (item: ListItem) => item.id !== "letter";
const keyOf = (row: Row) => row.id;
const isFileLink = (row: Row) => row.kind === "file link";
const isFolderLink = (row: Row) => row.kind === "folder link";
const isPlace = (row: Row) => row.kind.startsWith("folder");
const isPlaceButMusic = (row: Row) => isPlace(row) && row.id !== "music";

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

const Places = tiwi.view`
  flex
  flex-col
  w-[420px]
  h-[96px]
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
  const [opens, setOpens] = useState<"all" | "places" | "not music">("all");
  const [draft, setDraft] = useState<string>();
  const [places, setPlaces] = useState<readonly string[]>([]);
  const [visited, setVisited] = useState<readonly string[]>([]);
  const picked = ROWS.filter((row) => selected.includes(row.id));
  const isOnePlace = picked.length === 1 && isPlace(picked[0]!);
  const isAnswer = picked.length > 0 && picked.every((row) => row.kind === "file");

  const open = (keys: readonly string[]) => {
    const [first] = ROWS.filter((row) => keys.includes(row.id));
    if (keys.length === 1 && first && isPlace(first)) {
      setEntered((was) => [...was, first.id]);
    } else {
      setChosen(keys);
    }
  };

  return (
    <Page>
      <Pane>
        <Table testID="v" label="Files" rows={ROWS} rowKey={keyOf} columns={COLUMNS} className="grow" shouldAutoFocus
          isDisabled={isFileLink} isAbsent={isFolderLink} isOpenable={opens === "all" ? undefined : opens === "places" ? isPlace : isPlaceButMusic}
          edit={draft === undefined ? undefined : {
            row: "report", column: "name", label: "Name of report.txt", text: draft,
            onChange: setDraft, onCommit: () => {}, onCancel: () => setDraft(undefined),
          }}
          selected={selected} onSelectionChange={setSelected} onOpen={open} />
      </Pane>
      <Places>
        <List testID="l" label="Places" items={PLACES} selectionMode="multiple" selected={places} isOpenable={isNoLetter} className="grow"
          onSelectionChange={setPlaces} onOpen={(ids) => setVisited((was) => [...was, ids.join("+")])} />
      </Places>
      <Line>
        <Button testID="do-places" onPress={() => setOpens("places")}>Places only</Button>
        <Button testID="do-not-music" onPress={() => setOpens("not music")}>Music shut</Button>
        <Button testID="do-rename" onPress={() => setDraft("rep")}>Rename</Button>
      </Line>
      <Button testID="open" isDefault isDisabled={!isOnePlace && !isAnswer} onPress={() => open(selected)}>Open</Button>
      <Out id="out-selected" value={selected.join(",")} />
      <Out id="out-entered" value={entered.join(",")} />
      <Out id="out-chosen" value={chosen.join(",")} />
      <Out id="out-draft" value={draft ?? ""} />
      <Out id="out-places" value={places.join(",")} />
      <Out id="out-visited" value={visited.join(",")} />
    </Page>
  );
};

render(<App />);
