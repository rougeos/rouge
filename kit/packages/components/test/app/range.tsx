// What a virtual list tells its app about the rows it shows (test/range.py; T471): one list of
// 600 rows, a TemplateList whose rows are taller than its estimate (as Messages' bubbles are) or
// a VirtualList, by RANGE_LIST, and under it a growing field that has the focus at start, as
// Messages' thread and field: typing commits at each key, and Return adds its text as a row at
// the list's end, which the template list follows. With TICK_MS, a counter above the list
// changes that often, a commit each time. A list that does not move must tell the app nothing.
import { useEffect, useState, type FC } from "react";
import { render, TemplateList, VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextArea } from "../../src/index.ts";

//
// Constants.
//

const KIND = process.env.RANGE_LIST ?? "template";
const TICK_MS = Number(process.env.TICK_MS ?? 0);
const COUNT = 600;
const ESTIMATE = 20;
const ROW_HEIGHT = 34;

interface Rec {
  readonly key: string;
  readonly name: string;
}

const START: Rec[] = Array.from({ length: COUNT }, (_, i) => ({ key: `k${i}`, name: `Row ${i}` }));

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  bg-white
`;

const Template = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
`;

const Virtual = tiwi(VirtualList<Rec>)`
  grow
  min-h-0
  w-full
`;

const Label = tiwi.text`
  text-sm
`;

const FieldBox = tiwi.view`
  p-2
`;

//
// Component.
//

const App: FC = () => {
  const [ticks, setTicks] = useState(0);
  const [records, setRecords] = useState(START);
  const [draft, setDraft] = useState("");
  const send = (text: string) => {
    setRecords((rs) => [...rs, { key: `k${rs.length}`, name: text }]);
    setDraft("");
  };
  useEffect(() => {
    if (!TICK_MS) return;
    const t = setInterval(() => setTicks((v) => v + 1), TICK_MS);
    return () => clearInterval(t);
  }, []);
  return (
    <Page>
      <Label testID="ticks">{`ticks ${ticks}`}</Label>
      {KIND === "template" ? (
        <Template testID="range-list" items={records} keyField="key" rowHeight={ESTIMATE} shouldFollowEnd row={(r) => <Label style={{ h: ROW_HEIGHT }}>{r.name}</Label>} />
      ) : (
        <Virtual testID="range-list" items={records} rowHeight={ESTIMATE} getKey={(r) => r.key} renderRow={(r) => <Label>{r.name}</Label>} />
      )}
      <FieldBox>
        <TextArea isGrowing shouldReturnSubmit shouldAutoFocus label="Message" value={draft} onChange={setDraft} onSubmit={send} testID="range-field" />
      </FieldBox>
    </Page>
  );
};

render(<App />);
