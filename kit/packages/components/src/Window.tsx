// The window frame (D62): ours, in the manner of the macOS frame. Three window controls at the
// top left in the accent colour, each a step lower in brightness so they can be told apart, their
// glyphs shown while the pointer is over the group (as on macOS; the one hover change we make,
// since the glyphs are how the controls are named); a centred title; an optional toolbar area
// that joins the title bar; active and inactive states; continuous corners and the window shadow.
// It draws a frame only: moving, resizing and stacking windows are the window manager's.
//
// Values that are ours, to judge in the canvas: controls 12 px, 8 px apart, in a 38 px title bar
// (52 px with a toolbar), the first one's centre on the corner's diagonal, as far from the left
// edge as from the top (19 px, or 26 with a toolbar, as macOS 27 places them); the toolbar's
// last item 8 px from the right edge; the accent itself, then the accent
// under black at 18% and 34% (derived from the accent token, so a configured accent reaches
// them); inactive controls fill-4; the window radius (`rounded-window`, 18: macOS 27's corner,
// measured; tokens.md, "Corners") continuous; a 0.5 px line-2 hairline; the dialog
// shadow when active, a softer one when inactive. Each control answers presses in a 20 px square
// around its 12 px light. The controls are not Tab stops (as on macOS); assistive technology
// reaches them as buttons. Zoom's glyph is the plus, as classic macOS drew zoom (the diagonal
// arrows are full screen).
import { useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { x, minus, plus } from "@rouge-kit/icons";
import { Icon } from "./Icon.tsx";
import { strings } from "./strings.ts";

// The shadow is on an outer box: the frame clips its content, and a clipped box clips its shadow.
// The frame's hairline edge is a ring: drawn on the edge, taking no room (a border would inset
// the content by half a point). The bar's separator is a border, so the bar adds a point above
// to keep its controls and title centred on the whole bar.
const Shadow = tiwi.view`rounded-window corner-continuous ${{ active: "shadow-dialog", inactive: "shadow-lg" }}`;
const Frame = tiwi.view`flex flex-col w-full h-full overflow-hidden rounded-window corner-continuous bg-surface-1 ring-[0.5px] ring-line-2`;
// The first light's centre is the controls' left padding + 6 (the group's -4 margin, then half
// its 20 px hit area): 13 puts it 19 from the left in the 38 px bar, 20 puts it 26 in the 52.
const Bar = tiwi.view`
  flex flex-row items-center shrink-0 border-b border-line-0 bg-surface-2 pt-px gap-3
  ${{ toolbar: { no: "h-[38px] pl-[13px] pr-3", yes: "h-[52px] pl-5 pr-2" }, $defaultVariants: { toolbar: "no" } }}
`;
const Title = tiwi.text`text-xs font-semibold text-primary truncate min-w-0 shrink ${{ inactive: "text-tertiary" }}`;
// The hit area: a 20 px square, transparent, around the light.
const Hit = tiwi.view`flex items-center justify-center size-5`;
const Light = tiwi.view`
  flex items-center justify-center size-3 rounded-full bg-accent text-black/55 active:bg-accent-active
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
  width?: number;
  height?: number;
  testID?: string;
  /** The announced names of the controls and their group (strings.ts holds the English defaults). */
  closeLabel?: string;
  minimizeLabel?: string;
  zoomLabel?: string;
  controlsLabel?: string;
}

export function WindowFrame({ title, active = true, toolbar, children, onClose, onMinimize, onZoom, showGlyphs, width = 480, height = 320, testID, closeLabel = strings.close, minimizeLabel = strings.minimize, zoomLabel = strings.zoom, controlsLabel = strings.windowControls }: WindowFrameProps) {
  const [over, setOver] = useState(false);
  const glyphs = over || !!showGlyphs;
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
  return (
    <Shadow $active={active} $inactive={!active} style={{ w: width, h: height }}>
    <Frame role="window" aria-label={title} testID={testID} inactive={!active}>
      <Bar $toolbar={toolbar ? "yes" : "no"}>
        {/* The controls' top-left corner is physical, a design choice (D62), not a reading
            direction: when right to left is mapped (Q86), this row must keep them at the left. */}
        <view className="flex flex-row items-center shrink-0 -mx-1" onHoverChange={setOver} role="group" aria-label={controlsLabel}>
          {light("close", closeLabel, x, onClose)}
          {light("minimize", minimizeLabel, minus, onMinimize)}
          {light("zoom", zoomLabel, plus, onZoom)}
        </view>
        {toolbar ? (
          <view className="flex flex-row items-center flex-1 min-w-0 h-full">{toolbar}</view>
        ) : (
          <>
            {/* Centred on the window while it fits: the right spacer starts as wide as the
                controls (52 + the bar gap), and gives that room up first (shrink-100) when the title
                is long, so a long title runs to the window's edge before it is cut. */}
            <view className="flex-1 min-w-0" />
            <Title $inactive={!active}>{title}</Title>
            <view className="w-[52px] shrink-100 min-w-0" />
            <view className="flex-1 min-w-0" />
          </>
        )}
      </Bar>
      <view className="flex-1 min-h-0">{children}</view>
    </Frame>
    </Shadow>
  );
}
