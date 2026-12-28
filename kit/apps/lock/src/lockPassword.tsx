// The person, the field and the line under it. What was typed is a count here: the compositor has the
// letters, and it alone checks them.
import type { FC } from "react";
import { plural, t, type Text } from "@rouge-kit/intl";
import { LockField, LockPerson, LockPrompt, PROMPT } from "@rouge-kit/lock-look";
import { Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { LockState } from "./lockLine.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";

//
// Constants.
//

const AVATAR = { d: 96, text: 36, line: 44 } as const;

function waitMessage(seconds: number): Text {
  if (seconds <= 60) {
    return t`Too many attempts. Try again in ${plural(seconds, { one: "# second", other: "# seconds" })}.`;
  }
  const all = Math.ceil(seconds / 60);
  const hours = Math.floor(all / 60);
  const minutes = all % 60;
  if (hours === 0) {
    return t`Too many attempts. Try again in ${plural(minutes, { one: "# minute", other: "# minutes" })}.`;
  }
  return minutes === 0
    ? t`Too many attempts. Try again in ${plural(hours, { one: "# hour", other: "# hours" })}.`
    : t`Too many attempts. Try again in ${plural(hours, { one: "# hour", other: "# hours" })} ${plural(minutes, { one: "# minute", other: "# minutes" })}.`;
}

//
// Props.
//

interface LockPasswordProps {
  readonly name: string;
  readonly color: string;
  /** From the display's top. */
  readonly top: number;
  readonly state: LockState;
  readonly onSubmit: () => void;
}

//
// Style.
//

const Across = tiwi(Column)`
  absolute
  items-center
`;

//
// Component.
//

export const LockPassword: FC<LockPasswordProps> = props => {
  const { name, color, top, state, onSubmit } = props;
  const { check, isCapsLockOn, isResting, typed, until } = state;
  const isChecking = check === "checking";
  const { left } = useWait(until, !isResting);
  const { isSlow } = useSlowCheck(isChecking && !isResting);
  const isCapsLock = check === "ready" && isCapsLockOn;
  // While a wait runs its time is said, also while something is typed: the recovery key is taken then too.
  const message = isChecking ? (isSlow ? t`Still checking. This takes longer than usual.` : t`Checking…`)
    : check === "cannot" ? t`The password cannot be checked now.`
    : isCapsLock ? t`Caps Lock is on`
    : left !== undefined ? waitMessage(left)
    : check === "wrong" ? t`Incorrect password. Try again.`
    : check === "wait" && until === undefined ? t`Still checking. Try again in a moment.`
    : undefined;

  // `abs`: start, top, end, bottom.
  return (
    <>
      <Across role="none" style={{ abs: [0, top, 0, null] }}>
        <LockPerson name={name} color={color} size={AVATAR} />
      </Across>
      <Across role="none" style={{ abs: [0, top + PROMPT.person + PROMPT.gap, 0, null] }}>
        <LockPrompt message={message} isCapsLock={isCapsLock} note={t`Signed in`}>
          <LockField
            label={t`Password for ${name}`}
            placeholder={t`Password`}
            submitLabel={t`Sign In`}
            typed={typed}
            isInvalid={check === "wrong" && left === undefined}
            isClosed={left !== undefined && typed === 0 && !isChecking}
            canSubmit={typed > 0 && !isChecking}
            onSubmit={onSubmit}
          />
        </LockPrompt>
      </Across>
    </>
  );
};
