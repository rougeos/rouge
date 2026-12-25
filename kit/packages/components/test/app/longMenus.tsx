// Menus and lists longer than the room a 400x300 window leaves them (test/long_menus.py, T1543): a
// menu of 60 items, the third with a submenu of 40 and the fiftieth a name of its own, a select of
// 60 options whose chosen one is the 25th, and a menu of eight, which fits. The 60 items are also a
// menu bar's menu at the top of the window, and a context menu's on an area at its bottom.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, ContextMenu, Menu, MenuBar, Select, type MenuEntry } from "../../src/index.ts";
import { LateList } from "./lateList.tsx";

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
const SHORT = Array.from({ length: 8 }, (_, i) => ({ value: `s${i + 1}`, label: `Row ${i + 1}` }));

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

// Out of the row's flow, so that the triggers stay where they are.
const BarAt = tiwi.view`
  absolute
  top-1
  left-3
`;

const AreaAt = tiwi.view`
  absolute
  bottom-1
  left-3
`;

const Area = tiwi.view`
  w-[80px]
  h-[24px]
  bg-surface-2
`;

// Out of the row's flow too.
const LateAt = tiwi.view`
  absolute
  top-1
  right-3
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
      <BarAt>
        <MenuBar testID="bar" menus={[{ title: "Bar", entries: ITEMS }]} title={() => <Button>Bar</Button>} onAction={setPicked} />
      </BarAt>
      <LateAt>
        <LateList />
      </LateAt>
      <AreaAt>
        <ContextMenu testID="ctx" label="Context" entries={ITEMS} onAction={setPicked}>
          <Area />
        </ContextMenu>
      </AreaAt>
      <Menu testID="long" label="Long" entries={ITEMS} onAction={setPicked} trigger={<Button>Long</Button>} />
      {/* Wide, so that no row's text reaches the middle of the list, where the strips' marks are read. */}
      <Select label="Pick" options={OPTIONS} defaultValue="v25" width={220} onChange={setPicked} testID="pick" />
      <Menu testID="short" label="Short" entries={SHORT} onAction={setPicked} trigger={<Button>Short</Button>} />
      <Readout testID="out-picked" role="status" aria-label={`out-picked=${picked}`}>{picked}</Readout>
    </Page>
  );
};

render(<App />);
