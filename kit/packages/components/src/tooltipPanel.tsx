// The panel a tooltip shows: Tooltip's, beside its trigger, and CutTextTooltip's, under the text it
// shows whole. In the window's overlay layer (docs/overlays.md).
//
// surface-1 (dark: surface-2), a hairline, at most 288 pt wide, the faint shadow; its height,
// corner, text and side padding a regular control's (24 pt, radius 9, 13 / 18, 8 pt; the owner,
// 2026-12-18, T125; it was 27 pt, radius 10, 8 by 4 pt). The shortcut's key caps keep their own
// size. Pointer and keyboard pass through it.
import type { Text } from "@rouge-kit/intl";
import type { OverlaySpec } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { FC } from "react";
import { Column } from "./column.tsx";
import { useMetrics } from "./scale.ts";
import { Shortcut } from "./shortcut.tsx";

//
// Props.
//

export interface TooltipPanelProps {
  readonly label: Text;
  /** A shortcut shown after the text. */
  readonly shortcut: string | undefined;
  /** Where it goes. */
  readonly place: Pick<OverlaySpec, "anchor" | "at" | "side" | "align">;
  readonly testID: string;
}

//
// Style.
//

const Panel = tiwi.view`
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

// As wide as the label's longest line. A wrapped text in a row is as wide as the most it may be.
const Words = tiwi(Column)`
  shrink
`;

// The panel's most, less its padding.
const Label = tiwi.text`
  max-w-68
  text-balance
  whitespace-normal
`;

//
// Component.
//

export const TooltipPanel: FC<TooltipPanelProps> = props => {
  const { label, shortcut, place, testID } = props;
  const m = useMetrics("regular");
  // A one-line tooltip is a regular control's height: the line, then what is left above and
  // below it less the 0.5 pt edge. More lines make it taller by a line each.
  const py = (m.height - m.line) / 2 - 0.5;
  const size = { min_h: m.height, radius: m.radius, size: m.text, lh: m.line, pl: m.pad - 0.5, pr: m.pad - 0.5, pt: py, pb: py };

  return (
    <Panel overlay={{ ...place, gap: 2, passive: true }} style={size} role="tooltip" aria-label={label} testID={testID}>
      <Words role="none">
        <Label>{label}</Label>
      </Words>
      {shortcut ? <Shortcut shortcut={shortcut} /> : undefined}
    </Panel>
  );
};
