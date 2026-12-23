// What moves when the now-playing panel grows out of the item and back (T313): the shape, the
// panel's content and the item each sit in one, so all three move together on the curve the owner
// tries (NowPlayingGrow: a spring, or a time and how strongly it eases in and out). Its place,
// size and scale are its caller's style.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { NowPlayingGrow } from "./nowPlaying.ts";

//
// Constants.
//

/** Each eased time's variant below; another time is played as the middle one. */
const DURATIONS: Record<number, "short" | "middle" | "long"> = { 200: "short", 300: "middle", 400: "long" };

//
// Props.
//

interface NowPlayingMoverProps {
  readonly grow: NowPlayingGrow;
  /** Its changes move on the grow's curve; otherwise they land at once (a change of its content's
   *  size at rest). */
  readonly isMoving: boolean;
  /** Its place, size and scale, as an element's style. */
  readonly style: Record<string, unknown>;
  readonly children: ReactNode;
}

//
// Style.
//

// The curves are stand-ins until the framework plays an ease-in-out on moves and sizes (T339):
// each has a hair of dip at its start (-0.001) only so that the style resolver plays it exactly as
// a timed curve; a curve that stays inside 0..1 is drawn as a spring, which only eases out. Being
// timed, it does not carry its speed when it is turned around half-way.
const Mover = tiwi.view`
  transition
  ${{
    duration: {
      short: `duration-200`,
      middle: `duration-300`,
      long: `duration-[400ms]`,
    },
    curve: {
      medium: `ease-[cubic-bezier(0.65,-0.001,0.35,1)]`,
      strong: `ease-[cubic-bezier(0.8,-0.001,0.2,1)]`,
      strongest: `ease-[cubic-bezier(0.9,-0.001,0.1,1)]`,
      // The reference app's curve: it stays inside 0..1, so it is drawn as its spring equivalent
      // (of its time, with no bounce), which keeps its speed when turned around.
      reference: `ease-[cubic-bezier(0.22,0.61,0.36,1)]`,
    },
  }}
`;

// Its spring is its `spring` prop, of the grow's time and bounce (none: nothing moves). A spring
// keeps its speed when it is turned around half-way.
const SpringMover = tiwi.view``;

//
// Component.
//

export const NowPlayingMover: FC<NowPlayingMoverProps> = props => {
  const { grow, isMoving, style, children } = props;

  if (!isMoving || grow.curve === "spring") {
    return (
      <SpringMover role="none" spring={isMoving ? [grow.duration / 1000, grow.bounce] : undefined} style={style}>
        {children}
      </SpringMover>
    );
  }
  return (
    <Mover role="none" $duration={DURATIONS[grow.duration] ?? "middle"} $curve={grow.curve} style={style}>
      {children}
    </Mover>
  );
};
