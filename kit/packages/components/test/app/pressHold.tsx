// A short click seen (test/press_hold.py, T1592): buttons and pressable rows that count their
// presses, rows that remove themselves so that the next takes the same place, and a menu, one of
// whose choices opens a dialog, beside a text field.
import { useState, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { plus } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, Dialog, IconButton, JoinedButtons, Menu, Pressable, TextInput, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const ENTRIES: MenuEntry[] = [
  { value: "one", label: "One" },
  { value: "ask", label: "Ask" },
];

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly v: unknown;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-3
  items-center
`;

const Item = tiwi(Pressable)`
  w-48
  h-8
  bg-fill-1
  active:bg-fill-4
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, v } = props;
  return <Readout testID={id} role="status" aria-label={`${id}=${String(v)}`}>{`${id}=${String(v)}`}</Readout>;
};

const App: FC = () => {
  const [count, setCount] = useState(0);
  const [rows, setRows] = useState(["a", "b", "c"]);
  const [name, setName] = useState("");
  const [isAsking, setIsAsking] = useState(false);
  const press = () => setCount(n => n + 1);
  const choose = (v: string) => setIsAsking(v === "ask");
  return (
    <Page>
      <Line>
        <Button testID="go" onPress={press}>Go</Button>
        <IconButton testID="icon" label="Add" icon={plus} onPress={press} />
        <JoinedButtons label="History" testID="joined">
          <Button testID="joined-back" onPress={press}>Back</Button>
          <Button testID="joined-on" onPress={press}>On</Button>
        </JoinedButtons>
        <Button testID="ok" isDefault onPress={press}>OK</Button>
      </Line>
      <Item testID="row" label="Row" onPress={press} />
      <Item testID="bare" label="Bare" hasPressHold={false} onPress={press} />
      {rows.map(r => <Item key={r} testID={`row-${r}`} label={r} onPress={() => setRows(all => all.filter(x => x !== r))} />)}
      <Line>
        <Menu testID="menu" label="Actions" entries={ENTRIES} onAction={choose} trigger={<Button>Actions</Button>} />
        <TextInput testID="name" label="Name" value={name} onChange={setName} />
      </Line>
      {isAsking ? <Dialog title="Rename" onConfirm={() => setIsAsking(false)} onCancel={() => setIsAsking(false)} testID="dlg" /> : undefined}
      <Out id="out-go" v={count} />
    </Page>
  );
};

render(<Window initialSize={{ width: 760, height: 560 }} onClose={() => {}}><App /></Window>);
