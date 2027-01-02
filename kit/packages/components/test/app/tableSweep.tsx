// A table for test/table_sweep.py (T3181): a few files or ten thousand, one of which offers nothing and
// one of which cannot be chosen, with several chosen or one, and readouts of what the table told.
import { useRef, useState, type FC } from "react";
import { fileText } from "@rouge-kit/icons";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

type Count = "few" | "many" | "one";

//
// Constants.
//

const keys = (n: number) => Array.from({ length: n }, (_, i) => `n${String(i + 1).padStart(5, "0")}`);
const SETS: Record<Count, readonly string[]> = { few: keys(8), many: keys(10_000), one: keys(8) };
const COLUMNS: readonly TableColumn<string>[] = [
  { id: "name", title: "Name", value: key => `File ${Number(key.slice(1))}`, icon: () => fileText },
  { id: "kind", title: "Kind", value: () => "Text", width: 120 },
];
const keyOf = (key: string) => key;
/** The third offers nothing. */
const offerOf = (key: string) => (key === "n00003" ? undefined : { files: [`/tmp/${key}`] });
/** The seventh cannot be chosen. */
const isLocked = (key: string) => key === "n00007";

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

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Bar = tiwi(Row)`
  shrink-0
  gap-controls
  p-controls
`;

const Status = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Status testID={id} role="status" aria-label={`${id}=${value}`}>{id}</Status>;
};

const App: FC = () => {
  const [count, setCount] = useState<Count>("few");
  const [selected, setSelected] = useState<readonly string[]>([]);
  const [told, setTold] = useState("");
  const [offered, setOffered] = useState("");
  // The milliseconds between the changes of the last sweep, said when it ends: "median p95 count".
  const ticks = useRef<number[]>([]);
  const [pace, setPace] = useState("");
  const show = (next: Count) => {
    setCount(next);
    setSelected([]);
    setTold("");
    setOffered("");
  };

  return (
    <Page>
      <Bar role="none">
        <Button testID="do-few" onPress={() => show("few")}>Few</Button>
        <Button testID="do-many" onPress={() => show("many")}>Many</Button>
        <Button testID="do-one" onPress={() => show("one")}>One</Button>
        <Out id="out-selected" value={selected.join(",")} />
        <Out id="out-told" value={told} />
        <Out id="out-offered" value={offered} />
        <Out id="out-pace" value={pace} />
      </Bar>
      <Table
        key={count} label="Files" rows={SETS[count]} rowKey={keyOf} columns={COLUMNS} isDisabled={isLocked} selectionMode={count === "one" ? "single" : "multiple"}
        selected={selected} offer={offerOf} shouldAutoFocus testID="table"
        onSelectionChange={(chosen, isFinal) => {
          setSelected(chosen);
          setTold(t => (t + (isFinal ? "F" : "s")).slice(-200));
          ticks.current.push(performance.now());
          if (isFinal) {
            const gaps = ticks.current.slice(1).map((at, i) => at - ticks.current[i]!).sort((a, b) => a - b);
            setPace(`${gaps[gaps.length >> 1]?.toFixed(1)} ${gaps[Math.floor(gaps.length * 0.95)]?.toFixed(1)} ${gaps.length}`);
            ticks.current = [];
          }
        }}
        onOfferStart={offer => setOffered((offer.files ?? []).map(f => f.slice(5)).join(","))}
      />
    </Page>
  );
};

render(<App />);
