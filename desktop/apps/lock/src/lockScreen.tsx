// The locked screen on one display, as the owner approved it (T205, T232, T310, T1618): the gold in the
// person's color; and on the main display the time in it, the person with the field, and the bar. The sign-in
// screen is the same one with everybody's pictures beside the bar (T2398).
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { barInset, clockTop, dayTop, LeavingScreen, LockClock, LockDay, personColor, PROMPT, promptTop } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { Heard } from "./heard.tsx";
import { LockBackdrop } from "./lockBackdrop.tsx";
import { LockGoing } from "./lockGoing.tsx";
import { CORNERS, LockGold, TIME } from "./lockGold.tsx";
import type { LockState } from "./lockLine.ts";
import { LockLeave } from "./lockLeave.tsx";
import { LockLevel } from "./lockLevel.tsx";
import { LockPassword } from "./lockPassword.tsx";
import { LockStatus, SCREEN } from "./lockStatus.tsx";
import { useBattery } from "./useBattery.ts";
import { useLockMove } from "./useLockMove.ts";
import { useLockTime } from "./useLockTime.ts";
import { usePerson } from "./usePerson.ts";
import { useSceneMotion } from "./useSceneMotion.ts";

//
// Constants.
//

/** The gold's color while nobody is chosen. */
const NOBODY = personColor("");
const PROMPT_HEIGHT = PROMPT.person + PROMPT.gap + PROMPT.field + PROMPT.message;

//
// Props.
//

interface LockScreenProps {
  readonly w: number;
  readonly h: number;
  readonly state: LockState;
  /** The display with the time and the person; the others have the background alone. */
  readonly isMain: boolean;
  /** A background of the gallery in place of the gold, by its scene's name (T3174: the canvas's
   *  entry alone gives one). */
  readonly backdrop?: string;
  readonly onSubmit: () => void;
  /** By the sign-in name; undefined: somebody else, picked at the sign-in screen. */
  readonly onChoose: (user: string | undefined) => void;
}

//
// Style.
//

// The time and the date are in no picture at rest: they come in as somebody sees the screen again. (Over
// the gold the scene draws the time, and brings it in itself: lockGold.tsx.)
const Across = tiwi(Column)`
  absolute
  items-center

  ${{
    comesIn: `
      enter-fade
      duration-300
    `,
  }}
`;

//
// Component.
//

export const LockScreen: FC<LockScreenProps> = props => {
  const { w, h, state, isMain, backdrop, onSubmit, onChoose } = props;
  const { hasMoves, isArriving, isResting, join, leave, number, signIn } = state;
  // The one picture that the sign-in screen leaves and the person's desktop begins with (T2765): the gold, the
  // time, the person, an empty field and "Signing in…".
  const isHandOver = isArriving || signIn?.isStarting === true;
  const isSharedClock = isArriving || signIn !== undefined;
  const { person, hasOtherAccount } = usePerson(signIn);
  const color = person?.color ?? NOBODY;
  const { battery } = useBattery(!isResting);
  const { isMoving } = useSceneMotion(number, hasMoves && !isResting);
  const now = useLockTime(isMain && !isResting);
  const { leaving } = useLockMove(state);

  // `abs`: start, top, end, bottom.
  return (
    <LeavingScreen w={w} h={h} testID={SCREEN} label={!isMain ? undefined : signIn ? t`Sign In` : t`Lock Screen`} leaving={leaving} isTimeInScene={!backdrop}>
      {motion => ({
        background: backdrop ? <LockBackdrop w={w} h={h} name={backdrop} isMoving={isMoving} isSharedClock={isSharedClock} /> : <LockGold w={w} h={h} color={color} isMoving={isMoving} isSharedClock={isSharedClock} isInPlace={isArriving} part={isMain ? "behind" : "whole"} motion={motion} />,
        clock: now ? (
          <Across $comesIn={!isArriving} role="none" style={{ abs: [0, clockTop(h), 0, null] }}>
            <LockClock label={t`${now.time}, ${now.date}`} timeID={TIME} minutes={now.minutes} hasMoves={hasMoves} />
          </Across>
        ) : undefined,
        day: now ? (
          <Across $comesIn={!isArriving} role="none" style={{ abs: [0, clockTop(h) + dayTop(false), 0, null] }}>
            <LockDay date={now.date} isLarge={false} />
          </Across>
        ) : undefined,
        front: isMain && !backdrop ? <LockGold w={w} h={h} color={color} isMoving={isMoving} isSharedClock={isSharedClock} isInPlace={isArriving} part="front" motion={motion} /> : undefined,
        content: !isMain ? undefined : (
          <Heard state={state}>
            {leave?.is === "begun" ? <LockGoing what={leave.what} top={promptTop(h, PROMPT_HEIGHT) + PROMPT.person + PROMPT.gap} /> : (
              <>
                {person ? <LockPassword person={person} top={promptTop(h, PROMPT_HEIGHT)} state={state} onSubmit={onSubmit} /> : undefined}
                {/* The bar and everybody's pictures, which the desktop that a sign-in brings does not have. */}
                {isHandOver ? undefined : <LockStatus inset={barInset(CORNERS)} battery={battery} hasOtherAccount={hasOtherAccount} state={state} onChoose={onChoose} />}
                <LockLeave inset={barInset(CORNERS)} leave={leave} hasJoinFailed={join === "failed"} isSignIn={signIn !== undefined} />
                <LockLevel w={w} h={h} isResting={isResting} />
              </>
            )}
          </Heard>
        ),
      })}
    </LeavingScreen>
  );
};
