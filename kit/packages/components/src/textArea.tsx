// TextArea (components.md, section 8): the text input's look and focus over several lines
// (textInput.tsx says how a field shows focus, invalid text and Escape).
import type { FC } from "react";
import { triangleAlert } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { FieldReason, REASON_SIGN } from "./fieldReason.tsx";
import { useForced } from "./preview.tsx";
import { useMetrics, useControlSize, fieldInset, type ControlSize } from "./scale.ts";
import { useFieldError } from "./useFieldError.ts";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface TextAreaProps {
  /** Required: the field's accessible name (visible labels are the caller's). */
  readonly label: Text;
  readonly value?: string;
  readonly defaultValue?: string;
  readonly placeholder?: Text;
  /** The control scale's text size (scale.ts); the area's height follows its lines. */
  readonly size?: ControlSize;
  /** Height bounds in lines; between them it grows with its content, then scrolls. Default 3 and
   *  16; growing, 1 and 5. */
  readonly minLines?: number;
  readonly maxLines?: number;
  /** The growing form (a message's compose field): at one line exactly as tall as a text input
   *  of the same size, with its padding, then a line taller for each line of text up to
   *  `maxLines`, where it scrolls inside. */
  readonly isGrowing?: boolean;
  /** Return calls `onSubmit`; Shift+Return or Option+Return starts a new line (a compose
   *  field). Without it Return starts a line and Command+Return submits. */
  readonly shouldReturnSubmit?: boolean;
  /** What the area does with misspelled words, with the platform's spell checker (D216):
   *  nothing (`off`, for an area that does not hold prose: code, a list of addresses), mark them
   *  (`check`), or also correct a typing slip when the correction is near certain (`correct`, the
   *  default). Until the correcting rule exists, `correct` marks exactly as `check` does. */
  readonly spelling?: "off" | "check" | "correct";
  /** Why the text cannot be used: "Shorter, please: 200 letters at most." As a text input's `error`. */
  readonly error?: Text;
  readonly isDisabled?: boolean;
  /** The field takes the keyboard focus as it appears: in the window's first frame, or mounted
   *  later (once its data has loaded). Only the first field in tree order that asks takes it,
   *  and only when nothing in the window has the focus and the same change moves none. A field
   *  inside an `ignoresAutoFocus` container never takes it this way (the canvas's stage: an
   *  entry is a preview). In a dialog, it is the field the dialog focuses as it opens. */
  readonly shouldAutoFocus?: boolean;
  /** Previews only: show the field focused. */
  readonly forceState?: ("focus")[];
  readonly testID?: string;
  readonly onChange?: (text: string) => void;
  readonly onSubmit?: (text: string) => void;
  /** Escape in the field; it then stops there. Without it, Escape goes on (a dialog's Cancel). */
  readonly onCancel?: () => void;
}

//
// Style.
//

// The area is always its first child, so that a reason that comes or goes never remounts it.
const Layout = tiwi.view`
  w-full
  min-w-0
  shrink
`;

const Area = tiwi.input`
  w-full
  min-w-0
  shrink
  corner-continuous
  border
  py-1.5

  bg-surface-2
  border-line-0
  text-primary-solid
  focus:ring-2
  ring-focus-ring

  placeholder:text-placeholder
  selection:bg-selection
  disabled:opacity-disabled

  ${{
    invalid: `
      border-danger
      ring-danger/50
      caret-danger
    `,
  }}
`;

// On the first line, at its end.
const Sign = tiwi.icon`
  absolute
  text-danger

  ${{
    off: "opacity-disabled",
  }}
`;

//
// Component.
//

export const TextArea: FC<TextAreaProps> = props => {
  const { label, value, defaultValue, placeholder, size: sizeGiven, isGrowing, minLines = isGrowing ? 1 : 3, maxLines = isGrowing ? 5 : 16, shouldReturnSubmit, spelling = "correct", error, isDisabled, shouldAutoFocus, forceState, testID, onChange, onSubmit, onCancel } = props;
  const forced = useForced(forceState);
  const m = useMetrics(useControlSize(sizeGiven));
  const refusal = useFieldError(error, !!forced.forceState?.includes("focus"), testID);
  const isInvalid = error !== undefined;
  // The size's line, the font's own (scale.ts `line`): the caret, each line's selection
  // highlight and the line are one height, so a selection over several lines is equal bands.
  const line = m.line;
  // The space around the lines, hairlines included: the box form's 6 pt above and below; the
  // growing form's makes one line as tall as a text input, its text where a text input puts it
  // (the same padding inside the hairlines, lowered where the scale says).
  const around = isGrowing ? m.height - line : 14;
  const inset = fieldInset(m);

  const top = isGrowing ? inset.pt : 6;
  const pr = m.pad + (isInvalid ? REASON_SIGN + m.gap : 0);

  return (
    <Layout onHoverChange={refusal.onHoverChange}>
      <Area
        $invalid={isInvalid}
        aria-invalid={isInvalid}
        multiline
        returnSubmits={shouldReturnSubmit}
        spelling={spelling}
        role="textbox"
        aria-label={label}
        aria-description={error}
        value={value}
        defaultValue={defaultValue}
        placeholder={placeholder}
        onChangeText={onChange}
        onSubmit={onSubmit && (next => {
          onSubmit(next);
          refusal.sayAgain();
        })}
        onFocus={refusal.onFocus}
        onBlur={refusal.onBlur}
        keys={onCancel ? ["Escape"] : undefined}
        onKeyDown={(e) => {
          if (e.key === "Escape") {
            onCancel?.();
          }
        }}
        disabled={isDisabled}
        autoFocus={shouldAutoFocus}
        forceState={forced.forceState}
        testID={isInvalid ? refusal.anchor : testID}
        style={{ radius: m.radius, size: m.text, lh: line, pl: m.pad, pr, pt: top, pb: isGrowing ? inset.pb : 6, min_h: minLines * line + around, max_h: maxLines * line + around }}
      />
      {isInvalid && !refusal.isShown ? (
        <Sign $off={isDisabled} glyph={triangleAlert} stroke={2} style={{ w: REASON_SIGN, h: REASON_SIGN, abs: [null, top + 1 + (line - REASON_SIGN) / 2, m.pad, null] }} />
      ) : undefined}
      {isInvalid ? <FieldReason anchor={refusal.anchor} text={error} metrics={m} said={refusal.said} isShown={refusal.isShown} /> : undefined}
    </Layout>
  );
};
