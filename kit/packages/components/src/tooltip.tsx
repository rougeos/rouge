// A tooltip, in the window's overlay layer (components.md, sections 4 and 13; docs/overlays.md).
// It does not move in or out: it is complete in the frame it appears and gone in the frame after
// it closes (D70).
//
// surface-1 (dark: surface-2), a hairline, at most 288 pt wide, the faint shadow; its height,
// corner, text and side padding a regular control's (24 pt, radius 9, 13 / 18, 8 pt; the owner,
// 2026-12-18, T125; it was 27 pt, radius 10, 8 by 4 pt). The shortcut's key caps keep their own
// size. Pointer and keyboard pass through it.
import { tiwi } from "@rouge-kit/style";
import { useEffect, useId, useRef, useState, type FC, type ReactNode } from "react";
import { useMetrics } from "./scale.ts";
import { Shortcut } from "./shortcut.tsx";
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

//
// Props.
//

export interface TooltipProps {
  /** The text. */
  readonly label: Text;
  /** A shortcut shown after the text. */
  readonly shortcut?: string;
  readonly side?: "top" | "bottom" | "start" | "end";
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

const Tip = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  max-w-72
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  text-primary
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-xs
`;

const TipText = tiwi.text`
  whitespace-normal
`;

//
// Component.
//

/** A short label shown after the pointer rests on its children. It closes when the pointer
 *  leaves or presses. The wrapper listens for the pointer, so a disabled control gets one too. */
export const Tooltip: FC<TooltipProps> = props => {
  const { label, shortcut, side = "top", isInitiallyOpen, testID, children } = props;
  const [isOpen, setIsOpen] = useState(!!isInitiallyOpen);
  const m = useMetrics("regular");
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
      const isWarm = Date.now() - lastClosed < WARM_MS;
      if (isWarm) {
        setIsOpen(true);
      } else {
        timer.current = setTimeout(() => setIsOpen(true), TOOLTIP_DELAY_MS);
      }
    } else {
      if (isOpen) {
        lastClosed = Date.now();
      }
      setIsOpen(false);
    }
  };
  // A one-line tooltip is a regular control's height: the line, then what is left above and
  // below it less the 0.5 pt edge. More lines make it taller by a line each.
  const py = (m.height - m.line) / 2 - 0.5;
  const tipStyle = { min_h: m.height, radius: m.radius, size: m.text, lh: m.line, pl: m.pad - 0.5, pr: m.pad - 0.5, pt: py, pb: py };
  return (
    <Anchor onHoverChange={hover} testID={key}>
      {children}
      {isOpen ? (
        <Tip overlay={{ anchor: key, side, align: "center", gap: 2, passive: true }} style={tipStyle} role="tooltip" aria-label={label} testID={`${key}-tip`}>
          <TipText>{label}</TipText>
          {shortcut ? <Shortcut shortcut={shortcut} /> : undefined}
        </Tip>
      ) : undefined}
    </Anchor>
  );
};
