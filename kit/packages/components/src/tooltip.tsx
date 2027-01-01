// A tooltip, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It does not move in or out: it is complete in the frame it appears and gone in the frame after
// it closes (D70).
// What it looks like is TooltipPanel's.
import { tiwi } from "@rouge-kit/style";
import { useEffect, useId, useRef, useState, type FC, type ReactNode } from "react";
import { TooltipPanel } from "./tooltipPanel.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Constants.
//

/** How long the pointer rests on a trigger before its tooltip opens; after one has shown,
 *  another opens at once if the pointer reaches its trigger within `WARM_MS`. */
export const TOOLTIP_DELAY_MS = 700;
const WARM_MS = 400;

// When a tooltip last closed, shared by every tooltip (the warm window above).
let lastClosed = 0;

/** How long the pointer rests before a tooltip opens now, and the note a tooltip leaves as it closes:
 *  for what shows a tooltip over rows that are no React component's (sidebar-tooltip.tsx). */
export const tooltipDelay = () => Date.now() - lastClosed < WARM_MS ? 0 : TOOLTIP_DELAY_MS;
export const noteTooltipClosed = () => {
  lastClosed = Date.now();
};

//
// Props.
//

export interface TooltipProps {
  /** The text. */
  readonly label: Text;
  /** A shortcut shown after the text. */
  readonly shortcut?: string;
  readonly side?: "top" | "bottom" | "start" | "end";
  /** At once, with no rest of the pointer: the name of an icon with no text by it, which nothing else
   *  says (the dock's). */
  readonly isImmediate?: boolean;
  /** Shown for as long as this says, whatever the pointer does: the name of an icon that the keyboard is
   *  on (the dock's). */
  readonly isShown?: boolean;
  /** Previews only: shown. */
  readonly isInitiallyOpen?: boolean;
  readonly testID?: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Anchor = tiwi.view`
  flex
  flex-row
`;

//
// Component.
//

/** A short label shown after the pointer rests on its children. It closes when the pointer
 *  leaves or presses. The wrapper listens for the pointer, so a disabled control gets one too. */
export const Tooltip: FC<TooltipProps> = props => {
  const { label, shortcut, side = "top", isImmediate, isShown, isInitiallyOpen, testID, children } = props;
  const [isOpen, setIsOpen] = useState(!!isInitiallyOpen);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const id = useId();
  const key = testID ?? `kit-tip${id.replace(/[^a-zA-Z0-9]/g, "")}`;
  const clear = () => {
    if (timer.current) {
      clearTimeout(timer.current);
    }
    timer.current = undefined;
  };
  useEffect(() => clear, []);
  const hover = (isOver: boolean) => {
    clear();
    if (isOver) {
      const delay = tooltipDelay();
      if (isImmediate || delay === 0) {
        setIsOpen(true);
      } else {
        timer.current = setTimeout(() => setIsOpen(true), delay);
      }
    } else {
      if (isOpen) {
        noteTooltipClosed();
      }
      setIsOpen(false);
    }
  };
  return (
    <Anchor onHoverChange={hover} testID={key}>
      {children}
      {isOpen || isShown ? (
        <TooltipPanel label={label} shortcut={shortcut} place={{ anchor: key, side, align: "center" }} testID={`${key}-tip`} />
      ) : undefined}
    </Anchor>
  );
};
