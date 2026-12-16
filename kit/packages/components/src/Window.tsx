// The window frame (D62): ours, in the manner of the macOS frame. Three window controls at the
// top left in the accent colour, each a step lower in brightness so they can be told apart, their
// glyphs shown while the pointer is over the group (as on macOS; the one hover change we make,
// since the glyphs are how the controls are named); a centred title; an optional toolbar area
// that joins the title bar; active and inactive states; continuous corners and the window shadow.
// It draws a frame only: moving, resizing and stacking windows are the window manager's.
//
// Values that are ours, to judge in the canvas: controls 12 px, 8 px apart, 12 px from the left
// edge, centred in a 38 px title bar (52 px with a toolbar); the accent at 100, 82 and 66%
// brightness; inactive controls fill-4; radius 12 continuous; a 0.5 px line-2 hairline; the
// dialog shadow when active, a softer one when inactive.
import { useState, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { x, minus, maximize2 } from "@rouge-kit/icons";
import { Icon } from "./Icon.tsx";

// The shadow is on an outer box: the frame clips its content, and a clipped box clips its shadow.
const Shadow = tiwi.view`rounded-xl corner-continuous ${{ active: "shadow-dialog", inactive: "shadow-lg" }}`;
const Frame = tiwi.view`flex flex-col w-full h-full overflow-hidden rounded-xl corner-continuous bg-surface-1 border-[0.5px] border-line-2`;
const Bar = tiwi.view`
  flex flex-row items-center shrink-0 border-b border-line-0 bg-surface-2 px-3 gap-3
  ${{ toolbar: { no: "h-[38px]", yes: "h-[52px]" }, $defaultVariants: { toolbar: "no" } }}
`;
const Title = tiwi.text`text-xs font-semibold text-primary truncate ${{ inactive: "text-tertiary", fixed: "shrink-0" }}`;
const Light = tiwi.view`
  flex items-center justify-center size-3 rounded-full text-black/55 focus-visible:ring-2 ring-focus-ring
  ${{
    kind: {
      close: "bg-[#f0b100] dark:bg-[#d08700] active:bg-[#c59100] dark:active:bg-[#aa6f00]",
      minimise: "bg-[#c59100] dark:bg-[#aa6f00] active:bg-[#9e7500] dark:active:bg-[#895900]",
      zoom: "bg-[#9e7500] dark:bg-[#895900] active:bg-[#7d5c00] dark:active:bg-[#6c4600]",
    },
    inactive: "bg-fill-4 dark:bg-fill-4",
  }}
`;

export interface WindowFrameProps {
  title: string;
  /** The window has focus. Default: true. */
  active?: boolean;
  /** Content of the toolbar area, joined with the title bar (the title then sits at its left). */
  toolbar?: ReactNode;
  children?: ReactNode;
  onClose?: () => void;
  onMinimise?: () => void;
  onZoom?: () => void;
  /** Previews only: show the glyphs, as when the pointer is over the controls. */
  showGlyphs?: boolean;
  width?: number;
  height?: number;
  testID?: string;
}

export function WindowFrame({ title, active = true, toolbar, children, onClose, onMinimise, onZoom, showGlyphs, width = 480, height = 320, testID }: WindowFrameProps) {
  const [over, setOver] = useState(false);
  const glyphs = over || !!showGlyphs;
  const light = (kind: "close" | "minimise" | "zoom", label: string, icon: typeof x, onPress?: () => void) => (
    <Light $kind={kind} $inactive={!active && !glyphs} role="button" aria-label={label} focusable onPress={onPress} testID={testID && `${testID}-${kind}`}>
      {glyphs ? <Icon icon={icon} size={8} stroke={3.5} /> : null}
    </Light>
  );
  return (
    <Shadow $active={active} $inactive={!active} style={{ w: width, h: height }}>
    <Frame role="dialog" aria-label={title} testID={testID}>
      <Bar $toolbar={toolbar ? "yes" : "no"}>
        <view className="flex flex-row items-center gap-2 shrink-0" onHoverChange={setOver} role="group" aria-label="Window controls">
          {light("close", "Close", x, onClose)}
          {light("minimise", "Minimise", minus, onMinimise)}
          {light("zoom", "Zoom", maximize2, onZoom)}
        </view>
        {toolbar ? (
          <>
            <Title $inactive={!active} $fixed>{title}</Title>
            <view className="flex flex-row items-center gap-1 flex-1 min-w-0 justify-end">{toolbar}</view>
          </>
        ) : (
          <>
            <view className="flex-1 min-w-0 flex flex-row justify-center">
              <Title $inactive={!active}>{title}</Title>
            </view>
            {/* Balances the controls so the title is centred on the window. */}
            <view className="w-[52px] shrink-0" />
          </>
        )}
      </Bar>
      <view className="flex-1 min-h-0">{children}</view>
    </Frame>
    </Shadow>
  );
}
