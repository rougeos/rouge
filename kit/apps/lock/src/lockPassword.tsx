// The person, the field and the line under it. What was typed is a count here: the compositor has the
// letters, and it alone checks them.
import type { FC } from "react";
import { plural, t, type Text } from "@rouge-kit/intl";
import { LockField, LockPerson, LockPrompt, PROMPT } from "@rouge-kit/lock-look";
import { Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { LockState } from "./lockLine.ts";
import { useWait } from "./useWait.ts";

//
// Constants.
//

const AVATAR = { d: 96, text: 36, line: 44 } as const;

function waitMessage(seconds: number | undefined): Text {
  if (seconds === undefined) {
    return t`Too many attempts. Try again later.`;
  }
  const minutes = Math.ceil(seconds / 60);
  return minutes > 1
    ? t`Too many attempts. Try again in ${plural(minutes, { one: "# minute", other: "# minutes" })}.`
    : t`Too many attempts. Try again in ${plural(seconds, { one: "# second", other: "# seconds" })}.`;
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
  const isWaiting = check === "wait";
  const { left } = useWait(isWaiting ? until : undefined, !isResting);
  const message = check === "checking" ? t`Checking…`
    : check === "wrong" ? t`Incorrect password. Try again.`
    : isWaiting ? waitMessage(left)
    : check === "cannot" ? t`The password cannot be checked now.`
    : isCapsLockOn ? t`Caps Lock is on`
    : undefined;

  // `abs`: start, top, end, bottom.
  return (
    <>
      <Across role="none" style={{ abs: [0, top, 0, null] }}>
        <LockPerson name={name} color={color} size={AVATAR} />
      </Across>
      <Across role="none" style={{ abs: [0, top + PROMPT.person + PROMPT.gap, 0, null] }}>
        <LockPrompt message={message} isCapsLock={check === "ready"} note={t`Signed in`}>
          <LockField
            label={t`Password for ${name}`}
            placeholder={t`Password`}
            submitLabel={t`Sign In`}
            typed={typed}
            isInvalid={check === "wrong"}
            isClosed={isWaiting}
            canSubmit={typed > 0 && check !== "checking" && !isWaiting}
            onSubmit={onSubmit}
          />
        </LockPrompt>
      </Across>
    </>
  );
};
