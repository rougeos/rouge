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
// short title bar (`titleBarSize`) is the desktop's own, over an app that has no frame of ours: 32
// px, the first light's centre 16 from both edges (owner, 2026-12-28, T828). The controls' colours
// are the accent itself, then the accent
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
// no line under the bar, and the content on a rounded card (windowContent.tsx). An app's sidebar
// asks `useWindowLayout()` (window-context.ts) whether to draw its own background and edge.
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
import { tiwi } from "@rouge-kit/style";
import { useContext, useState, type FC, type ReactNode } from "react";
import { OnMaterial } from "./material-context.ts";
import { TOOLBAR_SIZE, ToolbarSizeContext, useMetrics, type ControlSize } from "./scale.ts";
import {
  AppWindowContext, barMetrics, TITLE_BALANCE, TITLE_BAR_HEIGHT, TOOLBAR_INSET, WINDOW_LIGHT, WINDOW_RADIUS, WindowChromeContext,
  WindowChromePreviewContext, WindowControlsContext, WindowLayoutContext, type TitleBarSize, type WindowChromePreview, type WindowLayout,
} from "./window-context.ts";
import { WindowControl } from "./windowControl.tsx";
import { WindowTitleRow } from "./windowTitleRow.tsx";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

/** Where a bar starts its content when no controls are at its start (the app's own window, whose
 *  title bar is the platform's or which is in full screen): as far as the last control is from
 *  the end. */
const APP_BAR_START = TOOLBAR_INSET;

//
// Props.
//

interface WindowFrameBaseProps {
  readonly title: Text;
  /** The window has focus. Default: true. */
  readonly isActive?: boolean;
  /** The frame is the app's own window, filling it (see the top of this file): no drawn edge,
   *  shadow or size, no drawn lights, the window's own controls in their place, and a bar that
   *  moves the window. `isActive`, `isClosable`, `isMinimizable`, `width`, `height`, `controls`
   *  and the handlers of the drawn lights are for drawn frames only. */
  readonly isAppWindow?: boolean;
  /** The window may be closed; default true. False: its close control is drawn disabled and takes no
   *  press. For a drawn frame; the app's own window says it on its `<Window>`, and its controls
   *  follow. */
  readonly isClosable?: boolean;
  /** The window may be minimized; default true, as `isClosable`. */
  readonly isMinimizable?: boolean;
  /** Previews only: show the glyphs, as when the pointer is over the controls. */
  readonly shouldShowGlyphs?: boolean;
  /** `divided` (the default): a line under the bar, the content on the window's own background.
   *  `unified`: one background behind the bar and an app's sidebar, no line, the content on a
   *  rounded card (`WindowContent`). */
  readonly layout?: WindowLayout;
  /** Where the window controls sit: at the top start (the default, as on macOS) or at the top
   *  end, mirrored in order as well (close outermost), as a taskbar layout puts them. The title
   *  stays centred on the window either way. */
  readonly controls?: "start" | "end";
  /** Previews only: an alternative tone for the unified layout (WindowChromePreview). */
  readonly chromePreview?: WindowChromePreview;
  /** The size of the toolbar's controls that are given none, and so the bar's height (the
   *  controls plus the toolbar inset above and below). Default: TOOLBAR_SIZE (large). */
  readonly toolbarSize?: ControlSize;
  /** The title bar's height, without a toolbar. `short` is the bar that the desktop draws over the
   *  window of an app that has no frame of ours; a window of our own keeps `regular`, the default. */
  readonly titleBarSize?: TitleBarSize;
  readonly width?: number;
  readonly height?: number;
  /** The announced names of the controls and their group (defaults: "Close", "Minimize", "Zoom", "Window Controls"). */
  readonly closeLabel?: Text;
  readonly minimizeLabel?: Text;
  readonly zoomLabel?: Text;
  readonly controlsLabel?: Text;
  readonly testID?: string;
  /** A row of menus under the title bar (a layout with menus in the window rather than in a
   *  global bar). None by default. */
  readonly menuBar?: ReactNode;
  readonly children?: ReactNode;
  readonly onClose?: () => void;
  readonly onMinimize?: () => void;
  readonly onZoom?: () => void;
}

