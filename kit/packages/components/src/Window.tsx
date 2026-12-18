// The window frame (D62): ours, in the manner of the macOS frame. Three window controls at the
// top left in the accent colour, each a step lower in brightness so they can be told apart, their
// glyphs shown while the pointer is over the group (as on macOS; the one hover change we make,
// since the glyphs are how the controls are named); a centred title; an optional toolbar area
// that joins the title bar; active and inactive states; continuous corners and the window shadow.
// It draws a frame only: moving, resizing and stacking windows are the window manager's.
//
// Values that are ours, to judge in the canvas: controls 12 px, 8 px apart, in a 38 px title bar,
// the first one's centre on the corner's diagonal, as far from the left edge as from the top (19
// px). With a toolbar, the bar is as tall as its controls plus the toolbar inset (8) above and
// below, the inset its last control keeps from the window's end edge and the unified card from the
// window's edges (owner, 2026-12-18, T126: "the same space above and below the controls that we
// have on the sides"): 44 with the toolbar's large controls (28), 40 with regular ones
// (`toolbarSize`); the lights stay centred on the controls and on the diagonal (22, or 20). The
// accent itself, then the accent
// under black at 18% and 34% (derived from the accent token, so a configured accent reaches
// them); inactive controls fill-4; the window radius (`rounded-window`, 18: macOS 27's corner,
// measured; tokens.md, "Corners") continuous; a 0.5 px line-2 hairline; the dialog
// shadow when active, a softer one when inactive. Each control answers presses in a 20 px square
// around its 12 px light. The controls are not Tab stops (as on macOS); assistive technology
// reaches them as buttons. Zoom's glyph is the plus, as classic macOS drew zoom (the diagonal
// arrows are full screen).
//
// Two layouts (`layout`): `divided`, a title or tool bar over the content with a line between
// them, an app's sidebar beside it on its own background; and `unified` (T015, after the
// reference app), one background behind the bar and the sidebar (the chrome tone, `bg-chrome`),
// no line under the bar, and the content on a rounded card (`WindowContent`) inset 8 px at the
// right and the bottom (and at the left without a sidebar), its corner concentric with the
// window's: the window radius less the inset, 10 (`rounded-window-card`), with a 0.5 px line-1
// hairline. An app's sidebar asks `useWindowLayout()` whether to draw its own background and edge.
//
// The app's own window (`isAppWindow`): the frame fills the window the platform opened, with no
// edge, corners, shadow or size of its own, and the bar moves the window (`movesWindow`). It
// draws no lights: in a window opened without its title bar (`titleBar: "hidden"`,
// docs/protocol.md, "The window's title bar"), the window's own controls (macOS's three buttons)
// are placed where the drawn lights would be, the first one's start edge and their center line
// the drawn lights' (barMetrics, for every toolbar size), and the bar leaves their room, as wide
// as they are (`windowControls`); where the window has none over the content (its title bar is
// the platform's, full screen, Linux until our compositor draws such a window's frame), the room
// goes and the bar starts 12 in, as a bar with no controls at its start does.
import { createContext, useContext, useState, type ReactNode } from "react";
import type { TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { x, minus, plus } from "@rouge-kit/icons";
import { Icon } from "./icon.tsx";
import { strings } from "./strings.ts";
import { TOOLBAR_SIZE, ToolbarSizeContext, useMetrics, type ControlSize } from "./scale.ts";

// The shadow is on an outer box: the frame clips its content, and a clipped box clips its shadow.
// The frame's hairline edge is a ring: drawn on the edge, taking no room (a border would inset
// the content by half a point). The bar's separator is a border, so the bar adds a point above
// to keep its controls and title centred on the whole bar.
// The window's own shadow tokens (theme.css), each with its dark value: in dark, on the model of a
// macOS window, a dark outline outside the edge and a stronger lift (T127, T142).
const Shadow = tiwi.view`rounded-window corner-continuous ${{ active: "shadow-window", inactive: "shadow-window-inactive" }}`;
// Unified, the frame's background is the chrome tone (`bg-chrome`: darker than the card in
// light, where the reference app's bar and sidebar sit on a translucent gray material we do not
// have yet); `surface-3` is a lighter alternative, for the canvas's comparison only.
const Frame = tiwi.view`
  flex flex-col w-full h-full overflow-hidden
  ${{
    layout: { divided: "bg-surface-1", unified: "bg-chrome", "unified-surface-3": "bg-surface-3", "unified-material": "" },
    edge: "rounded-window corner-continuous ring-[0.5px] ring-line-2",
    $defaultVariants: { layout: "divided" },
  }}
`;
// The first light's centre is the controls' start padding + 6 (the group's -4 margin, then half
// its 20 px hit area): 13 puts it 19 from the start in the 38 px bar; with a toolbar the padding
// is set from the bar's height (barMetrics), so the light sits as far from the start as from the
// top. Unified, the bar has no line and no background of its own: the frame's shows through it.
// Divided, its line is under the bar's height; without a toolbar the bar adds a point above to
// keep the title centred on the whole bar, line included. With the controls at the end
// (`controls`), the padding mirrors with them.
const Bar = tiwi.view`
  flex flex-row items-center shrink-0 gap-3
  ${{
    title: "h-[38px]",
    pad: { "no-start": "ps-[13px] pe-3", "no-end": "ps-3 pe-[13px]", yes: "" },
    layout: { divided: "border-b border-line-0 bg-surface-2", unified: "" },
    nudge: "pt-px",
    $defaultVariants: { pad: "no-start", layout: "divided" },
  }}
`;

/** The toolbar inset: the space above and below a toolbar's controls, between its last control
 *  and the window's end edge, and round the unified layout's card (`me-2 mb-2`, Content below). */
export const TOOLBAR_INSET = 8;

/** Where a bar starts its content when no controls are at its start (the app's own window, whose
 *  title bar is the platform's or which is in full screen): the bar's gap. */
const APP_BAR_START = 12;

// The room of the window's own controls in the app's own window: as wide as they are, set by the
// window, or none.
const ControlsRoom = tiwi.view`
  shrink-0
  self-stretch
`;

/** The bar of a window whose toolbar controls are `controlHeight` tall: its height (above the
 *  divided layout's line), and the window lights' centre from the top and from the start edge. */
export function barMetrics(controlHeight: number) {
  const height = controlHeight + 2 * TOOLBAR_INSET;
  return { height, lightCentre: height / 2 };
}
// The content: divided, the rest of the window; unified, a card inset from the window's edges,
// its edge a 0.5 px line-1 hairline (a ring, taking no room) unless a preview leaves it out.
const Content = tiwi.view`
  flex flex-col grow min-w-0 min-h-0
  ${{
    layout: { divided: "bg-surface-1", unified: "me-2 mb-2 rounded-window-card corner-continuous bg-surface-1 overflow-hidden" },
    line: "ring-[0.5px] ring-line-1",
    alone: "ms-2",
    $defaultVariants: { layout: "divided" },
  }}
`;

/** Previews only, for the canvas's comparison of the unified layout's tone: the window's
 *  background on `surface-3` instead of the chrome tone, or the card without its hairline. */
export type WindowChromePreview = "surface-3" | "no-card-line";
const PreviewContext = createContext<WindowChromePreview | undefined>(undefined);

export type WindowLayout = "divided" | "unified";

/** What a desktop that draws its windows itself (the canvas's desktop example; a window
 *  manager's own windows are moved by the window manager) gives the frames inside it: a
 *  material to paint the unified layout's background with (a style: a translucent fill over a
 *  backdrop blur), in place of the chrome tone, and the title bar's pointer press, followed
 *  until release, to move the window by. Nothing by default. */
export interface WindowChrome {
  material?: Record<string, unknown>;
  onBarTrack?: (e: TrackEvent) => void;
}
export const WindowChromeContext = createContext<WindowChrome>({});
const LayoutContext = createContext<WindowLayout>("divided");
const CardContext = createContext(false);

/** The layout of the window this is in (`divided` outside any). An app's sidebar draws its own
 *  background and edge only when divided. */
export function useWindowLayout(): WindowLayout {
  return useContext(LayoutContext);
}

/** Whether this is inside the unified layout's rounded card: a list that may reach the card's
 *  corners keeps its scroll bar clear of them at the ends that meet them (4.5 pt for the card's
 *  10 px corner, docs/scrolling.md, "The corner's clearance"; the table, under its header, at its
 *  bottom only: `scroll-bar-inset-b-[4.5px]`). */
export function useInWindowCard(): boolean {
  return useContext(CardContext);
}

/** The window's content area. In the unified layout, the rounded card; `alone` when no sidebar
 *  is beside it, so it is inset at the left as well. */
export function WindowContent({ children, alone = false, testID }: { children?: ReactNode; alone?: boolean; testID?: string }) {
  const layout = useWindowLayout();
  const preview = useContext(PreviewContext);
  return (
    <Content role="none" $layout={layout} $line={layout === "unified" && preview !== "no-card-line"} $alone={alone && layout === "unified"} testID={testID}>
      <CardContext.Provider value={layout === "unified"}>{children}</CardContext.Provider>
    </Content>
  );
}
const Title = tiwi.text`text-xs font-semibold text-primary truncate min-w-0 shrink ${{ inactive: "text-tertiary" }}`;
// The hit area: a 20 px square, transparent, around the light.
// The light has a hairline edge, so that it stands off the title bar whatever the accent and the
// display (owner, 2026-12-18, T124, chosen from a canvas entry since removed).
const Hit = tiwi.view`flex items-center justify-center size-5`;
const Light = tiwi.view`
  flex items-center justify-center size-3 rounded-full bg-accent text-black/55 active:bg-accent-active
  border-hairline border-line-2
  ${{ inactive: "bg-fill-4 active:bg-fill-4" }}
`;
// A step lower in brightness: the accent under black.
const Dim = tiwi.view`absolute inset-0 rounded-full ${{ step: { one: "bg-black/18", two: "bg-black/34" } }}`;

export interface WindowFrameProps {
  title: string;
  /** The window has focus. Default: true. */
  active?: boolean;
  /** The toolbar area, joined with the title bar: a <Toolbar> (Toolbar.tsx), which then shows the
   *  title itself (ToolbarTitle); `title` stays the window's accessible name. */
  toolbar?: ReactNode;
  children?: ReactNode;
  onClose?: () => void;
  onMinimize?: () => void;
  onZoom?: () => void;
  /** Previews only: show the glyphs, as when the pointer is over the controls. */
  showGlyphs?: boolean;
  /** The frame is the app's own window, filling it (see the top of this file): no drawn edge,
   *  shadow or size, no drawn lights, the window's own controls in their place, and a bar that
   *  moves the window. `active`, `width`, `height`, `controls` and the handlers of the drawn
   *  lights are for drawn frames only. */
  readonly isAppWindow?: boolean;
  /** Where the window controls sit: at the top start (the default, as on macOS) or at the top
   *  end, mirrored in order as well (close outermost), as a taskbar layout puts them. The title
   *  stays centred on the window either way. */
  controls?: "start" | "end";
  /** A row of menus under the title bar (a layout with menus in the window rather than in a
   *  global bar). None by default. */
  menuBar?: ReactNode;
  /** `divided` (the default): a line under the bar, the content on the window's own background.
   *  `unified`: one background behind the bar and an app's sidebar, no line, the content on a
   *  rounded card (`WindowContent`). */
  layout?: WindowLayout;
  /** Previews only: an alternative tone for the unified layout (WindowChromePreview). */
  chromePreview?: WindowChromePreview;
  /** The size of the toolbar's controls that are given none, and so the bar's height (the
   *  controls plus the toolbar inset above and below). Default: TOOLBAR_SIZE (large). */
  toolbarSize?: ControlSize;
  width?: number;
  height?: number;
  testID?: string;
  /** The announced names of the controls and their group (strings.ts holds the English defaults). */
  closeLabel?: string;
  minimizeLabel?: string;
  zoomLabel?: string;
  controlsLabel?: string;
}

export function WindowFrame({ title, active = true, toolbar, children, onClose, onMinimize, onZoom, showGlyphs, isAppWindow, controls = "start", menuBar, layout = "divided", chromePreview, toolbarSize = TOOLBAR_SIZE, width = 480, height = 320, testID, closeLabel = strings.close, minimizeLabel = strings.minimize, zoomLabel = strings.zoom, controlsLabel = strings.windowControls }: WindowFrameProps) {
  const [over, setOver] = useState(false);
  const chrome = useContext(WindowChromeContext);
  const material = layout === "unified" && !chromePreview ? chrome.material : undefined;
  const glyphs = over || !!showGlyphs;
  const bar = barMetrics(useMetrics(toolbarSize).height);
  // With a toolbar: as tall as the controls and the inset above and below them (the divided
  // layout's line under that), the lights' padding putting the first one's centre on the
  // diagonal, the inset at the other end. pl and pr are the core's padding names (D75).
  // The first light's start edge: the padding, less the group's margin, plus the hit area's
  // margin round the light (13 in the 38 px bar; with a toolbar, the padding).
  const lightStart = toolbar ? bar.lightCentre - 6 : 13;
  const barStyle = isAppWindow && toolbar
    ? { h: bar.height + (layout === "divided" ? 1 : 0), pl: APP_BAR_START, pr: TOOLBAR_INSET }
    : toolbar
    ? { h: bar.height + (layout === "divided" ? 1 : 0), ...(controls === "start" ? { pl: bar.lightCentre - 6, pr: TOOLBAR_INSET } : { pl: TOOLBAR_INSET, pr: bar.lightCentre - 6 }) }
    : undefined;
  const light = (kind: "close" | "minimize" | "zoom", label: string, icon: typeof x, onPress?: () => void) => {
    const off = !active && !glyphs;
    return (
      <Hit role="button" aria-label={label} focusable={false} onPress={onPress} testID={testID && `${testID}-${kind}`}>
        <Light $inactive={off}>
          {!off && kind !== "close" ? <Dim $step={kind === "minimize" ? "one" : "two"} /> : null}
          {glyphs ? <Icon icon={icon} size={8} stroke={3.5} /> : null}
        </Light>
      </Hit>
    );
  };
  // Close outermost: first at the start, last at the end.
  const order = [light("close", closeLabel, x, onClose), light("minimize", minimizeLabel, minus, onMinimize), light("zoom", zoomLabel, plus, onZoom)];
  const lights = isAppWindow ? (
    // The window's own controls, where the drawn lights would be: their start edge and center
    // line, from the window's top-start corner, which the bar's is.
    <ControlsRoom role="none" windowControls={{ start: lightStart, center: toolbar ? bar.lightCentre : 19 }}
      style={{ ml: lightStart - (toolbar ? APP_BAR_START : 13) }} testID={testID && `${testID}-controls`} />
  ) : (
    <view className="flex flex-row items-center shrink-0 -mx-1" onHoverChange={setOver} role="group" aria-label={controlsLabel}>
      {controls === "end" ? order.reverse() : order}
    </view>
  );
  // The app's own window keeps its controls at the start, where the platform puts them.
  const at = isAppWindow ? "start" : controls;
  const frame = (
    <Frame role="window" aria-label={title} testID={testID} inactive={isAppWindow ? undefined : !active} $edge={!isAppWindow} $layout={material ? "unified-material" : layout === "unified" && chromePreview === "surface-3" ? "unified-surface-3" : layout} style={material}>
      <Bar $title={!toolbar} $pad={toolbar ? "yes" : `no-${at}`} $layout={layout} $nudge={!toolbar && layout === "divided"} style={barStyle} onTrack={chrome.onBarTrack} movesWindow={isAppWindow}>
        {/* The controls' corner is physical, a design choice (D62), not a reading direction:
            when right to left is mapped (Q86), this row must keep them where `controls` says. */}
        {at === "start" ? lights : null}
        {toolbar ? (
          <ToolbarSizeContext.Provider value={toolbarSize}>
            <view className="flex flex-row items-center flex-1 min-w-0 h-full">{toolbar}</view>
          </ToolbarSizeContext.Provider>
        ) : (
          <>
            {/* Centred on the window while it fits: the spacer on the side away from the
                controls starts as wide as they are (52 + the bar gap), and gives that room up
                first (shrink-100) when the title is long, so a long title runs to the window's
                edge before it is cut. */}
            <view className="flex-1 min-w-0" />
            {at === "end" ? <view className="w-[52px] shrink-100 min-w-0" /> : null}
            <Title $inactive={!isAppWindow && !active}>{title}</Title>
            {at === "start" ? <view className="w-[52px] shrink-100 min-w-0" /> : null}
            <view className="flex-1 min-w-0" />
          </>
        )}
        {at === "end" ? lights : null}
      </Bar>
      {menuBar}
      <LayoutContext.Provider value={layout}>
        <PreviewContext.Provider value={chromePreview}>
          <view className="flex-1 min-h-0">{children}</view>
        </PreviewContext.Provider>
      </LayoutContext.Provider>
    </Frame>
  );
  return isAppWindow ? frame : (
    <Shadow $active={active} $inactive={!active} style={{ w: width, h: height }}>{frame}</Shadow>
  );
}
