// A tiny live level beside what is playing (T313): bars 2 pt wide, bass to treble, each the
// loudest of its share of the spectrum's bands while it plays, flat as dots when it is paused. The
// spectrum is the one the system will give (nowPlayingSpectrum: energy by frequency band); here
// it is made up from the track's tempo. It is read a few times a second (the
// owner: "It doesn't have to be display rate, we can animate in between points"), and each bar
// moves to each reading on a spring as long as the time between readings.
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { nowPlayingSpectrum, type NowPlayingTrack } from "./nowPlaying.ts";

//
// Constants.
//

/** A bar's height when flat, and at full level, in points. */
const FLAT = 2;

/** Where a picture holds the stand-in signal, in seconds (just after a beat, the phrase swelling). */
const STILL_T = 12.15;

//
// Props.
//

interface NowPlayingLevelProps {
  readonly track: NowPlayingTrack;
  readonly isPlaying: boolean;
  /** Moves while playing; off for a picture. */
  readonly isAnimated: boolean;
  /** How many bars. */
  readonly bands: number;
  /** The tallest a bar is, in points. */
  readonly height: number;
  /** How many times a second the spectrum is read; the bars move between readings. */
  readonly rate: number;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-row
  items-center
  gap-[2px]
`;

// It moves to each new reading on a spring with no bounce as long as the time between readings.
const Bar = tiwi.view`
  w-[2px]
  rounded-full
  bg-white/85
`;

//
// Component.
//

export const NowPlayingLevel: FC<NowPlayingLevelProps> = props => {
  const { track, isPlaying, isAnimated, bands, height, rate } = props;
  const [t, setT] = useState(STILL_T);
  useEffect(() => {
    if (!isPlaying || !isAnimated) return;
    const start = performance.now() - t * 1000;
    const timer = setInterval(() => setT((performance.now() - start) / 1000), 1000 / rate);
    return () => clearInterval(timer);
    // The clock goes on from where it was when playing resumes.
  }, [isPlaying, isAnimated, rate]);
  const spectrum = nowPlayingSpectrum(track, t);
  // Each bar takes an equal share of the bands, bass first.
  const levels = Array.from({ length: bands }, (_, b) => Math.max(...spectrum.slice(Math.floor((b * spectrum.length) / bands), Math.floor(((b + 1) * spectrum.length) / bands))));

  return (
    <Layout role="none" style={{ h: height }}>
      {levels.map((v, i) => <Bar key={i} role="none" spring={[1 / rate, 0]} style={{ h: isPlaying ? Math.max(FLAT, Math.round(v * height * 2) / 2) : FLAT }} />)}
    </Layout>
  );
};
