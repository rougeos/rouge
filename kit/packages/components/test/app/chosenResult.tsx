// A search field with its results under it, for what a screen reader is told of the result that the
// arrow keys choose while the focus stays in the field (T1122). It is made as the launcher is: the field
// names the chosen result with `aria-activedescendant`. A table with a header and four rows stands
// beside it, for the count of its rows.
import { useState, type FC } from "react";
import { render, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row, Table, type TableColumn } from "../../src/index.ts";

//
// Types.
//

interface Entry {
  readonly id: string;
  readonly name: string;
}

//
// Constants.
//

const ENTRIES: Entry[] = ["Alpha", "Bravo", "Charlie", "Delta"].map((name) => ({ id: name.toLowerCase(), name }));
const COLUMNS: TableColumn<Entry>[] = [
  { id: "name", title: "Name", value: (r) => r.name },
  { id: "letters", title: "Letters", value: (r) => String(r.name.length) },
];
const KEYS = ["ArrowDown", "ArrowUp"];

//
// Style.
//

const Layout = tiwi(Row)`
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Case = tiwi(Column)`
  w-[240px]
  h-full
  bg-surface-2
`;

const Input = tiwi.input`
  h-8
  px-2
  text-sm
  text-primary
`;

const Result = tiwi(Row)`
  h-8
  px-2
  text-sm

  ${{
    chosen: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

const Name = tiwi.text`
  text-sm
`;

//
// Component.
//

const App: FC = () => {
  const [text, setText] = useState("");
  const [chosen, setChosen] = useState(0);
  const found = ENTRIES.filter((e) => e.name.toLowerCase().includes(text.toLowerCase()));
  const onKeyDown = (e: KeyDownEvent) => {
    setChosen((n) => Math.max(0, Math.min(found.length - 1, n + (e.key === "ArrowDown" ? 1 : -1))));
  };
  const onChangeText = (typed: string) => {
    setText(typed);
    setChosen(0);
  };
  return (
    <Layout>
      <Case>
        <Input autoFocus role="textbox" aria-label="Search" aria-activedescendant={found[chosen] && `result-${found[chosen].id}`}
          value={text} keys={KEYS} testID="field" onChangeText={onChangeText} onKeyDown={onKeyDown} />
        <Column role="listbox" aria-label="Results" testID="results">
          {found.map((e, i) => (
            <Result key={e.id} role="option" aria-label={e.name} aria-selected={i === chosen} focusable={false} testID={`result-${e.id}`}
              $chosen={i === chosen} onPress={() => setChosen(i)}>
              <Name role="none">{e.name}</Name>
            </Result>
          ))}
        </Column>
      </Case>
      <Case><Table testID="table" label="Short table" rows={ENTRIES} rowKey={(r) => r.id} columns={COLUMNS} /></Case>
    </Layout>
  );
};

render(<App />);
