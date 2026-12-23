// The app whose bundle is kept with each published number of the framework's interface and started
// on today's framework (docs/interface-number.md, "The older bundle"; test/older_bundle.py). It does
// a little of all that an app asks of the framework: it is pressed, typed into, scrolled, opens a
// menu and a dialog, takes launches, closes and opens its window, and quits.
//
// Once its bundle is published it is that number's for good. What a later number needs is added
// here for that number; the ids are the check's, and an older bundle keeps its own.
import { useEffect, useMemo, useState, type FC } from "react";
import { Button, Column, Dialog, List, Menu, Row, Switch, Text, TextInput, WindowFrame } from "@rouge-kit/components";
import { plural, t, Tr } from "@rouge-kit/intl";
import { onLaunch, quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const ROWS = Array.from({ length: 500 }, (_, i) => ({ id: `r${i + 1}`, title: `Row ${i + 1}` }));

//
// Style.
//

const Body = tiwi(Column)`
  flex-1
  gap-3
  p-4
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const FieldBox = tiwi.view`
  flex-1
`;

//
// Component.
//

const App: FC = () => {
  const [isOpen, setOpen] = useState(true);
  const [presses, setPresses] = useState(0);
  const [isOn, setOn] = useState(false);
  const [draft, setDraft] = useState("");
  const [typed, setTyped] = useState<readonly string[]>([]);
  const [chosen, setChosen] = useState<string | undefined>(undefined);
  const [said, setSaid] = useState("nothing");
  const [isAsking, setAsking] = useState(false);

  useEffect(
    () =>
      onLaunch((launch) => {
        if (launch.kind === "action") setSaid(launch.input ?? "nothing");
        else setOpen(true);
      }),
    [],
  );

  const items = useMemo(() => [...typed.map((title, i) => ({ id: `t${i}`, title })), ...ROWS], [typed]);

  const choose = (value: string) => {
    if (value === "quit") quit();
    if (value === "ask") setAsking(true);
  };

  if (!isOpen) return null;

  const times = plural(presses, { one: "# press", other: "# presses" });
  const row = chosen ?? "none";

  return (
    <Window onClose={() => setOpen(false)}>
      <WindowFrame title={t`Interface`} isAppWindow testID="app">
        <Body>
          <Line>
            <Button testID="press" onPress={() => setPresses((n) => n + 1)}><Tr>Press</Tr></Button>
            <Text id="presses"><Tr>{times}</Tr></Text>
            <Switch label={t`Switch`} isChecked={isOn} testID="switch" onChange={setOn} />
            <Menu
              label={t`More`}
              entries={[{ value: "ask", label: t`Ask` }, { separator: true }, { value: "quit", label: t`Quit` }]}
              trigger={<Button><Tr>More</Tr></Button>}
              testID="menu"
              onAction={choose}
            />
          </Line>
          <Line>
            <FieldBox>
              <TextInput
                label={t`New row`}
                value={draft}
                testID="field"
                onChange={setDraft}
                onSubmit={() => {
                  setTyped((rows) => [draft, ...rows]);
                  setDraft("");
                }}
              />
            </FieldBox>
            <Text id="said"><Tr>Told: {said}</Tr></Text>
          </Line>
          <List
            label={t`Rows`}
            items={items}
            selected={chosen === undefined ? [] : [chosen]}
            className="flex-1"
            testID="rows"
            onSelectionChange={(ids) => setChosen(ids[0])}
          />
          <Text id="chosen"><Tr>Chosen: {row}</Tr></Text>
        </Body>
        {isAsking && (
          <Dialog title={t`Is this all right?`} testID="dialog" onConfirm={() => setAsking(false)} onCancel={() => setAsking(false)} />
        )}
      </WindowFrame>
    </Window>
  );
};

render(<App />);
