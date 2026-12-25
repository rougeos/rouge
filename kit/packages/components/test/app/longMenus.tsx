// T1543, a trial that never lands: a menu of 60 items and a select of 60 options whose chosen one
// is the 40th, in a window 300 points high (test/long_menus.py).
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, Select } from "../../src/index.ts";

//
// Constants.
//

const ITEMS = Array.from({ length: 60 }, (_, i) => ({ value: `v${i + 1}`, label: `Item ${i + 1}` }));

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-row
  items-center
  justify-between
  w-full
  h-full
  p-3
  bg-surface-1
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const [picked, setPicked] = useState("none");
  return (
    <Page>
      <Menu testID="long" label="Long" entries={ITEMS} onAction={setPicked} trigger={<Button>Long</Button>} />
      <Readout testID="out-picked" role="status" aria-label={`out-picked=${picked}`}>{`picked=${picked}`}</Readout>
      <Select label="Pick" options={ITEMS} defaultValue="v40" width={120} onChange={setPicked} testID="pick" />
    </Page>
  );
};

render(<App />);
