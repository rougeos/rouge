// A window of the minimize round while it stands on the desktop (T1941): its picture, moved by its title
// bar and brought forward by a press. Its three lights are the library's own; nothing else in it works.
import { useRef, useState, type FC } from "react";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Draggable, Row, WindowControl } from "@rouge-kit/components";
import type { DockWindow } from "../dock/useDockDesktop.ts";
import type { Rect } from "./way.ts";
import type { Ground, WindowLook } from "./window-looks.tsx";
import { WindowPicture } from "./windowPicture.tsx";

//
// Constants.
//

/** The middle of the first light, from the window's top and start edges: in a bar with a toolbar (44
 *  high), and in one without (38). */
const LIGHTS = { toolbar: 22, plain: 19 };
/** Half a light's own room, and where the three of them end. */
const HALF = 10, LIGHTS_END = 84;

//
// Props.
//

interface StandingWindowProps {
  readonly window: DockWindow;
  readonly look: WindowLook;
  readonly ground: Ground;
  readonly place: Rect;
  readonly isActive: boolean;
  readonly onFocus: () => void;
  readonly onMove: (at: readonly [number, number]) => void;
  readonly onMinimize: () => void;
  readonly onZoom: () => void;
}

//
// Style.
//

const Cover = tiwi.view`
  absolute
  start-0
`;

const Handle = tiwi.view`
  absolute
  top-0
`;

const Lights = tiwi(Row)`
  absolute
`;

//
// Component.
//

export const StandingWindow: FC<StandingWindowProps> = props => {
  const { window, look, ground, place, isActive, onFocus, onMove, onMinimize, onZoom } = props;
  const [isOverLights, setIsOverLights] = useState(false);
  const barRef = useRef<HostNode | null>(null);
  const testID = `minimize-${window.id}`;
  const { x, y, w, h } = place;
  const isFilm = window.app === "videos";
  const middle = isFilm ? LIGHTS.plain : LIGHTS.toolbar, bar = 2 * middle;

  const drag = (e: DragEvent) => {
    if (e.phase === "down") {
      onFocus();
    } else if (!window.isZoomed) {
      onMove(e.placed);
    }
  };

  const isOff = !isActive && !isOverLights;
  return (
    <Draggable testID={`${testID}-place`} place={[x, y]} handle={barRef} constraints={[window.isZoomed ? within({ x: [0, 0], y: [0, 0] }) : within({ y: [0, undefined] })]} onDrag={drag}>
      <view role="none" style={{ w, h }}>
        <WindowPicture look={look} ground={ground} place={place} hasFilm={isFilm} isPlaying />
        <Cover role={isActive ? "none" : "button"} aria-label={isActive ? undefined : t`Bring ${window.title} Forward`} focusable={false} testID={`${testID}-cover`} style={{ w, h: h - bar, abs: [0, bar] }} onPress={onFocus} />
        <Handle role="none" ref={barRef} testID={`${testID}-bar`} style={{ abs: [LIGHTS_END, 0], w: w - LIGHTS_END, h: bar }} />
        <Lights role="group" aria-label={t`Window Controls`} onHoverChange={setIsOverLights} style={{ abs: [middle - HALF, middle - HALF] }}>
          <WindowControl kind="close" isOff={isOff} hasGlyph={isOverLights} label={t`Close`} />
          <WindowControl kind="minimize" isOff={isOff} hasGlyph={isOverLights} label={t`Minimize`} testID={`${testID}-minimize`} onPress={onMinimize} />
          <WindowControl kind="zoom" isOff={isOff} hasGlyph={isOverLights} label={t`Zoom`} testID={`${testID}-zoom`} onPress={onZoom} />
        </Lights>
      </view>
    </Draggable>
  );
};
