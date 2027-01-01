// The password input: a text input for a password that the app never has (D248,
// docs/proposals/password-field.md). The app gives it a handle (`usePassword`), which says whether
// something was typed and whether two fields hold the same. Of the keys pressed in it the app hears
// Return and Escape, and no other that says something of the text. The field's look, its focus ring and
// its dots are a text input's.
// Where it is drawn stays out of captures by itself (T1139), with nothing for an app to say.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import type { Password } from "@rouge-kit/react";
import type { ControlSize } from "./scale.ts";
import { TextInput } from "./textInput.tsx";

//
// Props.
//

export interface PasswordInputProps {
  /** Required: the field's accessible name (visible labels are the caller's). */
  readonly label: Text;
  /** From `usePassword`; one field for one password. */
  readonly password: Password;
  readonly placeholder?: Text;
  /** `light`: a fill-2 field with no edge, turning surface-2 while focused. `row`: bare, at the
   *  end of a `SectionRow`, as a text input's. */
  readonly variant?: "base" | "light" | "row";
  /** The control scale (scale.ts). */
  readonly size?: ControlSize;
  /** Why the password cannot be used: "These passwords are not the same." As a text input's `error`. */
  readonly error?: Text;
  /** The red look alone, as a text input's. */
  readonly isInvalid?: boolean;
  /** The letters are drawn in the place of the dots, as a "Show Password" switch asks. Nothing else
   *  changes: nothing is copied, told to assistive technology or spelled. */
  readonly isRevealed?: boolean;
  readonly isDisabled?: boolean;
  /** The field takes the keyboard focus as it appears, as `TextInput`'s does. */
  readonly shouldAutoFocus?: boolean;
  /** Previews only: show the field focused. */
  readonly forceState?: ("focus")[];
  readonly testID?: string;
  /** Return in the field. */
  readonly onSubmit?: () => void;
  /** Escape in the field; it then stops there. Without it, Escape goes on (a dialog's Cancel). */
  readonly onCancel?: () => void;
  /** The person has left the field, as a text input's `onLeave`. It is given nothing. */
  readonly onLeave?: () => void;
}

//
// Component.
//

export const PasswordInput: FC<PasswordInputProps> = props => {
  const { label, password, placeholder, variant, size, error, isInvalid, isRevealed, isDisabled, shouldAutoFocus, forceState, testID, onSubmit, onCancel, onLeave } = props;

  return (
    <TextInput
      label={label}
      password={password}
      placeholder={placeholder}
      variant={variant}
      size={size}
      error={error}
      isInvalid={isInvalid}
      isRevealed={isRevealed}
      isDisabled={isDisabled}
      spelling="off"
      shouldAutoFocus={shouldAutoFocus}
      forceState={forceState}
      testID={testID}
      onSubmit={onSubmit && (() => onSubmit())}
      onCancel={onCancel}
      onLeave={onLeave}
    />
  );
};
