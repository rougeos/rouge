// One window of the dock's desktop (T780): Files, Messages, or an empty window for any other app,
// in the library's drawn frame, moved by its title bar. Minimized, it shrinks and travels to its
// place in the dock, under the dock's glass, where its picture takes over; brought back, it comes
// from there. Both on the standard motion's Move (D229): solid all the way, as a window that fades
// on its way shows the text under it through its own.
import { useEffect, useRef, useState, type FC } from "react";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Draggable, WindowChromeContext, WindowFrame } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { DockWindow as WindowState } from "./useDockDesktop.ts";

//
// Constants.
//

/** When a window has arrived: Move, 0.4 s to the desktop and 0.3 s to the dock, and its last points.
 *  In the dock it is then no longer drawn; on the desktop it has no motion any more, or it would
 *  follow a drag, or a change of its size, late. */
const ARRIVED_MS = 550;

//
// Props.
//

interface DockWindowProps {
  readonly window: WindowState;
  /** Where it is drawn: its own place, or the zoomed one. */
  readonly rect: readonly [number, number, number, number];
  /** Its place in the dock, a square it shrinks into the middle of: start, top and side. */
  readonly slot: readonly [number, number, number];
  readonly chrome: Record<string, unknown>;
  readonly isActive: boolean;
  readonly onFocus: () => void;
  readonly onMove: (at: readonly [number, number]) => void;
  readonly onMinimize: () => void;
  readonly onZoom: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

// No motion: gone in one frame, under the glass.
const Shown = tiwi.view`
  ${{
    arrived: "opacity-0",
  }}
`;

const Travel = tiwi.view`
  ${{
    way: {
      none: "",
      dock: "motion-move-out",
      desktop: "motion-move",
    },
  }}
`;

const Cover = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const DockWindow: FC<DockWindowProps> = props => {
  const { window, rect, slot, chrome, isActive, onFocus, onMove, onMinimize, onZoom, onClose } = props;
  const barRef = useRef<HostNode | null>(null);
  const [x, y, w, h] = rect;
  const isAway = window.isMinimized;
  const testID = `desktop-${window.id}`;
  // On its way from the render that sends it, so that the first frame of the move has its motion; a
  // window turned back halfway goes on from where it is.
  const [sentAway, setSentAway] = useState(isAway);
  const [isMoving, setIsMoving] = useState(false);
  if (sentAway !== isAway) {
    setSentAway(isAway);
    setIsMoving(true);
  }
  useEffect(() => {
    if (!isMoving) {
      return;
    }
    const timer = setTimeout(() => setIsMoving(false), ARRIVED_MS);
    return () => clearTimeout(timer);
  }, [isMoving, isAway]);
  const { title } = window;
  const scale = slot[2] / w;

  const drag = (e: DragEvent) => {
    if (e.phase === "down") {
      onFocus();
    } else if (!window.isZoomed) {
      onMove(e.placed);
    }
  };

  return (
    <Draggable testID={`${testID}-place`} place={[x, y]} handle={barRef} isDisabled={isAway} constraints={[window.isZoomed ? within({ x: [0, 0], y: [0, 0] }) : within({ y: [0, undefined] })]} onDrag={drag}>
      <Shown role="none" $arrived={isAway && !isMoving}>
        <Travel
          $way={isMoving ? (isAway ? "dock" : "desktop") : "none"}
          aria-hidden={isAway}
          style={{ off: isAway ? [slot[0] - x, slot[1] + (slot[2] - h * scale) / 2 - y] : [0, 0], scale: isAway ? scale : 1, transformOrigin: "top left" }}
        >
          <WindowChromeContext.Provider value={{ material: chrome, barRef }}>
            {window.app === "files" ? (
              <Files width={w} height={h} isActive={isActive} testID={testID} onClose={onClose} onMinimize={onMinimize} onZoom={onZoom} />
            ) : window.app === "messages" ? (
              <Messages start={4} width={w} height={h} isActive={isActive} testID={testID} onClose={onClose} onMinimize={onMinimize} onZoom={onZoom} />
            ) : (
              <WindowFrame title={title} width={w} height={h} isActive={isActive} testID={testID} onClose={onClose} onMinimize={onMinimize} onZoom={onZoom} />
            )}
          </WindowChromeContext.Provider>
          {isActive || isAway ? null : <Cover role="button" aria-label={t`Bring ${title} Forward`} focusable={false} testID={`${testID}-cover`} onPress={onFocus} />}
        </Travel>
      </Shown>
    </Draggable>
  );
};
