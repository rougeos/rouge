// One window of the dock's desktop (T780): Files, Messages, or an empty window for any other app,
// in the library's drawn frame, moved by its title bar. Minimized, it shrinks and travels to its
// place in the dock and fades as it arrives, where its picture takes over; brought back, it comes
// from there. Both on the standard motion's Move (D229).
import { useRef, type FC } from "react";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Draggable, WindowChromeContext, WindowFrame } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import type { DockWindow as WindowState } from "./useDockDesktop.ts";

//
// Props.
//

interface DockWindowProps {
  readonly window: WindowState;
  /** Where it is drawn: its own place, or the zoomed one. */
  readonly rect: readonly [number, number, number, number];
  /** Its place in the dock, which it shrinks into: start, top and width. */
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

const Travel = tiwi.view`
  ${{
    way: {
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
  const { title } = window;

  const drag = (e: DragEvent) => {
    if (e.phase === "down") {
      onFocus();
    } else if (!window.isZoomed) {
      onMove(e.placed);
    }
  };

  return (
    <Draggable testID={`${testID}-place`} place={[x, y]} handle={barRef} isDisabled={window.isZoomed || isAway} constraints={[within({ y: [0, undefined] })]} onDrag={drag}>
      <Travel
        $way={isAway ? "dock" : "desktop"}
        aria-hidden={isAway}
        style={{ off: isAway ? [slot[0] - x, slot[1] - y] : [0, 0], scale: isAway ? slot[2] / w : 1, opacity: isAway ? 0 : 1, transformOrigin: "top left" }}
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
    </Draggable>
  );
};
