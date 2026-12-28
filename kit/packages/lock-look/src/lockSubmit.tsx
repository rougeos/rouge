// The button for Return: at the end of the password's field, and by itself where there is no password to
// type, as the person is signed in and Return brings their own locked screen.
import type { FC } from "react";
import { arrowRight } from "@rouge-kit/icons";
import { IconButton, type ControlSize, type IconButtonVariant } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LockSubmitProps {
  readonly label: Text;
  readonly size: ControlSize;
  /** Undefined: the library's own, which the field's button has. */
  readonly variant?: IconButtonVariant;
  readonly canSubmit: boolean;
  readonly onSubmit: () => void;
}

//
// Style.
//

// What hears the pointer, on a surface that lets it through elsewhere.
const Hears = tiwi.view``;

//
// Component.
//

export const LockSubmit: FC<LockSubmitProps> = props => {
  const { label, size, variant, canSubmit, onSubmit } = props;

  return (
    <Hears takesPointer={canSubmit} role="none">
      <IconButton label={label} icon={arrowRight} size={size} variant={variant} isRound isDisabled={!canSubmit} testID="lock-submit" onPress={onSubmit} />
    </Hears>
  );
};
