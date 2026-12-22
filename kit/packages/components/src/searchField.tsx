// The search field: a text input with the magnifier before the text and a clear button after it
// while there is text. Escape clears it (as AppKit's search field does) and stays in the field;
// Return reports the search. The caret, the selection and the focus ring are a text input's.
import { search } from "@rouge-kit/icons";
import type { FC } from "react";
import type { ControlSize } from "./scale.ts";
import { strings } from "./strings.ts";
import { TextInput } from "./textInput.tsx";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

export interface SearchFieldProps {
  readonly value?: string;
  readonly defaultValue?: string;
  /** The accessible name and the placeholder (strings.ts: "Search"). */
  readonly label?: Text;
  readonly placeholder?: Text;
  /** `light` (a fill-2 field with no edge, surface-2 while focused) sits with a toolbar's filled buttons. */
  readonly variant?: "base" | "light";
  readonly size?: ControlSize;
  readonly isDisabled?: boolean;
  /** Previews only: show the field focused. */
  readonly forceState?: ("focus")[];
  readonly testID?: string;
  /** Every change, the clear button's and Escape's included. */
  readonly onChange?: (text: string) => void;
  /** Return in the field. */
  readonly onSubmit?: (text: string) => void;
}

//
// Component.
//

export const SearchField: FC<SearchFieldProps> = props => {
  const { value, defaultValue, label = strings.search, placeholder, variant, size, isDisabled, forceState, testID, onChange, onSubmit } = props;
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
      // A query is names and fragments: never marked or corrected (D216).
      spelling="off"
      variant={variant}
      size={size}
      isDisabled={isDisabled}
      forceState={forceState}
      testID={testID}
    />
  );
};
