// The field that edits one name in place (a file's): a cell of a table (table.tsx, `edit`), an
// item of a grid of icons (iconGrid.tsx) and a row of a list (list.tsx).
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
// A draft that cannot be used has its reason under the field (`error`, fieldReason.tsx).
import { useLayoutEffect, useRef, useState, type FC, type RefObject } from "react";
import type { Text } from "@rouge-kit/intl";
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { FieldReason } from "./fieldReason.tsx";
import { fieldInset, type ControlMetrics } from "./scale.ts";

//
// Types.
//

/** What an app gives of an edit, whatever is edited (`TableEdit`, `ItemEdit`). */
export interface FieldEdit {
  /** The field's accessible name. */
  readonly label: Text;
  /** What the field opens with, whatever is drawn there (a file's full name). Read as the edit
   *  starts, with `initialSelection`; the field keeps the draft from there. */
  readonly text: string;
  /** The part of the text selected as the field opens, as a text field's `initialSelection`. */
  readonly initialSelection?: { readonly start: number; readonly end: number };
  /** Why the draft cannot be used: "Name already in use." The field is marked and the reason is
   *  drawn under it, over what is below, and said by assistive technology; nothing moves. It stays
   *  as long as the app gives it: take it away in `onChange`, since only the app knows a name that
   *  can be used. */
  readonly error?: Text;
  readonly onChange?: (text: string) => void;
  /** Return, or the focus left the field (a press elsewhere, Tab). The app ends the edit by giving
   *  none; while it gives it, the field keeps its draft, its caret and the focus. */
  readonly onCommit: (text: string) => void;
  /** Escape. */
  readonly onCancel: () => void;
}

/** One name being edited in a grid of icons or a list, for as long as the app gives it (`edit`). */
export interface ItemEdit extends FieldEdit {
  /** The item's key (a list item's `id`). The edit belongs to that item: it moves with it, and no
   *  other item ever takes it. An item that is not there has no field. */
  readonly item: string;
}

//
// Constants.
//

/** The keys of the control around the field while it edits, one the field takes first. A press
 *  focuses what takes keys: with none, the press that ends the edit would leave nothing focused for
 *  a frame, and the selection gray in it. */
export const EDITING_KEYS = ["Escape"];

// Beside the text, inside the 1 pt border: the field's 5 pt (its negative margin) are over the
// cell's padding. Its corners are inside the selection's 8 pt ones, 2 pt from the row's edge.
const SIDE = 4;
const RADIUS = 5;

//
// Props.
//

export interface CellFieldProps extends FieldEdit {
  /** Where the reason sits under the field: at its start, or centered (under a centered name). */
  readonly reasonAlign: "start" | "center";
  /** The field's row is out of view: its reason hides with it. */
  readonly isAway: boolean;
  /** Drawn as focused, without taking the focus (a table drawn as focused in a preview). */
  readonly isPreview: boolean;
  readonly metrics: ControlMetrics;
  readonly height: number;
  /** Also the key that the reason is placed by. */
  readonly testID: string;
  /** Brings the field's row back into view: far out of it the field is not drawn, and could not
   *  take the focus back. */
  readonly onShow: () => void;
  /** The field sets here what leaves it, for a leave that it cannot hear (useEditedRow.ts). */
  readonly leaveRef: RefObject<(() => void) | undefined>;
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

//
// Component.
//

export const CellField: FC<CellFieldProps> = props => {
  const { label, text, initialSelection, error, reasonAlign, isAway, isPreview, metrics, height, testID, onChange, onCommit, onCancel, onShow, leaveRef, onFocusLost } = props;
  const field = useRef<HostNode>(null);
  const draft = useRef(text);
  const hasFocus = useRef(false);
  const isLeft = useRef(false);
  const [tries, setTries] = useState(0);
  const isInvalid = error !== undefined;
  const lost = useRef(onFocusLost);
  lost.current = onFocusLost;

  // Left by a press elsewhere, or by Tab: said once, whether the field hears it or is told.
  const leave = () => {
    if (hasFocus.current) {
      hasFocus.current = false;
      isLeft.current = true;
      onCommit(draft.current);
      setTries(n => n + 1);
    }
  };
  leaveRef.current = leave;

  // The table has the focus when an edit starts, so the field takes it by code: `focusFirst`, which
  // waits for a row that is still to be brought into view. When the field goes,
  // it is given back, unless a press elsewhere has taken it.
  useLayoutEffect(() => {
    if (field.current && !isPreview) {
      void native.focusFirst(field.current);
    }
    return () => {
      leaveRef.current = undefined;
      if (hasFocus.current) {
        lost.current();
      }
    };
  }, []);

  // Still here in the commit that follows a leave: the app refused.
  useLayoutEffect(() => {
    if (isLeft.current && field.current) {
      isLeft.current = false;
      // It may have been left by a press while its row was scrolled away: it comes back into view.
      onShow();
      void native.focusFirst(field.current);
    }
  });

  return (
    <>
      <Field
        ref={field}
        $invalid={isInvalid}
        style={{ h: height, pl: SIDE, pr: SIDE, radius: RADIUS, size: metrics.text, lh: metrics.line, ...fieldInset({ ...metrics, height }) }}
        role="textbox"
        aria-label={label}
        aria-description={error}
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
        onBlur={leave}
      />
      {error !== undefined ? <FieldReason anchor={testID} text={error} metrics={metrics} said={tries + 1} isShown={!isAway} align={reasonAlign} /> : undefined}
    </>
  );
};
