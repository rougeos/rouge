// Menus and lists longer than the room a 400x300 window leaves them (test/long_menus.py, T1543): a
// menu of 60 items, the third with a submenu of 40 and the fiftieth a name of its own, a select of
// 60 options whose chosen one is the 40th, and a menu of three, which fits.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, Select, type MenuEntry } from "../../src/index.ts";

//
// Constants.
//

const SUB = Array.from({ length: 40 }, (_, i) => ({ value: `u${i + 1}`, label: `Sub ${i + 1}` }));
const ITEMS: MenuEntry[] = Array.from({ length: 60 }, (_, i) => ({
  value: `v${i + 1}`,
  label: i === 49 ? "Zebra" : `Item ${i + 1}`,
  ...(i === 2 ? { submenu: SUB } : {}),
}));
const OPTIONS = Array.from({ length: 60 }, (_, i) => ({ value: `v${i + 1}`, label: `Item ${i + 1}` }));
const SHORT = [{ value: "s1", label: "One" }, { value: "s2", label: "Two" }, { value: "s3", label: "Three" }];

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
      <Select label="Pick" options={OPTIONS} defaultValue="v40" width={100} onChange={setPicked} testID="pick" />
      <Menu testID="short" label="Short" entries={SHORT} onAction={setPicked} trigger={<Button>Short</Button>} />
      <Readout testID="out-picked" role="status" aria-label={`out-picked=${picked}`}>{picked}</Readout>
    </Page>
  );
};

render(<App />);
