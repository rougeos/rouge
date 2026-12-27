// What a field does with the reason its value is refused for (`error`), for the text input and the
// text area.
//
// The bubble belongs to the field that has the keyboard, so there is one at a time and it covers the
// field below only while the person is at this one. The others keep their red border and a warning sign
// at their end, since a color alone says nothing to some. There the reason is seen again by going to
// the field, or by resting the pointer on it as for a tooltip.
import type { Text } from "@rouge-kit/intl";
import { useEffect, useId, useRef, useState } from "react";
import { TOOLTIP_DELAY_MS } from "./tooltip.tsx";

export interface FieldError {
  /** The field's test id: its own, or one made for the bubble to be placed by. */
  readonly anchor: string;
  /** The bubble shows; else the field shows the sign. */
  readonly isShown: boolean;
  /** Counts the refusals to say (`FieldReason`). */
  readonly said: number;
  readonly onFocus: () => void;
  readonly onBlur: () => void;
  readonly onHoverChange: ((isOver: boolean) => void) | undefined;
  /** Return in the field: what the app still refuses is said again. */
  readonly sayAgain: () => void;
}

/** `isForcedFocus`: a preview that shows the field focused. */
export function useFieldError(error: Text | undefined, isForcedFocus: boolean, testID: string | undefined): FieldError {
  const id = useId();
  const [hasFocus, setHasFocus] = useState(false);
  const [isRested, setIsRested] = useState(false);
  const [given, setGiven] = useState(error);
  const [said, setSaid] = useState(0);
  const rest = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const isRefused = error !== undefined;

  useEffect(() => () => clearTimeout(rest.current), []);

  // A reason that comes while the field has the keyboard is said. One that comes with the keyboard, or
  // before it, is read as the field's description when the field takes it.
  if (given !== error) {
    setGiven(error);
    setSaid(isRefused && hasFocus ? said + 1 : 0);
    if (!isRefused) {
      setIsRested(false);
    }
  }

  return {
    anchor: testID ?? `kit-field${id.replace(/[^a-zA-Z0-9]/g, "")}`,
    isShown: isRefused && (hasFocus || isForcedFocus || isRested),
    said,
    onFocus: () => setHasFocus(true),
    onBlur: () => setHasFocus(false),
    onHoverChange: isRefused ? isOver => {
      clearTimeout(rest.current);
      if (isOver) {
        rest.current = setTimeout(() => setIsRested(true), TOOLTIP_DELAY_MS);
      } else {
        setIsRested(false);
      }
    } : undefined,
    sayAgain: () => {
      if (isRefused) {
        setSaid(n => n + 1);
      }
    },
  };
}
