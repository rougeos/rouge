// The search field: a text input with the magnifier before the text and a clear button after it
// while there is text. Escape clears it (as AppKit's search field does) and stays in the field;
// Return reports the search. The caret, the selection and the focus ring are a text input's.
import { search } from "@rouge-kit/icons";
import { TextInput } from "./textInput.tsx";
import type { ControlSize } from "./scale.ts";
import { strings } from "./strings.ts";

export interface SearchFieldProps {
  value?: string;
  defaultValue?: string;
  /** Every change, the clear button's and Escape's included. */
  onChange?: (text: string) => void;
  /** Return in the field. */
  onSubmit?: (text: string) => void;
  /** The accessible name and the placeholder (strings.ts: "Search"). */
  label?: string;
  placeholder?: string;
  /** `light` (a fill-2 field with no edge, surface-2 while focused) sits with a toolbar's filled buttons. */
  variant?: "base" | "light";
  size?: ControlSize;
  disabled?: boolean;
  /** Previews only: show the field focused. */
  forceState?: ("focus")[];
  testID?: string;
}

export function SearchField({ value, defaultValue, onChange, onSubmit, label = strings.search, placeholder, variant, size, disabled, forceState, testID }: SearchFieldProps) {
  return (
    <TextInput
      label={label}
      placeholder={placeholder ?? label}
      value={value}
      defaultValue={defaultValue}
      onChange={onChange}
      onSubmit={onSubmit}
      // Escape clears: the field takes the key whether or not it has text, so an empty search
      // field does not pass Escape on to a dialog's Cancel by surprise.
      shouldClearOnCancel
      leading={search}
      isClearable
      variant={variant}
      size={size}
      isDisabled={disabled}
      forceState={forceState}
      testID={testID}
    />
  );
}
