// The password's field where somebody else takes the password (T2218): the library's own field, with as
// many dots as it is told, drawn with the focus, and the button for Return at its end. It has no
// keyboard and knows no letter: whoever draws it has only the count.
//
// No caret: one that blinks would wake the computer twice a second, all night.
import type { FC } from "react";
import { arrowRight } from "@rouge-kit/icons";
import { IconButton, Preview, TextInput } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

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
// Style.
//

// All of the field that hears the pointer, on a surface that lets it through elsewhere.
const Submit = tiwi.view``;

//
// Component.
//

export const LockField: FC<LockFieldProps> = props => {
  const { label, placeholder, submitLabel, typed, isInvalid, isClosed, canSubmit, onSubmit } = props;

  // `Preview`: the field is shown focused, and has no focus.
  return (
    <Preview>
      <TextInput
        label={label}
        value={"•".repeat(typed)}
        placeholder={placeholder}
        size="large"
        isSecure
        isInvalid={isInvalid}
        isDisabled={isClosed}
        forceState={isClosed ? undefined : ["focus"]}
        trailing={
          <Submit takesPointer role="none">
            <IconButton label={submitLabel} icon={arrowRight} size="small" isRound isDisabled={!canSubmit} testID="lock-submit" onPress={onSubmit} />
          </Submit>
        }
        testID="lock-field"
      />
    </Preview>
  );
};