/** A window has a toolbar or a header, never both. */
export type WindowFrameProps = WindowFrameBaseProps & (
  | {
    /** The toolbar area, joined with the title bar: a <Toolbar> (toolbar.tsx), which then shows the
     *  title itself (ToolbarTitle); `title` stays the window's accessible name. */
    readonly toolbar?: ReactNode;
    readonly header?: never;
  }
  | {
    /** A <WindowHeader> (windowHeader.tsx), or a component that draws one, in the toolbar's place: a
     *  toolbar whose title is centered on the window. The window's controls are handed to it to lay
     *  out, so anything else put here has none. */
    readonly header?: ReactNode;
    readonly toolbar?: never;
  }
);

//
// Style.
//

// The shadow is on an outer box: the frame clips its content, and a clipped box lost its shadow until
// T1047.
// A window's material (WindowChromeContext) is on that box too, not on the frame: a shadow is kept
// out from under the box that casts it only by that box's own fill, and seen through the frame's
// it darkened the material (T490).
// The window's edge is two lines (T622): a dark one just outside, in the shadow tokens, and a
// light one just inside, the frame's. An app's own window has the inside one from the framework
// where our compositor frames it (crates/backend-rune/src/shape.rs), and none where the platform
// does. The frame's is a ring: drawn on the edge, taking no room (a border would inset
// the content by half a point). The bar's separator is a border, so the bar adds a point above
// to keep its controls and title centred on the whole bar.
// The window's own shadow tokens (theme.css), each with its dark value: in dark, on the model of a
// macOS window, a dark outline outside the edge and a stronger lift (T127, T142).
const Shadow = tiwi.view`
  rounded-window
  corner-continuous

  ${{
    focus: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

// Unified, the frame's background is the chrome tone (`bg-chrome`: the material made opaque, T061),
// and the material itself (`bg-material`, the translucent tint) where the compositor blurs what is
// behind the window (`translucent:`; the app's window marks its frame as the window's material,
// T530); `surface-3` is an alternative, for the canvas's comparison only.
const Frame = tiwi.view`
  flex
  flex-col
  w-full
  h-full
  overflow-hidden

  ${{
    layout: {
      divided: "bg-surface-1",
      unified: `
        bg-chrome
        translucent:bg-material
      `,
      "unified-surface-3": "bg-surface-3",
      "unified-material": "",
    },
    edge: `
      rounded-window
      corner-continuous
      ring-[0.5px]
      ring-window-rim
    `,
    $defaultVariants: {
      layout: "divided",
    },
  }}
`;

// The first light's centre is the controls' start padding + 6 (the group's -4 margin, then half
// its 20 px hit area): 13 puts it 19 from the start in the 38 px bar, and 10 puts it 16 from it in
// the short one; with a toolbar the padding
// is set from the bar's height (barMetrics), so the light sits as far from the start as from the
// top. Unified, the bar has no line and no background of its own: the frame's shows through it.
// Divided, its line is under the bar's height; without a toolbar the bar adds a point above to
// keep the title centred on the whole bar, line included. With the controls at the end
// (`controls`), the padding mirrors with them.
const Bar = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  gap-3

  ${{
    title: {
      regular: "h-[38px]",
      short: "h-8",
    },
    pad: {
      "no-start": `
        ps-[13px]
        pe-3
      `,
      "no-end": `
        ps-3
        pe-[13px]
      `,
      short: "px-2.5",
      yes: "",
    },
    layout: {
      divided: `
        border-b
        border-line-0
        bg-surface-2
      `,
      unified: "",
    },
    nudge: "pt-px",
    $defaultVariants: {
      pad: "no-start",
      layout: "divided",
    },
  }}
`;

