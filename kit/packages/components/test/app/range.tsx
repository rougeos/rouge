// What a virtual list tells its app about the rows it shows (test/range.py; T471): one list of
// 600 rows, a TemplateList whose rows are taller than its estimate (as Messages' bubbles are) or
// a VirtualList, by RANGE_LIST. With TICK_MS, a counter above the list changes that often, a
// commit each time, as typing gives: the list does not move, so it must tell the app nothing.
import { useEffect, useState, type FC } from "react";
import { render, TemplateList, VirtualList } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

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

const RECORDS: Rec[] = Array.from({ length: COUNT }, (_, i) => ({ key: `k${i}`, name: `Row ${i}` }));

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

//
// Component.
//

const App: FC = () => {
  const [ticks, setTicks] = useState(0);
  useEffect(() => {
    if (!TICK_MS) return;
    const t = setInterval(() => setTicks((v) => v + 1), TICK_MS);
    return () => clearInterval(t);
  }, []);
  return (
    <Page>
      <Label testID="ticks">{`ticks ${ticks}`}</Label>
      {KIND === "template" ? (
        <Template testID="range-list" items={RECORDS} keyField="key" rowHeight={ESTIMATE} row={(r) => <Label style={{ h: ROW_HEIGHT }}>{r.name}</Label>} />
      ) : (
        <Virtual testID="range-list" items={RECORDS} rowHeight={ESTIMATE} getKey={(r) => r.key} renderRow={(r) => <Label>{r.name}</Label>} />
      )}
    </Page>
  );
};

render(<App />);
