// The field that edits one cell of a table in its row (table.tsx, `edit`): a file's name.
//
// The text stays where the cell shows it: the field is the text's own line with 4 pt and a 1 pt
// border on each side, drawn over the cell's padding, as wide as its text and never wider than the
// column. It keeps its draft itself: the table and the app may render, sort or refuse, and what was
// typed, the caret and the focus stay.
//
// It is left by a press elsewhere, or by Tab. The app then answers: it ends the edit, or it keeps
// it, and the field takes the focus back in the same commit. A window that goes inactive does not
// leave the field (the renderer keeps the window's focus), nor does a scroll that takes its row out
// of view.
//
// A draft that cannot be used has its reason under the field (`error`), over the rows below: beside
// it, it would cover the next column, and leave the window with a long name. It is drawn in the
// window's overlay layer, which goes above the field where the window ends, and lets every press
// through to the rows. An overlay that does is not in the accessibility tree, so a status beside the
// field says the reason. A status is announced as it is added or renamed: each refusal makes a new
// one, with no test id to be known again by, so the same reason is said again.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { triangleAlert } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { fieldInset, type ControlMetrics } from "./scale.ts";

//
// Constants.
//

// Beside the text, inside the 1 pt border: the field's 5 pt (its negative margin) are over the
// cell's padding. Its corners are inside the selection's 8 pt ones, 2 pt from the row's edge.
const SIDE = 4;
const RADIUS = 5;
// The warning sign, centered on the first line of the reason.
const SIGN = 14;

//
// Props.
//

export interface CellFieldProps {
  readonly label: Text;
  /** What the field opens with, and the part of it that is selected: read once. */
  readonly text: string;
  readonly initialSelection?: { readonly start: number; readonly end: number };
  /** Why the draft cannot be used. */
  readonly error?: Text;
  /** The field's row is out of view: its reason hides with it. */
  readonly isAway: boolean;
  /** Drawn as focused, without taking the focus (a table drawn as focused in a preview). */
  readonly isPreview: boolean;
  readonly metrics: ControlMetrics;
  readonly height: number;
  /** Also the key that the reason is placed by. */
  readonly testID: string;
  readonly onChange?: (text: string) => void;
  /** Return, or the focus left the field. */
  readonly onCommit: (text: string) => void;
  /** Escape. */
  readonly onCancel: () => void;
  /** The field is gone, and it had the focus. */
  readonly onFocusLost: () => void;
}

//
// Style.
//

const Field = tiwi.input`
  shrink
  min-w-12
  -mx-[5px]
  corner-continuous
  border

  bg-surface-2
  border-line-0
  text-primary-solid
  focus:ring-2
  ring-focus-ring
  selection:bg-selection

  ${{
    invalid: `
      border-danger
      ring-danger/50
      caret-danger
    `,
  }}
`;

// Read by assistive technology alone: it draws nothing and takes no room.
const Said = tiwi.view`
  absolute
  w-px
  h-px
`;

// The tooltip's surface.
const Reason = tiwi.view`
  flex
  flex-row
  items-start
  gap-1.5
  max-w-72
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

const Words = tiwi.text`
  shrink
  whitespace-normal
  text-primary
`;

//
// Component.
//

export const CellField: FC<CellFieldProps> = props => {
  const { label, text, initialSelection, error, isAway, isPreview, metrics, height, testID, onChange, onCommit, onCancel, onFocusLost } = props;
  const field = useRef<HostNode>(null);
  const draft = useRef(text);
  const hasFocus = useRef(false);
  const isLeft = useRef(false);
  const [tries, setTries] = useState(0);
  const isInvalid = error !== undefined;
  const lost = useRef(onFocusLost);
  lost.current = onFocusLost;

  // The table has the focus when an edit starts, so the field takes it by code. When the field goes,
  // it is given back, unless a press elsewhere has taken it.
  useLayoutEffect(() => {
    if (field.current && !isPreview) {
      native.focus(field.current);
    }
    return () => {
      if (hasFocus.current) {
        lost.current();
      }
    };
  }, []);

  // Still here in the commit that follows a leave: the app refused.
  useLayoutEffect(() => {
    if (isLeft.current && field.current) {
      isLeft.current = false;
      native.focus(field.current);
    }
  });

  const py = (metrics.height - metrics.line) / 2 - 0.5;
  const reason = { min_h: metrics.height, radius: metrics.radius, size: metrics.text, lh: metrics.line, pl: metrics.pad - 0.5, pr: metrics.pad - 0.5, pt: py, pb: py };

  return (
    <>
      <Field
        ref={field}
        $invalid={isInvalid}
        style={{ h: height, pl: SIDE, pr: SIDE, radius: RADIUS, size: metrics.text, lh: metrics.line, ...fieldInset({ ...metrics, height }) }}
        role="textbox"
        aria-label={label}
        aria-invalid={isInvalid}
        defaultValue={text}
        initialSelection={initialSelection}
        spelling="off"
        keys={["Escape"]}
        forceState={isPreview ? ["focus"] : undefined}
        testID={testID}
        onChangeText={(next: string) => {
          draft.current = next;
          onChange?.(next);
        }}
        onSubmit={(next: string) => {
          onCommit(next);
          setTries(n => n + 1);
        }}
        onKeyDown={(e: KeyDownEvent) => {
          if (e.key === "Escape") {
            onCancel();
          }
        }}
        onFocus={() => {
          hasFocus.current = true;
        }}
        onBlur={() => {
          hasFocus.current = false;
          isLeft.current = true;
          onCommit(draft.current);
          setTries(n => n + 1);
        }}
      />
      {isInvalid ? <Said key={tries} role="status" aria-label={error} /> : undefined}
      {isInvalid && !isAway ? (
        <Reason overlay={{ anchor: testID, side: "bottom", align: "start", gap: 4, passive: true, restore: false }} style={reason} role="none" testID={`${testID}-error`}>
          <Sign glyph={triangleAlert} stroke={2} style={{ w: SIGN, h: SIGN, mt: (metrics.line - SIGN) / 2 }} />
          <Words>{error}</Words>
        </Reason>
      ) : undefined}
    </>
  );
};
