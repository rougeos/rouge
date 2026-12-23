// The app window of appWindow.tsx with a stall box in its content, whose press makes the app work
// for 150 ms (test/held_bar.py; T444): a drag of the bar made right after it comes while the app
// has an answer outstanding. The box counts its presses.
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

const STALL_MS = 150;

//
// Style.
//

const Stall = tiwi.view`
  w-24
  h-6
  rounded-md
  bg-fill-3
`;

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

const Readout = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const AppWindow: FC = () => {
  const [size, setSize] = useState<ControlSize>("large");
  const [stalls, setStalls] = useState(0);
  const onStall = () => {
    const until = performance.now() + STALL_MS;
    while (performance.now() < until) {
      // The app's work before it answers.
    }
    setStalls((n) => n + 1);
  };
  const [presses, setPresses] = useState(0);
  const [search, setSearch] = useState("");

  return (
    <WindowFrame title="Window" isAppWindow layout="unified" toolbarSize={size} testID="win"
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
          <Stall testID="win-stall" role="button" aria-label="Stall" onPress={onStall} />
          <Readout role="status" testID="win-stalls" aria-label={`stalls=${stalls}`}>{`stalls=${stalls}`}</Readout>
        </Body>
      </WindowContent>
    </WindowFrame>
  );
};

render(<AppWindow />);
