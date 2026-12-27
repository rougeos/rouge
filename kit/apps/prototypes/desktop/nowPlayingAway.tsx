// What is playing, as it stands in the bar, going into the panel as the panel grows out of it and
// coming back (T313): the item in the bar, or each of the two pieces beside a notch. One code for
// both (T194; the owner, 2026-12-22: "The expand now playing animation is completely different in
// Notch mode, there's no reason why. It should be the same code."). It grows with the panel's
// shape, as a point of the shape's start box grown into its end box would: its middle moves with
// the box's middle and away from it as the box widens, and it scales as the box does. It fades out
// as the panel starts out and back in on the way back, on the grow's fades, with a blur or plain.
import type { FC, ReactNode } from "react";
import { NowPlayingFade } from "./nowPlayingFade.tsx";
import { NowPlayingMover } from "./nowPlayingMover.tsx";
import type { NowPlayingBox } from "./nowPlayingGrowth.tsx";
import type { NowPlayingGrow } from "./nowPlaying.ts";

//
// Props.
//

interface NowPlayingAwayProps {
  /** How the panel grows out and back: its curve and its fades. */
  readonly grow: NowPlayingGrow;
  /** Its changes move on the grow's curve and fades; otherwise they land at once. */
  readonly isMoving: boolean;
  /** The panel's shape at its start (around what is in the bar) and at its end. */
  readonly from: NowPlayingBox;
  readonly to: NowPlayingBox;
  /** How far the panel has grown, 0 at its start to 1 out. */
  readonly grown: number;
  /** How much of it shows, 0 to 1. */
  readonly shown: number;
  /** How much it blurs when faded out, in points; 0 for a plain fade. */
  readonly blur: number;
  /** Its middle, on the screen, when it is not the start box's (a piece beside the notch). */
  readonly center?: readonly [number, number];
  /** Its size, when it is set rather than its content's. */
  readonly size?: readonly [number, number];
  /** How far down it moves besides, in points (beside the notch, into the title's pill). */
  readonly drop?: number;
  readonly children: ReactNode;
}

//
// Component.
//

export const NowPlayingAway: FC<NowPlayingAwayProps> = props => {
  const { grow, isMoving, from, to, grown, shown, blur, center, size, drop = 0, children } = props;
  // By the width, unless that would take a narrow item past the shape's height.
  const scale = 1 + (Math.min(to.w / from.w, to.h / from.h) - 1) * grown;
  const fromX = from.x + from.w / 2;
  const fromY = from.y + from.h / 2;
  const [x, y] = center ? [(center[0] - fromX) * (scale - 1), (center[1] - fromY) * (scale - 1)] : [0, 0];
  const style = {
    ...(size ? { w: size[0], h: size[1] } : {}),
    off: [(to.x + to.w / 2 - fromX) * grown + x, (to.y + to.h / 2 - fromY) * grown + y + drop],
    scale,
  };

  return (
    <NowPlayingMover grow={grow} isMoving={isMoving} style={style}>
      <NowPlayingFade isMoving={isMoving} shown={shown} time={shown > 0 ? grow.closing.in : grow.opening.out} blur={blur}>
        {children}
      </NowPlayingFade>
    </NowPlayingMover>
  );
};
