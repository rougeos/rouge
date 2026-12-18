// The fixture for comparing threading models (tests/bench/threads.py, docs/lists.md "Threading
// models"): a press that changes state, presses whose handlers take 50 ms and 500 ms, a
// controlled text field, an element whose width follows the window, and a React list beside a
// template list, to see what a slow handler holds up; timers that stall the script 300 ms after
// a press (later-50, later-500), to stall it in the middle of a scroll, and a spinner the
// renderer turns (shown while `spin` is on: a window with it is never idle); and a press that
// throws from a timer (`crash`), which ends the app's thread.
import { useState, type FC } from "react";
import { render, TemplateList, VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type RowData = { id: number; name: string };

//
// Constants.
//

const ROWS: RowData[] = Array.from({ length: 10000 }, (_, i) => ({ id: i, name: `Row ${i}` }));
// The same rows renamed: a data change (button `data`), for the check that no list draws a
// blank row it fills in later (tests/conformance/run.py, `no-async-load`).
const RENAMED = ROWS.map((r) => ({ id: r.id, name: `Item ${r.id}` }));

function busy(ms: number) {
  const end = performance.now() + ms;
  while (performance.now() < end) {
    // A handler that takes this long, as a slow script would.
  }
}

//
// Props.
//

interface ButtonProps {
  readonly id: string;
  readonly onPress: () => void;
}

//
// Style.
//

const ButtonBox = tiwi.view`
  h-7
  px-3
  rounded
  bg-gray-200
  dark:bg-gray-700
  items-center
  justify-center
`;

const Label = tiwi.text`
  text-xs
  text-gray-900
  dark:text-gray-100
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-3
  w-full
  h-full
`;

const Controls = tiwi.view`
  flex
  flex-row
  gap-2
  items-center
`;

const Spinner = tiwi.view`
  size-4
  rounded-sm
  bg-blue-500
  animate-spin
`;

const Field = tiwi.input`
  h-7
  w-64
  px-2
  rounded
  bg-white
  dark:bg-gray-800
  text-gray-900
  dark:text-gray-100
`;

const Bar = tiwi.view`
  h-2
  w-full
  bg-blue-300
`;

const ListsRow = tiwi.view`
  flex
  flex-row
  gap-2
  grow
  min-h-0
`;

const Row = tiwi.view`
  h-7
  px-2
  justify-center
`;

const Virtual = tiwi(VirtualList<RowData>)`
  h-full
  w-64
`;

const Template = tiwi(TemplateList<RowData>)`
  h-full
  w-64
`;

//
// Component.
//

const Button: FC<ButtonProps> = props => {
  const { id, onPress } = props;
  return (
    <ButtonBox testID={id} role="button" aria-label={id} onPress={onPress}>
      <Label>{id}</Label>
    </ButtonBox>
  );
};

const App: FC = () => {
  const [count, setCount] = useState(0);
  const [text, setText] = useState("");
  const [spin, setSpin] = useState(false);
  const [lists, setLists] = useState(true);
  const [renamed, setRenamed] = useState(false);
  const rows = renamed ? RENAMED : ROWS;
  return (
    <Page>
      <Controls>
        <Button id="press" onPress={() => setCount((c) => c + 1)} />
        <Button id="slow-50" onPress={() => { busy(50); setCount((c) => c + 1); }} />
        <Button id="slow-500" onPress={() => { busy(500); setCount((c) => c + 1); }} />
        <Button id="slow-3000" onPress={() => { busy(3000); setCount((c) => c + 1); }} />
        <Button id="later-50" onPress={() => setTimeout(() => busy(50), 300)} />
        <Button id="later-500" onPress={() => setTimeout(() => busy(500), 300)} />
        <Button id="spin" onPress={() => setSpin((s) => !s)} />
        <Button id="lists" onPress={() => setLists((l) => !l)} />
        <Button id="data" onPress={() => setRenamed((r) => !r)} />
        {/* An error nothing catches, thrown in a timer: ends the app's thread (apps/canvas/test/worker.py). */}
        <Button id="crash" onPress={() => setTimeout(() => { throw new Error("thrown from a timer, on purpose"); }, 0)} />
        {spin ? <Spinner testID="spinner" /> : null}
        <Label testID="count" aria-label={`Count ${count}`}>{`Count ${count}`}</Label>
      </Controls>
      <Field testID="field" aria-label={`Field ${text}`} value={text} onChangeText={setText} />
      <Label testID="echo" aria-label={`Echo ${text}`}>{`Echo ${text}`}</Label>
      <Bar testID="bar" />
      {lists ? <ListsRow>
        <Virtual testID="rlist" items={rows} rowHeight={28} getKey={(r) => r.id}
          renderRow={(r) => <Row testID={`r-${r.id}`}><Label>{r.name}</Label></Row>} />
        <Template testID="tlist" items={rows} keyField="id" rowHeight={28}
          row={(r) => <Row testID={`t-${r.id}`}><Label>{r.name}</Label></Row>} />
      </ListsRow> : null}
    </Page>
  );
};

render(<App />);
