// Framed lists (`<List variant="framed">`, T2834) for test/framed_list.py: one with headings, an
// app that cannot be chosen and a long id, and one of 150 items. What was chosen and opened, and how
// often Return came past them, is written in outputs.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { List, type ListItem, type ListSection } from "../../src/index.ts";

//
// Constants.
//

const app = (id: string, title: string): ListItem => ({ id, title, app: { icon: undefined } });

// 60 characters.
const LONG = "de.beispiel.Fotobearbeitungsprogramm.Testfassung.Anwendung02";

const SECTIONS: readonly ListSection[] = [
  { id: "suggested", title: "Suggested", items: [app("books", "Books"), { ...app("preview", "Preview"), accessory: "Your default" }] },
  { id: "others", title: "Other Apps", note: "File type not listed", items: [
    { ...app("shut", "Robot"), accessory: "Not available", isDisabled: true },
    app("browser", "Browser"),
    { ...app("photo", "Fotostudio"), accessory: LONG, accessoryCut: "middle" },
  ] },
];

const item = (i: number) => app(`i${i}`, `Item ${String(i).padStart(3, "0")}`);
const MANY: readonly ListSection[] = [
  { id: "first", title: "First Half", items: Array.from({ length: 75 }, (_, i) => item(i)) },
  { id: "second", title: "Second Half", items: Array.from({ length: 75 }, (_, i) => item(75 + i)) },
];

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
  flex-row
  items-start
  gap-4
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Pane = tiwi.view`
  flex
  flex-col
  gap-2
  w-[320px]
`;

const Said = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;

  return <Said testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{value}</Said>;
};

const Fixture: FC = () => {
  const [chosen, setChosen] = useState<readonly string[]>([]);
  const [opened, setOpened] = useState<readonly string[]>([]);
  const [many, setMany] = useState<readonly string[]>([]);
  const [returns, setReturns] = useState(0);

  return (
    <Page keys={["Enter"]} onKeyDown={() => setReturns(n => n + 1)}>
      <Pane>
        <List variant="framed" label="Apps" sections={SECTIONS} selected={chosen} testID="apps" onSelectionChange={setChosen} onOpen={ids => setOpened(o => [...o, ...ids])} />
        <Out id="chosen" value={chosen.join(",") || "-"} />
        <Out id="opened" value={opened.join(",") || "-"} />
        <Out id="returns" value={String(returns)} />
      </Pane>
      <Pane>
        <List variant="framed" label="Items" sections={MANY} selected={many} testID="many" onSelectionChange={setMany} />
        <Out id="many" value={many.join(",") || "-"} />
      </Pane>
    </Page>
  );
};

render(<Fixture />);
