// Under the bar: the question before a restart or a shutdown that was started here, that it is being done, and why
// it came to nothing, or a network that could not be joined (T2219). It names no app, no network and nobody, as
// anyone can read it; at the sign-in screen alone it says who is signed in, of those who are on it (T2455).
import type { FC } from "react";
import { Button, Column, PressableContext, Row, Text } from "@rouge-kit/components";
import { t, type Text as Label } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { calledName } from "./calledName.ts";
import type { LockLeave as Leave } from "./lockLine.ts";
import { asButton, useHeard } from "./useHeard.ts";
import { useLeaveKeys } from "./useLeaveKeys.ts";

//
// Constants.
//

/** The bar's height, and the space under it. */
const UNDER_BAR = 32 + 8;

function sentence({ what, is, signedIn }: Leave): Label {
  if (is === "work") {
    return t`Some apps are still open. Unlock the screen first.`;
  }
  if (is === "people") {
    return signedIn ? t`Everybody has to sign out first.` : t`Other people are signed in. Unlock the screen first.`;
  }
  if (is === "held") {
    return t`The computer has to finish something first. Try again in a few minutes.`;
  }
  return what === "sleep" ? t`The computer could not go to sleep.`
    : what === "restart" ? t`The computer could not be restarted.`
    : t`The computer could not be shut down.`;
}

//
// Props.
//

interface LockLeaveProps {
  /** The bar's distance from the display's edges. */
  readonly inset: number;
  readonly leave: Leave | undefined;
  readonly hasJoinFailed: boolean;
  /** The sign-in screen has no apps to close. */
  readonly isSignIn: boolean;
}

//
// Style.
//

// As a popover (popover.tsx of the library), which takes the keyboard and is not for here.
const Card = tiwi(Column)`
  absolute
  w-72
  gap-1
  p-3
  rounded-xl
  corner-continuous
  bg-surface-1
  dark:bg-surface-2
  border-hairline
  border-line-1
  dark:border-line-2
  shadow-menu
  text-primary
`;

const Title = tiwi(Text)`
  font-semibold
`;

const Sentence = tiwi(Text)`
  whitespace-normal
`;

// On one line, however long it is.
const Name = tiwi(Text)`
  font-medium
`;

const Buttons = tiwi(Row)`
  justify-end
  gap-2
  pt-3
`;

//
// Component.
//

export const LockLeave: FC<LockLeaveProps> = props => {
  const { inset, leave, hasJoinFailed, isSignIn } = props;
  const isAsking = leave?.is === "asks";
  const { choice, answer } = useLeaveKeys(isAsking);

  const top = inset + UNDER_BAR;
  const isRestart = leave?.what === "restart";
  const question = isRestart ? t`Restart?` : t`Shut Down?`;
  const yes = isRestart ? t`Restart` : t`Shut Down`;
  const signedIn = leave?.signedIn;
  const others = !signedIn || signedIn.others === 0 ? undefined : signedIn.others === 1 ? t`Somebody else` : t`Other people`;
  const isFailed = leave !== undefined && !isAsking && leave.is !== "goes" && leave.is !== "begun";
  useHeard(...(isAsking ? [question, isSignIn ? undefined : t`Open apps will be closed.`]
    : isFailed ? [sentence(leave), signedIn ? t`Still signed in:` : undefined, ...(signedIn?.people.map(calledName) ?? []), others, leave.hasClosed ? t`Some apps may have been closed.` : undefined]
    : leave?.is === "goes" && leave.what !== "sleep" ? [isRestart ? t`Restarting…` : t`Shutting down…`]
    : hasJoinFailed ? [t`The network could not be joined.`] : []));
  // The button that Return presses: the one the keys have gone to, else yes.
  useHeard(isAsking ? asButton(choice === "no" ? t`Cancel` : yes) : undefined);
  // `abs`: start, top, end, bottom.
  if (leave === undefined || (leave.is === "goes" && leave.what === "sleep")) {
    return hasJoinFailed ? (
      <Card takesPointer role="group" testID="lock-join" style={{ abs: [null, top, inset, null] }}>
        <Sentence>{t`The network could not be joined.`}</Sentence>
      </Card>
    ) : undefined;
  }
  return (
    <Card takesPointer role={isAsking ? "dialog" : "group"} aria-label={isAsking ? question : undefined} testID="lock-leave" style={{ abs: [null, top, inset, null] }}>
      {isAsking ? (
        <>
          <Title>{question}</Title>
          {isSignIn ? undefined : <Sentence>{t`Open apps will be closed.`}</Sentence>}
          <Buttons role="none">
            <PressableContext.Provider value={{ hasKeys: choice === "no" }}>
              <Button testID="lock-leave-no" onPress={() => answer(false)}>{t`Cancel`}</Button>
            </PressableContext.Provider>
            <PressableContext.Provider value={{ hasKeys: choice === "yes" }}>
              <Button variant="primary" testID="lock-leave-yes" onPress={() => answer(true)}>{yes}</Button>
            </PressableContext.Provider>
          </Buttons>
        </>
      ) : leave.is === "goes" ? (
        <Sentence>{isRestart ? t`Restarting…` : t`Shutting down…`}</Sentence>
      ) : (
        <>
          <Sentence>{sentence(leave)}</Sentence>
          {signedIn ? <Sentence>{t`Still signed in:`}</Sentence> : undefined}
          {signedIn?.people.map(person => <Name key={person.user}>{calledName(person)}</Name>)}
          {others ? <Name>{others}</Name> : undefined}
          {leave.hasClosed ? <Sentence>{t`Some apps may have been closed.`}</Sentence> : undefined}
        </>
      )}
    </Card>
  );
};
