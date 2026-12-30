// The button for Return: at the end of the password's field, and by itself where there is no password to
// type, as the person is signed in and Return brings their own locked screen.
import { useContext, type FC } from "react";
import { arrowRight } from "@rouge-kit/icons";
import { Icon, IconButton, type ControlSize, type IconButtonVariant } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { FieldLook } from "./fieldLook.ts";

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

// The button inside a field of a look that is tried out, which is dark in both appearances (T2742).
const White = tiwi.view`
  flex
  items-center
  justify-center
  w-5
  h-5
  rounded-full
  text-white

  ${{
    ready: {
      yes: `bg-white/25`,
      no: `opacity-40`,
    },
  }}
`;

//
// Component.
//

export const LockSubmit: FC<LockSubmitProps> = props => {
  const { label, size, variant, canSubmit, onSubmit } = props;

  const { kind } = useContext(FieldLook);

  if (size === "small" && (kind === "glass" || kind === "tint" || kind === "line")) {
    return (
      <White role="none" $ready={canSubmit ? "yes" : "no"}>
        <Icon icon={arrowRight} size={12} stroke={2} />
      </White>
    );
  }
  return (
    <Hears takesPointer={canSubmit} role="none">
      <IconButton label={label} icon={arrowRight} size={size} variant={variant} isRound isDisabled={!canSubmit} testID="lock-submit" onPress={onSubmit} />
    </Hears>
  );
};
