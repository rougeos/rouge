// A tiny live level beside what is playing (T313): three bars 2 pt wide that rise and fall with
// the sound while it plays (here made up, a new height every 160 ms on a short ease), and lie flat
// as three dots when it is paused.
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

/** The bars' heights when they stand still (a picture), and when paused, in points. */
const STILL = [6, 11, 4];
const FLAT = [2, 2, 2];
const TICK_MS = 160;

//
// Props.
//

interface NowPlayingLevelProps {
  readonly isPlaying: boolean;
  /** Moves while playing; off for a picture. */
  readonly isAnimated: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-row
  items-center
  gap-[2px]
  h-3
`;

const Bar = tiwi.view`
  w-[2px]
  rounded-full
  bg-white/80
  transition
  duration-150
  ease-out
`;

//
// Component.
//

export const NowPlayingLevel: FC<NowPlayingLevelProps> = props => {
  const { isPlaying, isAnimated } = props;
  const [heights, setHeights] = useState(STILL);
  useEffect(() => {
    if (!isPlaying || !isAnimated) return;
    const t = setInterval(() => setHeights(STILL.map(() => 3 + Math.round(Math.random() * 9))), TICK_MS);
    return () => clearInterval(t);
  }, [isPlaying, isAnimated]);
  const shown = isPlaying ? heights : FLAT;

  return (
    <Layout role="none">
      {shown.map((h, i) => <Bar key={i} role="none" style={{ h }} />)}
    </Layout>
  );
};
