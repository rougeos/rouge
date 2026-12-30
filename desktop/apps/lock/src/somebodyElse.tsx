// The way to another person from one's own locked screen, beside its bar, where the others' pictures will
// stand (T2316). A press asks for the sign-in screen, and the compositor and the account service decide.
import { useContext, type FC } from "react";
import { Icon, Pressable, Tooltip } from "@rouge-kit/components";
import { usersRound } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { GlassLook, LockGlass } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** Its `testID`, by which the bar's keys come to it (useBarKeys.ts). */
export const SOMEBODY_ELSE = "lock-somebody-else";

//
// Props.
//

interface SomebodyElseProps {
  /** Somebody is asked for already. */
  readonly isDisabled: boolean;
  readonly onPress: () => void;
}

//
// Style.
//

// 32 pt, the bar's height, in the ring of the people's pictures (lock-look, lockPeople.tsx).
const Ring = tiwi(Pressable)`
  flex
  items-center
  justify-center
  w-8
  h-8
  rounded-full
  border-2
  border-white/35
  text-white

  ${{
    disabled: `opacity-40`,
  }}
`;

// All of it that hears the pointer, on a surface that lets it through elsewhere.
const Place = tiwi.view``;

//
// Component.
//

export const SomebodyElse: FC<SomebodyElseProps> = props => {
  const { isDisabled, onPress } = props;
  const glass = useContext(GlassLook);

  // It never has the keyboard, which is the compositor's: the bar's keys come to it.
  return (
    <Place takesPointer role="none" appearance={glass && "dark"}>
      <Tooltip label={t`Sign In as Someone Else`} side="bottom">
        <Ring label={t`Sign In as Someone Else`} isDisabled={isDisabled} isFocusable={false} testID={SOMEBODY_ELSE} $disabled={isDisabled} onPress={onPress}>
          <LockGlass isField={false} />
          <Icon icon={usersRound} size={16} stroke={2} />
        </Ring>
      </Tooltip>
    </Place>
  );
};
