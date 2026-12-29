// The password's field on the locked and the sign-in screen (T2218; secretField.tsx), always drawn with the focus,
// and the button for Return at its end.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { LockSubmit } from "./lockSubmit.tsx";
import { SecretField } from "./secretField.tsx";

//
// Props.
//

interface LockFieldProps {
  /** Whose password it is: "Password for Ada". */
  readonly label: Text;
  readonly placeholder: Text;
  readonly submitLabel: Text;
  /** How many characters are typed. */
  readonly typed: number;
  readonly isInvalid: boolean;
  /** Nothing can be typed now. */
  readonly isClosed: boolean;
  readonly canSubmit: boolean;
  readonly onSubmit: () => void;
}

//
// Component.
//

export const LockField: FC<LockFieldProps> = props => {
  const { label, placeholder, submitLabel, typed, isInvalid, isClosed, canSubmit, onSubmit } = props;

  return (
    <SecretField
      label={label}
      placeholder={placeholder}
      size="large"
      typed={typed}
      hasKeys
      isInvalid={isInvalid}
      isClosed={isClosed}
      trailing={<LockSubmit label={submitLabel} size="small" canSubmit={canSubmit} onSubmit={onSubmit} />}
      testID="lock-field"
    />
  );
};
