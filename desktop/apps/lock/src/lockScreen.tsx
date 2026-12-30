// The locked screen on one display, as the owner approved it (T205, T232, T310, T1618): the gold in the
// person's color; and on the main display the time in it, the person with the field, and the bar. The sign-in
// screen is the same one with everybody's pictures beside the bar (T2398).
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { barInset, clockTop, dayTop, LeavingScreen, LockClock, LockDay, personColor, PROMPT, promptTop } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { Heard } from "./heard.tsx";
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

// The bar and everybody's pictures, which the desktop that a sign-in brings does not have: they go as it starts.
const Extras = tiwi.view`
  absolute
  inset-0
  exit-fade
  duration-200
`;

//
// Component.
//

export const LockScreen: FC<LockScreenProps> = props => {
  const { w, h, state, isMain, onSubmit, onChoose } = props;
  const { hasMoves, isArriving, isResting, join, leave, number, signIn } = state;
  // The one picture that the sign-in screen leaves and the person's desktop begins with (T2765): the gold, the
  // time, the person, an empty field and "Signing in…".
  const isHandOver = isArriving || signIn?.isStarting === true;
  const isSharedClock = isArriving || signIn !== undefined;
  const { person } = usePerson(signIn);
  const color = person?.color ?? NOBODY;
  const { battery } = useBattery(!isResting);
  const { isMoving } = useSceneMotion(number, !isResting && battery?.state !== "discharging");
  const now = useLockTime(isMain && !isResting);
  const { leaving } = useLockMove(state);

  // `abs`: start, top, end, bottom.
  return (
    <LeavingScreen w={w} h={h} testID={SCREEN} label={!isMain ? undefined : signIn ? t`Sign In` : t`Lock Screen`} leaving={leaving} isTimeInScene>
      {motion => ({
        background: <LockGold w={w} h={h} color={color} isMoving={isMoving} isSharedClock={isSharedClock} isInPlace={isArriving} part={isMain ? "behind" : "whole"} motion={motion} />,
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
        front: isMain ? <LockGold w={w} h={h} color={color} isMoving={isMoving} isSharedClock={isSharedClock} isInPlace={isArriving} part="front" motion={motion} /> : undefined,
        content: !isMain ? undefined : (
          <Heard>
            {leave?.is === "begun" ? <LockGoing what={leave.what} top={promptTop(h, PROMPT_HEIGHT) + PROMPT.person + PROMPT.gap} /> : (
              <>
                {person ? <LockPassword person={person} top={promptTop(h, PROMPT_HEIGHT)} state={state} onSubmit={onSubmit} /> : undefined}
                {isHandOver ? undefined : (
                  <Extras role="none">
                    <LockStatus inset={barInset(CORNERS)} battery={battery} state={state} onChoose={onChoose} />
                  </Extras>
                )}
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
