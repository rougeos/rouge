// Two text fields a drag is let go on, one alone and one in a zone that takes files, and what each
// holds after (test/drag_out.py; T3172).
import { useState, type FC } from "react";
import { render, type Dropped } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextInput } from "../../src/index.ts";

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-8
  p-2
  w-full
  h-full
  bg-surface-1
`;

const Narrow = tiwi.view`
  w-48
`;

const Said = tiwi.text`
  text-primary
`;

//
// Component.
//

const App: FC = () => {
  const [alone, setAlone] = useState("");
  const [held, setHeld] = useState("");
  const [got, setGot] = useState<readonly Dropped[]>([]);
  return (
    <Page>
      <Narrow>
        <TextInput label="Alone" testID="alone" value={alone} spelling="off" onChange={setAlone} />
      </Narrow>
      <Narrow takes={["files"]} onDrop={dropped => setGot(was => [...was, dropped])}>
        <TextInput label="Held" testID="held" value={held} spelling="off" onChange={setHeld} />
      </Narrow>
      <Said testID="said">{`said ${JSON.stringify({ alone: alone.slice(0, 200), held: held.slice(0, 200), got: got.map(d => d.files?.length ?? 0) })}`}</Said>
    </Page>
  );
};

render(<App />);
