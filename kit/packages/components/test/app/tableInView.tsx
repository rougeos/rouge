// What a table tells its app about the rows in view (test/table_in_view.py; T642): one table over
// 1,000 rows, with a button for each thing that can change what is in view (a sort, another
// folder, no rows, another height) and for two that change nothing (the app renders again, with
// the same rows or with a new array of them). Readouts: how many reports, the last one's keys,
// the first and last key of every report, how many came twice in a row, and the selection.
import { useMemo, useRef, useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Row {
  readonly id: string;
  readonly name: string;
}

//
// Constants.
//

const rowsOf = (folder: string, count: number): readonly Row[] => Array.from({ length: count }, (_, i) => ({ id: `${folder}${i}`, name: `File ${folder} ${i}` }));
const FOLDERS: Record<string, readonly Row[]> = { a: rowsOf("a", 1000), b: rowsOf("b", 500) };
const COLUMNS: readonly TableColumn<Row>[] = [{ id: "name", title: "Name", value: (r) => r.name }];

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
  w-[320px]

  ${{
    height: {
      short: "h-[200px]",
      tall: "h-[331px]",
    },
  }}
`;

const Readout = tiwi.text`
  text-xs
  truncate
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Readout>;
};

const App: FC = () => {
  const [folder, setFolder] = useState("a");
  const [isReversed, setReversed] = useState(false);
  const [isEmpty, setEmpty] = useState(false);
  const [isTall, setTall] = useState(false);
  const [copies, setCopies] = useState(0);
  const [, setTicks] = useState(0);
  const [selected, setSelected] = useState<readonly string[]>([]);
  // Read by the readouts at the render that each report asks for.
  const reports = useRef<(readonly string[])[]>([]);
  const rows = useMemo(() => {
    const out = isEmpty ? [] : [...FOLDERS[folder]!];
    return isReversed ? out.reverse() : out;
  }, [folder, isReversed, isEmpty, copies]);
  const last = reports.current.at(-1) ?? [];
  const repeats = reports.current.filter((r, i) => i > 0 && r.join() === reports.current[i - 1]!.join()).length;
  return (
    <Page>
      <Line>
        <Button testID="do-sort" onPress={() => setReversed((v) => !v)}>Sort</Button>
        <Button testID="do-folder" onPress={() => setFolder((v) => (v === "a" ? "b" : "a"))}>Folder</Button>
        <Button testID="do-empty" onPress={() => setEmpty((v) => !v)}>Empty</Button>
        <Button testID="do-height" onPress={() => setTall((v) => !v)}>Height</Button>
        <Button testID="do-render" onPress={() => setTicks((v) => v + 1)}>Render</Button>
        <Button testID="do-copy" onPress={() => setCopies((v) => v + 1)}>Copy</Button>
      </Line>
      <Pane $height={isTall ? "tall" : "short"}>
        <Table
          className="grow"
          testID="v"
          label="Files"
          rows={rows}
          rowKey={(r) => r.id}
          columns={COLUMNS}
          contentKey={folder}
          selected={selected}
          onSelectionChange={setSelected}
          onRowsInView={(keys) => {
            reports.current.push(keys);
            setTicks((v) => v + 1);
          }}
        />
      </Pane>
      <Out id="out-count" value={String(reports.current.length)} />
      <Out id="out-keys" value={last.join(",")} />
      <Out id="out-ends" value={reports.current.map((r) => (r.length > 0 ? `${r[0]}:${r.at(-1)}` : "none")).join(",")} />
      <Out id="out-repeats" value={String(repeats)} />
      <Out id="out-selected" value={selected.join(",")} />
    </Page>
  );
};

render(<App />);
