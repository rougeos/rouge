// Why a field's value cannot be used, in a bubble under the field: a name in a table's row
// (cellField.tsx), a text input and a text area (useFieldError.ts).
//
// It lies over what is below the field and moves nothing. Beside the field it would cover the next
// column, and leave the window with a long name. It is drawn in the window's overlay layer, which goes
// above the field where the window ends, and lets every press through to what is under it.
//
// An overlay that lets presses through is not in the accessibility tree. The field has the reason as
// its description, and a status beside it says a reason that comes while the field has the keyboard.
// A status is announced as it is added or renamed: each refusal makes a new one, with no test id to be
// known again by, so the same reason is said again.
import type { FC } from "react";
import { triangleAlert } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import type { ControlMetrics } from "./scale.ts";

//
// Constants.
//

const SIGN = 14;
const GAP = 6;
const MOST = 288;

//
// Props.
//

export interface FieldReasonProps {
  /** The field's key (`testID`), which the bubble is placed by. */
  readonly anchor: string;
  readonly text: Text;
  readonly metrics: ControlMetrics;
  /** Counts the refusals to say; 0 says nothing. */
  readonly said: number;
  /** False keeps what is said, and draws nothing. */
  readonly isShown: boolean;
  /** Where it goes while there is room (default: bottom). */
  readonly side?: "top" | "bottom";
  /** Where it sits along the field (default: at its start). */
  readonly align?: "start" | "center";
}

//
// Style.
//

// Read by assistive technology alone: it draws nothing and takes no room.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

// The tooltip's surface.
const Bubble = tiwi.view`
  flex
  flex-row
  items-start
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-xs
`;

const Sign = tiwi.icon`
  shrink-0
  text-danger
`;

// As wide as the text's longest line. A wrapped text in a row is as wide as the most it may be.
const Words = tiwi(Column)`
  shrink
`;

const Reason = tiwi.text`
  text-balance
  whitespace-normal
  text-primary
`;

//
// Component.
//

export const FieldReason: FC<FieldReasonProps> = props => {
  const { anchor, text, metrics, said, isShown, side = "bottom", align = "start" } = props;
  const py = (metrics.height - metrics.line) / 2 - 0.5;
  const size = { min_h: metrics.height, radius: metrics.radius, size: metrics.text, lh: metrics.line, pl: metrics.pad - 0.5, pr: metrics.pad - 0.5, pt: py, pb: py, gap: GAP, max_w: MOST };

  return (
    <>
      {said > 0 ? <Said key={said} role="status" aria-label={text} /> : undefined}
      {isShown ? (
        <Bubble overlay={{ anchor, side, align, gap: 4, passive: true, restore: false }} style={size} role="none" testID={`${anchor}-error`}>
          {/* Centered on the first line. */}
          <Sign glyph={triangleAlert} stroke={2} style={{ w: SIGN, h: SIGN, mt: (metrics.line - SIGN) / 2 }} />
          <Words role="none">
            <Reason style={{ max_w: MOST - 2 * metrics.pad - SIGN - GAP }}>{text}</Reason>
          </Words>
        </Bubble>
      ) : undefined}
    </>
  );
};
