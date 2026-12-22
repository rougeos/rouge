// How the item and the panel's content fade into each other as the now-playing panel grows out and
// back (T313): a fade of the time its caller gives (the grow's fades, NowPlayingGrow), with a blur
// or plain, and centered on what it holds.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** Each fade's time, in milliseconds, and its variant below; another is played as the nearest. */
const TIMES = [
  [100, "t100"],
  [120, "t120"],
  [140, "t140"],
  [180, "t180"],
  [200, "t200"],
] as const;

//
// Props.
//

interface NowPlayingFadeProps {
  /** How much shows, 0 to 1. */
  readonly shown: number;
  /** How long its fade to `shown` takes, in milliseconds. */
  readonly time: number;
  /** How much it blurs when faded out, in points; 0 for a plain fade. */
  readonly blur: number;
  /** Its changes move over its time; otherwise they land at once (a change of its content's size
   *  at rest). */
  readonly isMoving: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Fade = tiwi.view`
  flex
  items-center
  justify-center
  ${{
    time: {
      none: ``,
      t100: `
        transition
        ease-out
        duration-100
      `,
      t120: `
        transition
        ease-out
        duration-[120ms]
      `,
      t140: `
        transition
        ease-out
        duration-[140ms]
      `,
      t180: `
        transition
        ease-out
        duration-[180ms]
      `,
      t200: `
        transition
        ease-out
        duration-200
      `,
    },
  }}
`;

//
// Component.
//

export const NowPlayingFade: FC<NowPlayingFadeProps> = props => {
  const { shown, time, blur, isMoving, children } = props;
  const [, variant] = TIMES.reduce((best, t) => (Math.abs(t[0] - time) < Math.abs(best[0] - time) ? t : best));

  return (
    <Fade role="none" $time={isMoving ? variant : "none"} style={{ opacity: shown, blur: blur * (1 - shown) }}>
      {children}
    </Fade>
  );
};
