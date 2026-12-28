// The gold as the locked screen has it: behind the time and before it on the main display, whole on the
// others.
import type { FC } from "react";
import { GoldBackground, TIME_LOOK, type SceneMotion } from "@rouge-kit/lock-look";

//
// Constants.
//

/** The id of the time, which the gold is drawn around. */
export const TIME = "lock-time";
export const CORNERS = 16;
/** How long the time and the date take to come in, in seconds. */
export const TIME_IN = 0.3;
const VEIL = 0.3;

//
// Props.
//

interface LockGoldProps {
  readonly w: number;
  readonly h: number;
  /** `#rrggbb`. */
  readonly color: string;
  readonly isMoving: boolean;
  readonly part: "whole" | "behind" | "front";
  readonly motion: SceneMotion;
}

//
// Component.
//

export const LockGold: FC<LockGoldProps> = props => {
  const { w, h, color, isMoving, part, motion } = props;
  const isWhole = part === "whole";

  return (
    <GoldBackground
      w={w}
      h={h}
      color={color}
      speed={1}
      density="medium"
      isHeld={!isMoving}
      cornerRadius={CORNERS}
      veil={part === "front" ? undefined : VEIL}
      shapeOf={isWhole ? undefined : TIME}
      layer={isWhole ? undefined : part}
      timeLook={part === "front" ? TIME_LOOK : undefined}
      timeIn={part === "front" ? TIME_IN : undefined}
      timeBlur={part === "front" ? motion.blur : undefined}
      isEntering={motion.isEntering}
      isReversed={motion.isReversed}
      enterAt={motion.enterAt}
      enterLength={motion.enterLength}
      travel={motion.travel}
      curve={motion.curve}
      streak={motion.streak}
      lensFade={motion.lensFade}
    />
  );
};