// The drawn lights in a header, as far from the bar's end as in any bar (their margin is set in the
// component).
const LightsRoom = tiwi.view`
  flex
  flex-row
  shrink-0
`;

// The room of the window's own controls in the app's own window: as wide as they are, set by the
// window, or none.
const ControlsRoom = tiwi.view`
  shrink-0
  self-stretch
`;

const Lights = tiwi.view`
  flex
  flex-row
  items-center
  shrink-0
  -mx-1
`;

const ToolbarArea = tiwi.view`
  flex
  flex-row
  items-center
  flex-1
  min-w-0
  h-full
`;

const Body = tiwi.view`
  flex-1
  min-h-0
`;

//
// Component.
//

export const WindowFrame: FC<WindowFrameProps> = props => {
  const {
    title, isActive: isGivenActive, isAppWindow, isClosable = true, isMinimizable = true, shouldShowGlyphs, layout = "divided", controls = "start", chromePreview,
    toolbarSize = TOOLBAR_SIZE, titleBarSize = "regular", width = 480, height = 320, closeLabel = t`Close`, minimizeLabel = t`Minimize`,
    zoomLabel = t`Zoom`, controlsLabel = t`Window Controls`, testID, toolbar, header, menuBar, children, onClose: onGivenClose, onMinimize: onGivenMinimize, onZoom,
  } = props;
  const [isOver, setIsOver] = useState(false);
  const chrome = useContext(WindowChromeContext);
  const isActive = isGivenActive ?? chrome.isActive ?? true;
  // The desktop's own win: an app may give its frame a close of its own, for a window alone in a preview.
  const onClose = chrome.onClose ?? onGivenClose;
  const onMinimize = chrome.onMinimize ?? onGivenMinimize;
  const material = layout === "unified" && !chromePreview ? chrome.material : undefined;
  const hasGlyphs = isOver || !!shouldShowGlyphs;
  const bar = barMetrics(useMetrics(toolbarSize).height);
  // Whether the bar holds controls: a toolbar, or a header.
  const hasTools = !!(toolbar || header);
  // With a toolbar: as tall as the controls and the inset above and below them (the divided
  // layout's line under that), the lights' padding putting the first one's centre on the
  // diagonal, the inset at the other end. pl and pr are the core's padding names (D75).
  // The first light's centre, from the top and from the start edge, and its start edge: the
  // padding, less the group's margin, plus the hit area's margin round the light.
  const lightCentre = hasTools ? bar.lightCentre : TITLE_BAR_HEIGHT[titleBarSize] / 2;
  const lightStart = lightCentre - WINDOW_LIGHT / 2;
  // A header lays out the controls itself, between two ends that are equally far from the
  // window's, so that its title is on the window's center.
  const barStyle = header
    ? { h: bar.height + (layout === "divided" ? 1 : 0), pl: TOOLBAR_INSET, pr: TOOLBAR_INSET }
    : isAppWindow && toolbar
    ? { h: bar.height + (layout === "divided" ? 1 : 0), pl: APP_BAR_START, pr: TOOLBAR_INSET }
    : toolbar
    ? { h: bar.height + (layout === "divided" ? 1 : 0), ...(controls === "start" ? { pl: lightStart, pr: TOOLBAR_INSET } : { pl: TOOLBAR_INSET, pr: lightStart }) }
    : undefined;
  const light = (kind: "close" | "minimize" | "zoom", label: Text, onPress?: () => void, isDisabled = false) => (
    <WindowControl key={kind} kind={kind} isDisabled={isDisabled} isOff={!isActive && !hasGlyphs} hasGlyph={hasGlyphs} label={label}
      testID={testID && `${testID}-${kind}`} onPress={onPress} />
  );
  // Close outermost: first at the start, last at the end.
  const order = [light("close", closeLabel, onClose, !isClosable), light("minimize", minimizeLabel, onMinimize, !isMinimizable), light("zoom", zoomLabel, onZoom)];
  const lights = isAppWindow ? (
    // The window's own controls, where the drawn lights would be: their start edge and center
    // line, from the window's top-start corner, which the bar's is.
    <ControlsRoom role="none" windowControls={{ start: lightStart, center: lightCentre }}
      style={{ ml: hasTools ? lightStart - APP_BAR_START : 0 }} testID={testID && `${testID}-controls`} />
  ) : (
    <Lights onHoverChange={setIsOver} role="group" aria-label={controlsLabel}>
      {controls === "end" ? order.reverse() : order}
    </Lights>
  );
  // The app's own window keeps its controls at the start, where the platform puts them.
  const at = isAppWindow ? "start" : controls;
  const frame = (
    <Frame
      role="window"
      aria-label={title}
      testID={testID}
      inactive={isAppWindow ? undefined : !isActive}
      windowRadius={isAppWindow ? WINDOW_RADIUS : undefined}
      isWindowMaterial={isAppWindow && layout === "unified" && !material && !chromePreview}
      $edge={!isAppWindow}
      $layout={material ? "unified-material" : layout === "unified" && chromePreview === "surface-3" ? "unified-surface-3" : layout}
      style={isAppWindow ? material : undefined}
    >
      {/* The unified layout's bar and sidebar are on the window's material (material-context.ts);
          its content card is not (windowContent.tsx). */}
      <OnMaterial.Provider value={layout === "unified"}>
        <Bar $title={hasTools ? undefined : titleBarSize} $pad={hasTools ? "yes" : titleBarSize === "short" ? "short" : `no-${at}`} $layout={layout} $nudge={!hasTools && layout === "divided"} ref={chrome.barRef} style={barStyle} movesWindow={isAppWindow} testID={testID && `${testID}-bar`}>
          {/* The controls' corner is physical, a design choice (D62), not a reading direction:
              when right to left is mapped (Q86), this row must keep them where `controls` says. */}
          {at === "start" && !header ? lights : undefined}
          {header ? (
            <ToolbarSizeContext.Provider value={toolbarSize}>
              <WindowControlsContext.Provider value={{ at, element: isAppWindow ? lights : (
                <LightsRoom role="none" style={at === "start" ? { ml: lightStart - TOOLBAR_INSET } : { mr: lightStart - TOOLBAR_INSET }}>{lights}</LightsRoom>
              ) }}>
                <ToolbarArea>{header}</ToolbarArea>
              </WindowControlsContext.Provider>
            </ToolbarSizeContext.Provider>
          ) : toolbar ? (
            <ToolbarSizeContext.Provider value={toolbarSize}>
              <ToolbarArea>{toolbar}</ToolbarArea>
            </ToolbarSizeContext.Provider>
          ) : (
            <WindowTitleRow title={title} balance={TITLE_BALANCE} controls={at} isInactive={!isAppWindow && !isActive} isForWindowControls={isAppWindow} />
          )}
          {at === "end" && !header ? lights : undefined}
        </Bar>
        {menuBar}
        <WindowLayoutContext.Provider value={layout}>
          <WindowChromePreviewContext.Provider value={chromePreview}>
            <AppWindowContext.Provider value={!!isAppWindow}>
              {/* What a <Window>'s initialContentSize is the size of, when no WindowContent is in it. */}
              <Body isWindowContent={isAppWindow}>{children}</Body>
            </AppWindowContext.Provider>
          </WindowChromePreviewContext.Provider>
        </WindowLayoutContext.Provider>
      </OnMaterial.Provider>
    </Frame>
  );
  return isAppWindow ? frame : (
    <Shadow $focus={isActive ? "active" : "inactive"} style={{ ...material, w: width, h: height }}>{frame}</Shadow>
  );
};
