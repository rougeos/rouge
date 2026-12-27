// What a table with no rows can show (test/table_empty.py): a folder that opens, fails, is tried
// again, and a search in it that matches nothing, as a file manager's list does. `do-*` buttons
// put the table in a state; its own Try Again and Clear Search are what is under test.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

type State = "rows" | "fault" | "busy" | "opening" | "openingText" | "noMatches" | "none";

interface Row {
  readonly id: string;
  readonly name: string;
  readonly size: string;
}

//
// Constants.
//

const ROWS: readonly Row[] = Array.from({ length: 5 }, (_, i) => ({ id: `r${i}`, name: `File ${i}`, size: `${i} KB` }));
const COLUMNS: readonly TableColumn<Row>[] = [
  { id: "name", title: "Name", value: (r) => r.name, isSortable: true },
  { id: "size", title: "Size", value: (r) => r.size, width: 90, isNumeric: true },
];
const STATES: readonly State[] = ["rows", "fault", "busy", "opening", "openingText", "noMatches", "none"];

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

const Line = tiwi.view`
  flex
  flex-row
  gap-2
`;

const Pane = tiwi.view`
  flex
  flex-col
  w-[420px]
  h-[240px]
`;

const Content = tiwi.view`
  flex
  flex-col
  items-center
  gap-2
`;

const Message = tiwi.text`
  text-secondary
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
  const [state, setState] = useState<State>("rows");
  const [tries, setTries] = useState(0);
  const [selected, setSelected] = useState<readonly string[]>([]);
  // One root for every message, so that a button goes while what is around it stays.
  const content = state === "rows" || state === "none" || state === "openingText" ? undefined : (
    <Content>
      <Message testID="message">{state === "noMatches" ? "No matches" : state === "fault" ? "This folder could not be read" : "Opening the folder"}</Message>
      {state === "fault" || state === "busy" ? (
        <Button testID="again" isDisabled={state === "busy"} onPress={() => { setTries((n) => n + 1); setState("opening"); }}>Try Again</Button>
      ) : undefined}
      {state === "noMatches" ? <Button testID="clear" onPress={() => setState("rows")}>Clear Search</Button> : undefined}
    </Content>
  );

  return (
    <Page>
      <Line>
        {STATES.map((s) => <Button key={s} testID={`do-${s}`} onPress={() => setState(s)}>{s}</Button>)}
      </Line>
      <Pane>
        <Table testID="v" label="Files" rows={state === "rows" ? ROWS : []} rowKey={(r) => r.id} columns={COLUMNS} className="grow"
          emptyText={state === "openingText" ? "Opening the folder" : undefined} emptyContent={content} selected={selected} onSelectionChange={setSelected} />
      </Pane>
      <Out id="out-tries" value={String(tries)} />
      <Out id="out-selected" value={selected.join(",")} />
    </Page>
  );
};

render(<App />);
