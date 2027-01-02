// One window of the current desktop: an app's own frame, moved by its title bar, brought forward by a
// press and closed or minimized by its controls. Minimized, it stays mounted and is not drawn, so that
// the app is as it was when it comes back. The pattern is the dock prototype's (../dock/dockWindow.tsx).
import { useRef, type FC, type ReactNode } from "react";
import { FrontWindowContext } from "@rouge-kit/commands";
import { Draggable, WindowChromeContext } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface DesktopWindowProps {
  readonly name: string;
  readonly place: readonly [number, number];
  readonly isActive: boolean;
  readonly isMinimized: boolean;
  readonly testID: string;
  readonly children: ReactNode;
  readonly onFocus: () => void;
  readonly onMove: (place: readonly [number, number]) => void;
  readonly onMinimize: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Shown = tiwi.view`
  ${{
    away: "hidden",
  }}
`;

const Cover = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const DesktopWindow: FC<DesktopWindowProps> = props => {
  const { name, place, isActive, isMinimized, testID, children, onFocus, onMove, onMinimize, onClose } = props;
  const barRef = useRef<HostNode | null>(null);
  const drag = (e: DragEvent) => {
    if (e.phase === "down") {
      onFocus();
    } else {
      onMove(e.placed);
    }
  };

  return (
    <Draggable testID={testID} place={place} handle={barRef} isDisabled={isMinimized} constraints={[within({ y: [0, undefined] })]} onDrag={drag}>
      <Shown role="none" $away={isMinimized}>
        <FrontWindowContext.Provider value={isActive}>
          <WindowChromeContext.Provider value={{ barRef, isActive, onClose, onMinimize }}>
            {children}
          </WindowChromeContext.Provider>
        </FrontWindowContext.Provider>
        {isActive ? null : <Cover role="button" aria-label={t`Bring ${name} Forward`} focusable={false} testID={`${testID}-cover`} onPress={onFocus} />}
      </Shown>
    </Draggable>
  );
};
