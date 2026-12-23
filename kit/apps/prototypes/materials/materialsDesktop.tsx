// The desktop example of the Materials group (T115): two windows over a wallpaper with detail,
// under a menu bar and over a dock. The windows move by their title bars, over the wallpaper and
// over each other, and the one pressed comes to the front, as a window manager would do it; here
// the example does it itself. Each window's background outside its content (the title bar, the
// toolbar, the sidebar, the frame around the content) is a translucent material over a blur of
// what is behind the window; the content stays opaque. The material is the theme's (T061); the
// control in the menu bar sets the windows opaque instead (the chrome tone), as a real window is
// drawn until the compositor blurs behind windows (T530). A palette at the top end switches how selected rows are
// drawn in the windows' lists, tables and sidebars (look-choices.ts; Today by default).
//
// Each window is a `Draggable` whose handle is its title bar (docs/drags.md): the interface thread
// draws it at the pointer, below the menu bar, in the frame of each move, and this code places it
// there a trip later.
import { useRef, useState, type FC, type ReactNode, type RefObject } from "react";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Draggable, SegmentedControl, WindowChromeContext } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { BarFrame } from "../desktop/screen-corners.ts";
import { MATERIAL } from "./material.ts";
import { Poster } from "./poster.tsx";
import { Looks } from "./looks.tsx";
import { LookSwitches } from "./lookSwitches.tsx";
import {
  CHROME_CHOICES, DESKTOP_H, DESKTOP_W, MENU_H, chromeMaterial, useDesktopSwitches,
  type ChromeChoice, type DesktopSwitches, type Place, type WindowId, type WindowPlaces,
} from "./desktop.ts";

//
// Constants.
//

const LOOKS_W = 268;
const START: Record<WindowId, Place> = { files: [60, 70], messages: [440, 250] };

//
// Props.
//

/** The desktop; `bar` is the menu bar's and the dock's paint (the entry's knobs). `answerMs`,
 *  for the behaviour test only: each move of a drag holds the app's thread that long before it
 *  answers, as a busy app would, so the test sees the window still land where the pointer is.
 *  `hasPlainChrome`, for the drag bench only: the windows' opaque chrome tone, as a baseline.
 *  `switches`: the material's and the selection's state, held by the caller, so
 *  that a desktop drawn again from scratch (a new case of the screen corners, cornersDesktop.tsx) keeps
 *  them. `hasDragLimits` false, for the behaviour test only, leaves out the declared limit below
 *  the menu bar, which this code then keeps itself, so the test sees the app's placement win. */
interface MaterialsDesktopProps {
  readonly bar?: Record<string, unknown>;
  readonly initialChrome?: ChromeChoice;
  readonly answerMs?: number;
  readonly hasPlainChrome?: boolean;
  /** Where the menu bar sits, how far its items stand from its ends and how it looks (T133,
   *  desktop/screen-corners.ts: a screen with rounded corners); without it, across the top, 28 pt,
   *  items 16 pt from the ends. */
  readonly barFrame?: BarFrame;
  readonly windows?: WindowPlaces;
  readonly switches?: DesktopSwitches;
  readonly hasDragLimits?: boolean;
}

//
// Style.
//

const DockTile = tiwi.view`
  flex
  items-center
  justify-center
  size-12
  rounded-xl
  corner-continuous

  ${{
    hue: {
      blue: "bg-[#3b82c4]",
      green: "bg-[#3faa5a]",
      orange: "bg-orange-400",
      violet: "bg-violet-500",
    },
  }}
`;

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

// With the black bar, the wallpaper and the windows in an area of their own under it, its corners
// rounded (the radius in style).
const Area = tiwi.view`
  overflow-hidden
  corner-continuous
`;

// The menu bar with a frame (BarFrame): its padding from the frame; floating, a hairline all round
// (line-2, as a window's edge: line-1 hardly shows over the material); black, a band with the
// dark appearance's inks (white at 90% and 58%) and no hairline.
// `full`: no frame, across the top; `edge`: a frame, the bar as today.
const MenuBar = tiwi.view`
  flex
  flex-row
  items-center
  gap-4

  ${{
    look: {
      full: `
        px-4
        border-b-hairline
        border-line-1
      `,
      edge: `
        border-b-hairline
        border-line-1
      `,
      strip: `
        border-hairline
        border-line-2
        corner-continuous
      `,
      black: "bg-black",
    },
  }}
`;

const AppName = tiwi.text`
  text-[13px]
  font-semibold

  ${{
    ink: {
      primary: "text-primary",
      white: "text-white/90",
    },
  }}
`;

const MenuTitle = tiwi.text`
  text-[13px]

  ${{
    ink: {
      primary: "text-primary",
      white: "text-white/90",
    },
  }}
`;

const Spacer = tiwi.view`
  grow
`;

const ControlLabel = tiwi.text`
  text-xs
  text-secondary
`;

const LooksPanel = tiwi.view`
  flex
  flex-col
  px-3
  py-2.5
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
`;

const ChromeBox = tiwi.view`
  flex
  flex-col
  gap-1
  pb-2
`;

const Dock = tiwi.view`
  flex
  flex-row
  items-end
  gap-1.5
  p-1.5
  rounded-[18px]
  corner-continuous
  border-hairline
  border-line-1
`;

//
// Component.
//

