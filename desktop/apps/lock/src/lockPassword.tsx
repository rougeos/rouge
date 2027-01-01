// The person, the field and the line under it. What was typed is a count here: the compositor has the
// letters, and it alone checks them.
import type { FC } from "react";
import { t, type Text } from "@rouge-kit/intl";
import { LockField, LockPerson, LockPrompt, LockSubmit, PROMPT } from "@rouge-kit/lock-look";
import { Column, CrossFade, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { besideName, calledName } from "./calledName.ts";
import { changedPasswordMessage } from "./changedPassword.ts";
import type { LockState } from "./lockLine.ts";
import type { LockedPerson } from "./usePerson.ts";
import { useFieldHint } from "./useFieldHint.ts";
import { asButton, useHeard, useHeardOnce } from "./useHeard.ts";
import { useNow } from "./useNow.ts";
import { PERSON_FADE_MS, usePersonFade } from "./usePersonFade.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";
import { waitMessage } from "./waitMessage.ts";

//
// Constants.
//

const AVATAR = { d: 96, text: 36, line: 44 } as const;

/** Why a password was not taken, or a change to another person came to nothing, by the compositor's word for
 *  it. A word without a sentence of its own says what holds for each of them. */
function cannotMessage({ signIn, between }: LockState, name: string): Text {
  const why = (signIn ?? between)?.why;

  switch (why) {
    case undefined: return t`The password cannot be checked now.`;
    // Asked for from one's own locked screen, it is the sign-in screen that did not come.
    case "silent": return signIn ? t`${name}’s desktop does not answer.` : t`The sign-in screen does not answer.`;
    // Beside a desktop that is open, as one's own is on a locked screen, somebody can make room. No name, and no app's.
    case "memory": return signIn?.people.every(p => !p.isSignedIn) ? t`There is not enough memory to open the desktop.` : t`There is not enough memory until someone signs out or closes apps.`;
    case "space": return t`There is not enough room to open this account.`;
    // The word is the short code for whoever helps.
    case "image":
    case "repair":
    case "account": return t`This account cannot be opened (${why}).`;
    case "desktop": return t`The desktop did not start.`;
    default: return signIn ? t`Signing in did not work.` : t`Cannot change now.`;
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

// The field's place, as tall as it is.
const FieldPlace = tiwi(Row)`
  w-full
  h-7
  items-center
  justify-center
`;

//
// Component.
//

export const LockPassword: FC<LockPasswordProps> = props => {
  const { person, top, state, onSubmit } = props;
  const { user, color } = person;
  const { between, check, isArriving, isCapsLockOn, isResting, passwordSet, signIn, typings, until } = state;
  // As the desktop comes, on both sides of the hand-over (lockScreen.tsx): no dots, whose number this person's
  // desktop is never told, and nothing under the field but that it comes.
  const isHandOver = isArriving || signIn?.isStarting === true;
  const typed = isHandOver ? 0 : state.typed;
  const name = calledName(person);
  const isChecking = !isHandOver && check === "checking";
  const hasField = (signIn ?? between)?.hasField !== false;
  const { left, isUnknown } = useWait(until, hasField && !isResting);
  const { isSlow } = useSlowCheck(isChecking && !isResting);
  const { now } = useNow();
  const { restKey, fadeKey } = usePersonFade(user, typings);
  const isChanging = between?.isChanging === true;
  const { isShown: isHintShown } = useFieldHint(!hasField && !signIn && !isChanging && !isResting);
  const isCapsLock = hasField && check === "ready" && left === undefined && isCapsLockOn;
  // While a wait runs its time is said, also while something is typed: the recovery key is taken then too.
  const message = isHandOver ? t`Signing in…`
    : person.isFromEarlierVersion ? t`This account was made with an earlier version of the system and can’t be opened by this one.`
    : isChecking ? (isSlow ? t`Still checking. This takes longer than usual.` : t`Checking…`)
    : isChanging ? (check === "wait" ? t`One moment…` : undefined)
    : check === "cannot" ? cannotMessage(state, name)
    : left !== undefined ? waitMessage(left)
    : isUnknown && check !== "ready" ? t`Too many attempts. Try again later.`
    : isCapsLock ? t`Caps Lock is on`
    : check === "wrong" ? passwordSet ? changedPasswordMessage(passwordSet, now) : t`Incorrect password. Try again.`
    : check === "wait" && (signIn ?? between)?.why === "closing" ? t`Still signing out. Try again in a moment.`
    // The line has one word for another check that runs and for another change.
    : check === "wait" && until === undefined ? (between ? t`Try again in a moment.` : t`Another check is going on. Try again in a moment.`)
    : isHintShown ? t`Click or press Escape to enter your password.`
    : undefined;
  // Said of them with their name, each time they are come to, also after another of whom it holds.
  const isNeverOpened = !isHandOver && person.isFromEarlierVersion;
  const note = isHandOver || isNeverOpened ? undefined : noteOf(person);
  // Whose the field is, or what stands in its place. At rest nobody is there, and it is said again as one comes.
  useHeard(...(isResting || isArriving ? [] : [hasField ? t`Password for ${name}` : name, signIn?.canContinue ? asButton(t`Continue as ${name}`) : undefined, note, isNeverOpened ? message : undefined]));
  // A wait's length is said once, as it begins to show: not at each step of its count.
  const isWaitShown = !signIn?.isStarting && !isChecking && !isChanging && check !== "cannot" && left !== undefined;
  useHeard(isResting || isWaitShown || isNeverOpened ? undefined : message);
  useHeardOnce(isResting ? undefined : until, isWaitShown ? waitMessage(left) : undefined);

  // `abs`: start, top, end, bottom. The key is on the box around the fade: with its test id the fade itself
  // stays the same element to the renderer, and who was leaving in it goes on leaving.
  return (
    <>
      <Across key={restKey} role="none" style={{ abs: [0, top, 0, null] }}>
        <CrossFade contentKey={fadeKey} duration={PERSON_FADE_MS} testID="lock-person">
          <LockPerson name={person.name} beside={besideName(person)} color={color} size={AVATAR} label={hasField ? undefined : name} />
        </CrossFade>
      </Across>
      <Across role="none" style={{ abs: [0, top + PROMPT.person + PROMPT.gap, 0, null] }}>
        <LockPrompt message={message} isCapsLock={isCapsLock} note={note} whose={user} isNoteFading={signIn !== undefined}>
          {signIn?.canContinue ? (
            <FieldPlace role="none">
              <LockSubmit label={t`Continue as ${name}`} size="large" variant="primary" canSubmit onSubmit={onSubmit} />
            </FieldPlace>
          ) : !hasField ? undefined : (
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
