// The locked screen on one display, as the owner approved it (T205, T232, T310, T1618): the gold in the
// person's color; and on the main display the time in it, the person with the field, and the bar.
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { barInset, clockTop, dayTop, LeavingScreen, LockClock, LockDay, PROMPT, promptTop } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { CORNERS, LockGold, TIME } from "./lockGold.tsx";
import type { LockState } from "./lockLine.ts";
import { LockLeave } from "./lockLeave.tsx";
import { LockLevel } from "./lockLevel.tsx";
import { LockPassword } from "./lockPassword.tsx";
import { LockStatus } from "./lockStatus.tsx";
import { SCREEN } from "./useBarKeys.ts";
import { useBattery } from "./useBattery.ts";
import { useLockTime } from "./useLockTime.ts";
import { usePerson } from "./usePerson.ts";
import { useSceneMotion } from "./useSceneMotion.ts";

//
// Constants.
//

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

export const LockScreen: FC<LockScreenProps> = props => {
  const { w, h, state, isMain, onSubmit } = props;
  const { isResting, layout, leave, number } = state;
  const { name, color } = usePerson();
  const { battery } = useBattery(!isResting);
  const { isMoving } = useSceneMotion(number, !isResting && battery?.state !== "discharging");
  const now = useLockTime(isMain && !isResting);

  // `leaving`: the way into the desktop is T2220's. `abs`: start, top, end, bottom.
  return (
    <LeavingScreen w={w} h={h} testID={SCREEN} label={isMain ? t`Lock Screen` : undefined} leaving={undefined} isTimeInScene>
      {() => ({
        background: <LockGold w={w} h={h} color={color} isMoving={isMoving} part={isMain ? "behind" : "whole"} />,
        clock: now ? (
          <>
            <Across role="none" style={{ abs: [0, clockTop(h), 0, null] }}>
              <LockClock label={t`${now.time}, ${now.date}`} timeID={TIME} minutes={now.minutes} />
            </Across>
            <Across role="none" style={{ abs: [0, clockTop(h) + dayTop(false), 0, null] }}>
              <LockDay date={now.date} isLarge={false} />
            </Across>
          </>
        ) : undefined,
        front: isMain ? <LockGold w={w} h={h} color={color} isMoving={isMoving} part="front" /> : undefined,
        content: isMain ? (
          <>
            <LockPassword name={name} color={color} top={promptTop(h, PROMPT_HEIGHT)} state={state} onSubmit={onSubmit} />
            <LockStatus inset={barInset(CORNERS)} battery={battery} layout={layout} isResting={isResting} isAsking={leave?.is === "asks"} />
            <LockLeave inset={barInset(CORNERS)} leave={leave} />
            <LockLevel w={w} h={h} isResting={isResting} />
          </>
        ) : undefined,
      })}
    </LeavingScreen>
  );
};
