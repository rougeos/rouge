// The person, the field and the line under it. What was typed is a count here: the compositor has the
// letters, and it alone checks them.
import type { FC } from "react";
import { plural, t, type Text } from "@rouge-kit/intl";
import { LockField, LockPerson, LockPrompt, PROMPT } from "@rouge-kit/lock-look";
import { Column, CrossFade } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import type { LockState } from "./lockLine.ts";
import type { LockedPerson } from "./usePerson.ts";
import { useFieldHint } from "./useFieldHint.ts";
import { PERSON_FADE_MS, usePersonFade } from "./usePersonFade.ts";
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

/** Why a password was not taken, or a change to another person came to nothing, by the compositor's word for
 *  it. A word without a sentence of its own says what holds for each of them. */
function cannotMessage({ signIn, between }: LockState, name: string): Text {
  const why = signIn?.why ?? between?.why;

  switch (why) {
    // Asked for from one's own locked screen, it is the sign-in screen that did not come.
    case "silent": return signIn ? t`${name}’s desktop does not answer.` : t`The sign-in screen does not answer.`;
    case "memory": return t`There is not enough memory to open another desktop.`;
    case "space": return t`There is not enough room to open this account.`;
    // The word is the short code for whoever helps.
    case "image":
    case "repair":
    case "account": return t`This account cannot be opened (${why}).`;
    case "desktop": return t`The desktop did not start.`;
    default: return signIn || why === undefined ? t`The password cannot be checked now.` : t`Cannot change now.`;
  }
}

/** The quiet line, while there is no message. */
function noteOf({ isSigningOut, hasUnsaved, isSignedIn }: LockedPerson): Text | undefined {
  return isSigningOut ? t`Signing out…`
    : hasUnsaved ? t`Not everything was saved at the last sign-out.`
    : isSignedIn ? t`Signed in`
    : undefined;
}

//
// Props.
//

interface LockPasswordProps {
  readonly person: LockedPerson;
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
  const { person, top, state, onSubmit } = props;
  const { user, name, color } = person;
  const { between, check, isCapsLockOn, isResting, signIn, typed, until } = state;
  const isChecking = check === "checking";
  const { left } = useWait(until, !isResting);
  const { isSlow } = useSlowCheck(isChecking && !isResting);
  const { restKey, fadeKey } = usePersonFade(user, typed);
  const hasField = (signIn ?? between)?.hasField !== false;
  const isChanging = between?.isChanging === true;
  const { isShown: isHintShown } = useFieldHint(!hasField && !signIn && !isChanging && !isResting);
  const isCapsLock = hasField && check === "ready" && isCapsLockOn;
  // While a wait runs its time is said, also while something is typed: the recovery key is taken then too.
  const message = signIn?.isStarting ? t`Signing in…`
    : isChecking ? (isSlow ? t`Still checking. This takes longer than usual.` : t`Checking…`)
    : isChanging ? (check === "wait" ? t`One moment…` : undefined)
    : check === "cannot" ? cannotMessage(state, name)
    : isCapsLock ? t`Caps Lock is on`
    : left !== undefined ? waitMessage(left)
    : check === "wrong" ? t`Incorrect password. Try again.`
    : check === "wait" && (signIn ?? between)?.why === "closing" ? t`Still signing out. Try again in a moment.`
    // The line has one word for another check that runs and for another change.
    : check === "wait" && until === undefined ? (between ? t`Try again in a moment.` : t`Still checking. Try again in a moment.`)
    : isHintShown ? t`Click or press Escape to enter your password.`
    : undefined;

  // `abs`: start, top, end, bottom. The key is on the box around the fade: with its test id the fade itself
  // stays the same element to the renderer, and who was leaving in it goes on leaving.
  return (
    <>
      <Across key={restKey} role="none" style={{ abs: [0, top, 0, null] }}>
        <CrossFade contentKey={fadeKey} duration={PERSON_FADE_MS} testID="lock-person">
          <LockPerson name={name} color={color} size={AVATAR} />
        </CrossFade>
      </Across>
      <Across role="none" style={{ abs: [0, top + PROMPT.person + PROMPT.gap, 0, null] }}>
        <LockPrompt message={message} isCapsLock={isCapsLock} note={noteOf(person)} isNoteFading={signIn !== undefined}>
          {!hasField ? undefined : (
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
          )}
        </LockPrompt>
      </Across>
    </>
  );
};
