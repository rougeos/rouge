// A window of the minimize round while it stands on the desktop (T1941): moved by its title bar, brought
// forward by a press. Its lights work and nothing else in it does: its picture is made ahead of time, and
// a window whose content had changed since would jump as it leaves. While it is away or on its way it
// stays as it is, out of sight, so that it is there in the frame in which its picture arrives.
import { useContext, useEffect, useRef, type FC, type ReactNode } from "react";
import { StageContext } from "@rouge-kit/canvas";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Draggable, WindowChromeContext } from "@rouge-kit/components";
import type { DockWindow } from "../dock/useDockDesktop.ts";
import type { Rect } from "./ways.ts";
import { makeWindowPicture, type WindowPicture } from "./window-pictures.tsx";
import { WindowInside } from "./windowInside.tsx";

//
// Constants.
//

/** A window has come to rest when nothing about it has changed for this long. */
const RESTS_MS = 120;
/** Out of sight, and of the pointer's way. */
const ASIDE = 4000;
/** The bar's height, and where its lights end. */
const BAR = 44, LIGHTS_END = 84;

//
// Props.
//

interface LiveWindowProps {
  readonly window: DockWindow;
  readonly place: Rect;
  /** The windows' chrome as it is on the desktop, and its color alone, for the picture. */
  readonly chrome: Record<string, unknown>;
  readonly isActive: boolean;
  readonly isHidden: boolean;
  readonly picture: WindowPicture | undefined;
  /** All that is behind it, and what says that this has changed. */
  readonly behind: ReactNode;
  readonly behindKey: string;
  readonly onPicture: (picture: WindowPicture) => void;
  readonly onFocus: () => void;
  readonly onMove: (at: readonly [number, number]) => void;
  readonly onMinimize: () => void;
  readonly onZoom: () => void;
}

//
// Style.
//

const Handle = tiwi.view`
  absolute
  top-0
`;

const Cover = tiwi.view`
  absolute
  start-0
`;

const Shape = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous
  bg-black
`;

const Shadow = tiwi.view`
  absolute
  inset-0
  rounded-window
  corner-continuous

  ${{
    state: {
      active: "shadow-window",
      inactive: "shadow-window-inactive",
    },
  }}
`;

//
// Component.
//

export const LiveWindow: FC<LiveWindowProps> = props => {
  const { window, place, chrome, isActive, isHidden, picture, behind, behindKey, onPicture, onFocus, onMove, onMinimize, onZoom } = props;
  const barRef = useRef<HostNode | null>(null);
  const stage = useContext(StageContext);
  const testID = `minimize-${window.id}`;
  const { x, y, w, h } = place;

  // Its picture, made again whenever it comes to rest as something else than the picture shows.
  const key = JSON.stringify([w, h, x, y, isActive, behindKey]);
  const isReady = picture?.key === key;
  // The yellow light pressed before the picture is ready: the window leaves as soon as it is.
  const isWaiting = useRef(false);
  useEffect(() => {
    if (isHidden || isReady) {
      return;
    }
    let isCurrent = true;
    const timer = setTimeout(() => {
      const inside = (
        <StageContext.Provider value={stage}>
          <WindowChromeContext.Provider value={{ material: { fill: chrome.fill } }}>
            <WindowInside window={window} width={w} height={h} isActive={isActive} testID={testID} onMinimize={() => {}} onZoom={() => {}} />
          </WindowChromeContext.Provider>
        </StageContext.Provider>
      );
      const all = <StageContext.Provider value={stage}>{behind}</StageContext.Provider>;
      void makeWindowPicture(key, { window: inside, behind: all, shape: <Shape />, shadow: <Shadow $state={isActive ? "active" : "inactive"} />, place }).then(made => {
        if (isCurrent) {
          onPicture(made);
        }
      });
    }, RESTS_MS);
    return () => { isCurrent = false; clearTimeout(timer); };
  }, [key, isHidden, isReady]);
  useEffect(() => {
    if (isReady && isWaiting.current) {
      isWaiting.current = false;
      onMinimize();
    }
  }, [isReady]);
  const minimize = () => {
    if (isReady) {
      onMinimize();
    } else {
      isWaiting.current = true;
    }
  };

  const drag = (e: DragEvent) => {
    if (e.phase === "down") {
      onFocus();
    } else if (!window.isZoomed) {
      onMove(e.placed);
    }
  };

  return (
    <Draggable testID={`${testID}-place`} place={[x, isHidden ? y + ASIDE : y]} handle={barRef} isDisabled={isHidden} constraints={[window.isZoomed ? within({ x: [0, 0], y: [0, 0] }) : within({ y: [0, undefined] })]} onDrag={drag}>
      <view role="none" aria-hidden={isHidden} style={{ w, h }}>
        <WindowChromeContext.Provider value={{ material: chrome }}>
          <WindowInside window={window} width={w} height={h} isActive={isActive} testID={testID} onMinimize={minimize} onZoom={onZoom} />
        </WindowChromeContext.Provider>
        <Cover role={isActive ? "none" : "button"} aria-label={isActive ? undefined : t`Bring ${window.title} Forward`} focusable={false} testID={`${testID}-cover`} style={{ w, h: h - BAR, abs: [0, BAR] }} onPress={onFocus} />
        <Handle role="none" ref={barRef} testID={`${testID}-bar`} style={{ abs: [LIGHTS_END, 0], w: w - LIGHTS_END, h: BAR }} />
      </view>
    </Draggable>
  );
};
