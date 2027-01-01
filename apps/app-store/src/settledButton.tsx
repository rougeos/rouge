import { useState, type FC, type ReactNode } from "react";
import { Button, type ButtonVariant, type ControlSize } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { countsFrom } from "@rouge-kit/components/in-sight";
import { inputBegan } from "@rouge-kit/react/platform";

//
// Props.
//

interface SettledButtonProps {
  /** It came where another button was, so a press on it may have been meant for that one. */
  readonly isInPlaceOfAnother: boolean;
  readonly isDisabled: boolean;
  readonly variant?: ButtonVariant;
  readonly size?: ControlSize;
  readonly isPill?: boolean;
  /** The accessible name, where the words on it are not enough. */
  readonly label?: Text;
  readonly children: ReactNode;
  /** None while it cannot be pressed. */
  readonly onPress: (() => void) | undefined;
}

//
// Style.
//

//
// Component.
//

// Longer than the half second that a question takes no press for: the second press of a person
// who presses Install twice was seen 0.8 s after the first (T3074).
const SETTLE_MS = 1000;

/** A button that, where it takes another's place, counts only a press that began once it had been
 *  there for a moment. It looks no different; a press that does not count is not kept. */
export const SettledButton: FC<SettledButtonProps> = props => {
  const { isInPlaceOfAnother, isDisabled, variant, size, isPill, label, children, onPress } = props;
  const [shownAt] = useState(() => Date.now());
  const press = () => {
    // Assistive technology's press has no time of its own: it counts as it arrives.
    const input = inputBegan() ?? { at: Date.now(), isRepeat: false };
    if (!isInPlaceOfAnother || countsFrom(input, shownAt + SETTLE_MS)) onPress?.();
  };
  return <Button variant={variant} size={size} isPill={isPill} label={label} isDisabled={isDisabled} onPress={press}>{children}</Button>;
};
