// What a field does with the reason its value is refused for (`error`), for the text input and the
// text area.
//
// The bubble belongs to the field that has the keyboard (the owner, 2026-12-28: "just open the tooltip
// when focused"), so there is one at a time and it covers the field below only while the person is at this
// one. The others keep their red border alone, and their reason for assistive technology.
import type { Text } from "@rouge-kit/intl";
import { useId, useState } from "react";

export interface FieldError {
  /** The field's test id: its own, or one made for the bubble to be placed by. */
  readonly anchor: string;
  /** The bubble shows. */
  readonly isShown: boolean;
  /** Counts the refusals to say (`FieldReason`). */
  readonly said: number;
  readonly onFocus: () => void;
  readonly onBlur: () => void;
  /** Return in the field: what the app still refuses is said again. */
  readonly sayAgain: () => void;
}

/** `isHeld`: the bubble shows with no focus, for a preview that shows the field focused and a field
 *  that never has the keyboard (`isErrorShown`, textInput.tsx). */
export function useFieldError(error: Text | undefined, isHeld: boolean, testID: string | undefined): FieldError {
  const id = useId();
  const [hasFocus, setHasFocus] = useState(false);
  const [given, setGiven] = useState(error);
  const [said, setSaid] = useState(0);
  const isRefused = error !== undefined;

  // A reason that comes while the field has the keyboard is said. One that comes with the keyboard, or
  // before it, is read as the field's description when the field takes it.
  if (given !== error) {
    setGiven(error);
    setSaid(isRefused && hasFocus ? said + 1 : 0);
  }

  return {
    anchor: testID ?? `kit-field${id.replace(/[^a-zA-Z0-9]/g, "")}`,
    isShown: isRefused && (hasFocus || isHeld),
    said,
    onFocus: () => setHasFocus(true),
    onBlur: () => {
      setHasFocus(false);
      setSaid(0);
    },
    sayAgain: () => {
      if (isRefused) {
        setSaid(n => n + 1);
      }
    },
  };
}
