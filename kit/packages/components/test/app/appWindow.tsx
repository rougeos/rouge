// The app's own window without its title bar (WindowFrame's `isAppWindow`, T175), for the macOS
// check (tools/tasks/test/mac_window.py): a toolbar with a button that counts its presses and a
// search field, and in the content a switch between the toolbar's control sizes, so one window
// shows where the window's own controls go at each size.
import { useState, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { squarePen } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { Column, IconButton, Row, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame, type ControlSize } from "../../src/index.ts";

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

// The material check's window (material.py, APP_WINDOW_LAYOUT=jump): opaque but for a panel of
// material, 200 by 120 points at (40, 195), which jumps 200 points to the right at each press of
// the button and back. The panel lies beside opaque parts, never over one: the compositor's blur
// is behind the whole window, so anything opaque of the window's under the panel would hide it.
const JumpRoot = tiwi(Column)`
  w-full
  h-full
`;

const JumpTop = tiwi(Row)`
  h-[195px]
  items-start
  p-4
  bg-surface-1
`;

const JumpBand = tiwi(Row)`
  h-[120px]
`;

const JumpEdge = tiwi.view`
  w-[40px]
  bg-surface-1
`;

const JumpPanel = tiwi.view`
  w-[200px]
  bg-chrome
  translucent:bg-material
`;

// What pushes the panel in the check's `glide`: wider or narrower on a curve, which the panel
// follows.
const GlideGap = tiwi.view`
  w-[40px]
  bg-surface-1
  transition-all
  duration-500

  ${{
    wide: "w-[240px]",
  }}
`;

const JumpContent = tiwi.view`
  w-[200px]
  bg-surface-1
`;

const JumpRest = tiwi.view`
  flex-1
  bg-surface-1
`;

// The window behind the others in the material check (material.py, APP_WINDOW_LAYOUT=colors): two
// halves of a flat color each, so that what a material in front of it must show is known.
const ColorsRoot = tiwi(Row)`
  w-full
  h-full
`;

const ColorsStart = tiwi.view`
  flex-1
  bg-[#c02040]
`;

const ColorsEnd = tiwi.view`
  flex-1
  bg-[#2040c0]
`;

// How long the kept app's window stays closed before it opens again (KeptWindow).
const REOPEN_MS = 100;

// A window that marks a panel (JumpPanel) and paints nothing else (APP_WINDOW_LAYOUT=bare): the
// framework's own background is beside it.
const BareRoot = tiwi(Column)`
  pl-[40px]
  pt-[195px]
`;

const BarePanel = tiwi(JumpPanel)`
  h-[120px]
`;

const Readout = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

// A check's choice (material.py): the divided layout, whose frame is not the window's material;
// `jump`, the window with a panel of material that jumps (JumpRoot); `glide`, the same moved on a
// curve (GlideGap); `colors`, the window behind
// (ColorsRoot); `bare`, a panel of material and nothing else painted (BareRoot); and shape.py's
// `titled`, the window with its title in the bar and no toolbar.
const MODE = process.env.APP_WINDOW_LAYOUT ?? "unified";
const LAYOUT = MODE === "divided" ? "divided" : "unified";

const AppWindow: FC = () => {
  const [size, setSize] = useState<ControlSize>("large");
  const [presses, setPresses] = useState(0);
  const [search, setSearch] = useState("");

  if (MODE === "titled") return <WindowFrame title="Window" isAppWindow testID="win" />;

  if (MODE === "colors") {
    return (
      <ColorsRoot>
        <ColorsStart />
        <ColorsEnd />
      </ColorsRoot>
    );
  }

  if (MODE === "bare") {
    return (
      <BareRoot>
        <BarePanel isWindowMaterial />
      </BareRoot>
    );
  }

  if (MODE === "glide") {
    return (
      <JumpRoot>
        <JumpTop>
          <IconButton icon={squarePen} label="New" onPress={() => setPresses((n) => n + 1)} testID="win-new" />
        </JumpTop>
        <JumpBand>
          <GlideGap $wide={presses % 2 === 1} />
          <JumpPanel isWindowMaterial testID="jump" />
          <JumpRest />
        </JumpBand>
        <JumpRest />
      </JumpRoot>
    );
  }

  if (MODE === "jump") {
    const isLeft = presses % 2 === 0;
    return (
      <JumpRoot>
        <JumpTop>
          <IconButton icon={squarePen} label="New" onPress={() => setPresses((n) => n + 1)} testID="win-new" />
        </JumpTop>
        <JumpBand>
          <JumpEdge />
          {isLeft ? <JumpPanel isWindowMaterial testID="jump" /> : <JumpContent />}
          {isLeft ? <JumpContent /> : <JumpPanel isWindowMaterial testID="jump" />}
          <JumpRest />
        </JumpBand>
        <JumpRest />
      </JumpRoot>
    );
  }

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
      </WindowContent>
    </WindowFrame>
  );
};

// The window of an app that runs without one, opened again a moment after each close (material.py,
// APP_WINDOW_LAYOUT=kept, started in a folder whose package.json declares `kit.runsWithoutWindow`).
const KeptWindow: FC = () => {
  const [isOpen, setOpen] = useState(true);

  if (!isOpen) return null;

  return (
    <Window
      onClose={() => {
        setOpen(false);
        setTimeout(() => setOpen(true), REOPEN_MS);
      }}
    >
      <AppWindow />
    </Window>
  );
};

render(MODE === "kept" ? <KeptWindow /> : <AppWindow />);
