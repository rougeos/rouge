// What a list and an icon grid with no items can show (test/list_empty.py, T2440): a folder that
// could not be read, the same being tried again, and a search that matches nothing. `do-*` buttons
// put both in a state; their own Try Again and Clear Search are what is under test.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { fileText, searchX } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Button, EmptyState, IconGrid, List } from "../../src/index.ts";

//
// Types.
//

type State = "items" | "fault" | "busy" | "noMatches" | "none";

interface File {
  readonly id: string;
  readonly title: string;
}

//
// Constants.
//

const FILES: readonly File[] = Array.from({ length: 5 }, (_, i) => ({ id: `r${i}`, title: `File ${i}` }));
const STATES: readonly State[] = ["items", "fault", "busy", "noMatches", "none"];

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
  w-[360px]
  h-[240px]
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
  const [state, setState] = useState<State>("items");
  const [tries, setTries] = useState(0);
  const [listed, setListed] = useState<readonly string[]>([]);
  const [gridded, setGridded] = useState<readonly string[]>([]);
  const files = state === "items" ? FILES : [];
  const content = (view: string) => state === "items" || state === "none" ? undefined : (
    <EmptyState title={state === "noMatches" ? "No Matching Items" : "Can’t Open This Folder"} icon={searchX} testID={`${view}-state`}>
      {state === "noMatches" ? (
        <Button testID={`${view}-clear`} onPress={() => setState("items")}>Clear Search</Button>
      ) : (
        <Button testID={`${view}-again`} isDisabled={state === "busy"} onPress={() => { setTries(n => n + 1); setState("none"); }}>Try Again</Button>
      )}
    </EmptyState>
  );

  return (
    <Page>
      <Line>
        {STATES.map(s => <Button key={s} testID={`do-${s}`} onPress={() => setState(s)}>{s}</Button>)}
      </Line>
      <Line>
        <Pane>
          <List testID="l" label="Files" items={files} emptyContent={content("l")} selected={listed} onSelectionChange={setListed} />
        </Pane>
        <Pane>
          <IconGrid testID="g" label="Icons" items={files} itemKey={f => f.id} title={f => f.title} icon={() => fileText} emptyContent={content("g")} selected={gridded} onSelectionChange={setGridded} className="grow" />
        </Pane>
      </Line>
      <Out id="out-tries" value={String(tries)} />
      <Out id="out-l" value={listed.join(",")} />
      <Out id="out-g" value={gridded.join(",")} />
    </Page>
  );
};

render(<App />);
