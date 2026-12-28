// The gold as the locked screen has it: behind the time and before it on the main display, whole on the
// others.
import type { FC } from "react";
import { GoldBackground, TIME_LOOK } from "@rouge-kit/lock-look";

//
// Constants.
//

/** The id of the time, which the gold is drawn around. */
export const TIME = "lock-time";
export const CORNERS = 16;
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
}

//
// Component.
//

export const LockGold: FC<LockGoldProps> = props => {
  const { w, h, color, isMoving, part } = props;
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
    />
  );
};
