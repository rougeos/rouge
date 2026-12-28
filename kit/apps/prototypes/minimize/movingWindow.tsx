// A window on its way as one picture (T1941). Its width is on one spring; its height and its straight path
// are on another. The bend is the difference of the two: the outermost box runs to the whole bend on the
// first, and the box in it takes the same back on the second, so that together they are nothing at both
// ends. All of it is there before the window leaves, or it would start at the size the window ends at.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Rect, Springs } from "./way.ts";
import type { Ground, WindowLook } from "./window-looks.tsx";
import { WindowPicture } from "./windowPicture.tsx";

//
// Props.
//

interface MovingWindowProps {
  readonly look: WindowLook;
  readonly ground: Ground;
  /** On the desktop, and in the dock. */
  readonly place: Rect;
  readonly slot: Rect;
  /** How its path bends (way.ts). */
  readonly bend: readonly [number, number];
  readonly isAway: boolean;
  /** Undefined: it is not on its way, and is there at once, unseen. */
  readonly springs: Springs | undefined;
  readonly hasFilm: boolean;
  readonly testID: string;
}

//
// Style.
//

// There or not, in one frame: on the springs of what is in it, it would fade as it leaves.
const Layer = tiwi.view`
  absolute
  inset-0

  ${{
    shown: {
      no: "opacity-0",
      yes: "",
    },
  }}
`;

const Box = tiwi.view`
  absolute
`;

const Body = tiwi.view`
  absolute
  top-0
  h-full
`;

//
// Component.
//

export const MovingWindow: FC<MovingWindowProps> = props => {
  const { look, ground, place, slot, bend, isAway, springs, hasFilm, testID } = props;
  const to = isAway ? slot : place;
  const [bx, by] = isAway ? bend : [0, 0];
  const lead = springs ? [springs.lead, 0] as [number, number] : undefined;
  const path = springs ? [springs.path, 0] as [number, number] : undefined;
  return (
    <Layer role="none" aria-hidden $shown={springs ? "yes" : "no"}>
      <Box role="none" spring={lead} style={{ abs: [bx, by], w: 0, h: 0 }}>
        <Box role="none" spring={path} style={{ abs: [to.x + to.w / 2 - bx, to.y - by], w: 0, h: to.h }}>
          <Body role="none" testID={testID} spring={lead} style={{ abs: [-to.w / 2, 0], w: to.w }}>
            <WindowPicture look={look} ground={ground} place={place} hasFilm={hasFilm} isPlaying={springs != null} />
          </Body>
        </Box>
      </Box>
    </Layer>
  );
};