export const MaterialsDesktop: FC<MaterialsDesktopProps> = props => {
  const {
    bar = MATERIAL, initialChrome = "material", answerMs = 0, hasPlainChrome = false, barFrame, windows, switches,
    hasDragLimits = true,
  } = props;
  const start: Record<WindowId, Place> = { files: windows?.files?.at ?? START.files, messages: windows?.messages?.at ?? START.messages };
  const [places, setPlaces] = useState(start);
  const barBottom = barFrame ? barFrame.y + barFrame.h : MENU_H;
  const isBlack = barFrame?.look === "black";
  // The black bar's area: what is under the bar, clipped to the area's rounded corners, in the
  // desktop's own coordinates.
  const inArea = (node: ReactNode) => !isBlack ? node : (
    <Area testID="mat-area" style={{ abs: [0, barBottom], w: DESKTOP_W, h: DESKTOP_H - barBottom, radius: barFrame!.area }}>
      <view style={{ abs: [0, -barBottom], w: DESKTOP_W, h: DESKTOP_H }}>{node}</view>
    </Area>
  );
  // Back to front: the last is in front, and has the focus.
  const [order, setOrder] = useState<WindowId[]>(["files", "messages"]);
  const bars: Record<WindowId, RefObject<HostNode | null>> = { files: useRef(null), messages: useRef(null) };
  const own = useDesktopSwitches(initialChrome);
  const { chrome, setChrome, looks } = switches ?? own;
  // `hasPlainChrome`, for the drag bench only: the frames' own opaque chrome, no material.
  const paint = hasPlainChrome ? undefined : chromeMaterial(chrome);

  const drag = (id: WindowId) => (e: DragEvent) => {
    if (e.phase === "down") {
      setOrder((o) => [...o.filter((w) => w !== id), id]);
      return;
    }
    if (answerMs > 0) { const end = Date.now() + answerMs; while (Date.now() < end) { /* busy */ } }
    const [x, y] = e.placed;
    setPlaces((all) => ({ ...all, [id]: [x, hasDragLimits ? y : Math.max(barBottom, y)] }));
  };

  const front = order[order.length - 1];
  const win = (id: WindowId) => (
    <Draggable key={id} testID={`mat-desk-${id}-place`} place={places[id]} handle={bars[id]}
      constraints={hasDragLimits ? [within({ y: [barBottom, undefined] })] : []} onDrag={drag(id)}>
      <WindowChromeContext.Provider value={{ material: paint, barRef: bars[id] }}>
        {id === "files"
          ? <Files width={windows?.files?.w ?? 760} height={windows?.files?.h ?? 460} isActive={front === "files"} testID="mat-desk-files" />
          : <Messages start={4} width={windows?.messages?.w ?? 700} height={windows?.messages?.h ?? 480} isActive={front === "messages"} testID="mat-desk-messages" />}
      </WindowChromeContext.Provider>
    </Draggable>
  );

  return (
    <Screen style={{ w: DESKTOP_W, h: DESKTOP_H }}>
      {inArea(<>
        <Poster w={DESKTOP_W} h={DESKTOP_H} seed={8} label="" />
        <Looks looks={looks}>{order.map(win)}</Looks>
      </>)}
      <MenuBar testID="mat-menubar" $look={!barFrame ? "full" : barFrame.look === "plain" ? "edge" : barFrame.look}
        style={barFrame ? { abs: [barFrame.x, barFrame.y], w: barFrame.w, h: barFrame.h, pl: barFrame.ps, pr: barFrame.pe, radius: barFrame.radius, ...(isBlack ? {} : bar) } : { abs: [0, 0], w: DESKTOP_W, h: MENU_H, ...bar }}>
        <AppName $ink={isBlack ? "white" : "primary"}>{front === "files" ? "Files" : "Messages"}</AppName>
        {["File", "Edit", "View", "Window", "Help"].map((m) => <MenuTitle key={m} $ink={isBlack ? "white" : "primary"}>{m}</MenuTitle>)}
        <Spacer />
        {isBlack ? null : <>
          <ControlLabel>Window material</ControlLabel>
          <SegmentedControl options={CHROME_CHOICES} value={chrome} onChange={setChrome} label="Window material" size="small" testID="mat-desk-chrome" />
        </>}
      </MenuBar>
      {/* T127's selection switches, over the wallpaper at the top end, clear of both windows. */}
      <LooksPanel testID="mat-desk-looks" style={{ abs: [DESKTOP_W - 12 - LOOKS_W, barBottom + 12], w: LOOKS_W, ...bar }}>
        {/* With the black bar (T133) the window material's control is here, not on the band: the
            control has no ink for a black band in the light appearance. */}
        {isBlack ? (
          <ChromeBox>
            <ControlLabel>Window material</ControlLabel>
            <SegmentedControl options={CHROME_CHOICES} value={chrome} onChange={setChrome} label="Window material" size="small" testID="mat-desk-chrome" />
          </ChromeBox>
        ) : null}
        <LookSwitches looks={looks} testID="mat-desk-looks" />
      </LooksPanel>
      <Dock testID="mat-dock" style={{ abs: [470, 680], ...bar }}>
        <DockTile $hue="blue" /><DockTile $hue="green" /><DockTile $hue="orange" /><DockTile $hue="violet" />
      </Dock>
    </Screen>
  );
};
