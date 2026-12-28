// The made-up film that plays in a window of the minimize round (T1941): a boat that crosses the sea,
// drawn from plain shapes in shares of its box, so that it plays on while the window shrinks. Where it is
// comes from the clock: the film in a window and in its moving picture are at the same place.
import type { FC } from "react";
import { isSnapshot, useTicker } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const LOOP_MS = 9000, TICK_MS = 33;
/** Between two pictures of a film that stands still: longer than anyone looks at it. */
const STILL_MS = 86_400_000;

//
// Props.
//

interface MovieProps {
  /** False: it stands still, at the place it had when it was last drawn. */
  readonly isPlaying: boolean;
}

//
// Style.
//

const Screen = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  bg-linear-to-b
  from-[#7eb6e8]
  to-[#f3d9b8]
`;

const Sea = tiwi.view`
  absolute
  inset-x-0
  bottom-0
  h-[38%]
  bg-linear-to-b
  from-[#2f7fa6]
  to-[#174b70]
`;

const Sun = tiwi.view`
  absolute
  rounded-full
  bg-[#fff3cf]
`;

const Sail = tiwi.view`
  absolute
  bg-[#faf6ee]
`;

const Hull = tiwi.view`
  absolute
  rounded-b-full
  bg-[#a83e30]
`;

const Played = tiwi.view`
  absolute
  start-0
  bottom-0
  h-[2%]
  bg-white/90
`;

//
// Component.
//

export const Movie: FC<MovieProps> = props => {
  const { isPlaying } = props;
  useTicker(isPlaying ? TICK_MS : STILL_MS);
  const at = isSnapshot() ? 0.4 : (Date.now() % LOOP_MS) / LOOP_MS;
  const share = (x: number) => `${(x * 100).toFixed(2)}%`;
  const boat = 1.3 * at - 0.2, rock = 0.008 * Math.sin(at * 40);
  return (
    <Screen role="none">
      <Sun role="none" style={{ abs: [share(0.72), share(0.14)], w: "9%", h: "16%" }} />
      <Sea role="none" />
      <Sail role="none" style={{ abs: [share(boat + 0.085), share(0.3 + rock)], w: "7%", h: "31%" }} />
      <Sail role="none" style={{ abs: [share(boat + 0.03), share(0.4 + rock)], w: "4.5%", h: "21%" }} />
      <Hull role="none" style={{ abs: [share(boat), share(0.63 + rock)], w: "19%", h: "9%" }} />
      <Played role="none" style={{ w: share(at) }} />
    </Screen>
  );
};
