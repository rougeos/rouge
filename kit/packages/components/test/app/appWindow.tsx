// The app's own window without its title bar (WindowFrame's `isAppWindow`, T175), for the macOS
// check (apps/tasks/test/mac_window.py): a toolbar with a button that counts its presses and a
// search field, and in the content a switch between the toolbar's control sizes, so one window
// shows where the window's own controls go at each size.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { squarePen } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { IconButton, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame, type ControlSize } from "../../src/index.ts";

//
// Constants.
//

const SIZES: { value: ControlSize; label: string }[] = [
  { value: "small", label: "Small" },
  { value: "regular", label: "Regular" },
  { value: "large", label: "Large" },
];

//
// Style.
//

const Body = tiwi.view`
  flex
  flex-col
  gap-3
  p-4
`;

// The search field's width in a toolbar, as an app gives it (Toolbar.canvas.tsx): without it the
// field takes the bar's free space, and the bar's draggable part is only the strips around it.
const SearchBox = tiwi.view`
  w-[180px]
  shrink
`;

// The material check's panel (material.py, APP_WINDOW_LAYOUT=jump): a part of the window that
// is the material, over the content, which jumps 200 points at each press of the bar's button.
const JumpLeft = tiwi.view`
  absolute
  left-[40px]
  top-[150px]
  w-[200px]
  h-[120px]
  bg-chrome
  translucent:bg-material
`;

const JumpRight = tiwi.view`
  absolute
  left-[240px]
  top-[150px]
  w-[200px]
  h-[120px]
  bg-chrome
  translucent:bg-material
`;

const Readout = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

// A check's choice (material.py): the divided layout, whose frame is not the window's material;
// `jump`, the same with a panel of material that jumps.
const MODE = process.env.APP_WINDOW_LAYOUT ?? "unified";
const LAYOUT = MODE === "divided" || MODE === "jump" ? "divided" : "unified";

const AppWindow: FC = () => {
  const [size, setSize] = useState<ControlSize>("large");
  const [presses, setPresses] = useState(0);
  const [search, setSearch] = useState("");

  return (
    <WindowFrame title="Window" isAppWindow layout={LAYOUT} toolbarSize={size} testID="win"
      toolbar={
        <Toolbar label="Window" testID="win-toolbar">
          <IconButton icon={squarePen} label="New" onPress={() => setPresses((n) => n + 1)} testID="win-new" />
          <ToolbarTitle title="Window" testID="win-title" />
          <ToolbarSpace />
          <SearchBox role="none"><SearchField value={search} onChange={setSearch} testID="win-search" /></SearchBox>
        </Toolbar>
      }>
      <WindowContent isAlone testID="win-content">
        <Body role="none">
          <SegmentedControl label="Toolbar size" options={SIZES} value={size} onChange={setSize} testID="win-size" />
          <Readout role="status" testID="win-presses" aria-label={`presses=${presses}`}>{`presses=${presses}`}</Readout>
          <Readout role="status" testID="win-searched" aria-label={`search=${search}`}>{`search=${search}`}</Readout>
        </Body>
        {MODE === "jump" && (presses % 2 === 0 ? <JumpLeft isWindowMaterial testID="jump" /> : <JumpRight isWindowMaterial testID="jump" />)}
      </WindowContent>
    </WindowFrame>
  );
};

render(<AppWindow />);
