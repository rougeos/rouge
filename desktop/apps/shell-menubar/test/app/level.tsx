// The bar's level beside what plays (test/nowPlaying.py): the bar's own band and middle over a
// made-up player and made-up numbers, held still (what tells the running bar is checked against it
// over a stand-in recording tool). BAR=housing puts it
// around a camera housing of the canvas's size; STATE=paused stops the music; CHANGE=1 has another
// song come every 2 seconds; APP_ID is the player's app, as the system would find it (T2913): what
// opens it is the bar's own, over the feed and the system helper.
import { useEffect, useState, type FC } from "react";
import { fake, Fakes, render, ShellSurface } from "@rouge-kit/react";
import { BarCenter } from "../../src/barCenter.tsx";
import { PLAIN_BAR, type BarShape } from "../../src/barShape.ts";
import { BAR_SURFACE_HEIGHT } from "../../src/overlay.ts";
import { TopBar } from "../../src/topBar.tsx";
import { useNowPlaying, type NowPlayingController } from "../../src/useNowPlaying.ts";
import { useNowPlayingLevels } from "../../src/useNowPlayingLevels.ts";

//
// Constants.
//

const SHAPE: BarShape = process.env.BAR === "housing" ? { height: 34, housing: 220 } : PLAIN_BAR;
const SONGS = [
  { title: "Salt", artist: "Nord" },
  { title: "A Much Longer Song About Cedar", artist: "The Long Field" },
];
const LEVELS = [0.35, 0.8, 0.55, 0.25];

//
// Component.
//

const Bar: FC = () => {
  const [song, setSong] = useState(0);
  useEffect(() => {
    if (process.env.CHANGE !== "1") {
      return undefined;
    }
    const timer = setInterval(() => setSong(s => (s + 1) % SONGS.length), 2000);
    return () => clearInterval(timer);
  }, []);
  const player: NowPlayingController = {
    nowPlaying: {
      player: undefined,
      ...SONGS[song]!,
      source: undefined,
      appId: process.env.APP_ID,
      isPlaying: process.env.STATE !== "paused",
      canPlay: true,
      canPause: true,
      canGoNext: true,
      canGoPrevious: true,
      canSeek: false,
      length: undefined,
      position: undefined,
      picture: undefined,
    },
    onPlayPause: () => {},
    onNext: () => {},
    onPrevious: () => {},
    onSeek: () => {},
  };

  return (
    <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={BAR_SURFACE_HEIGHT} reservedThickness={SHAPE.height} keyboard="never" pointer="regions">
      <Fakes fakes={[fake(useNowPlaying, () => player), fake(useNowPlayingLevels, isPlaying => (isPlaying ? LEVELS : [0, 0, 0, 0]))]}>
        <TopBar shape={SHAPE} />
        <BarCenter shape={SHAPE} />
      </Fakes>
    </ShellSurface>
  );
};

render(<Bar />);
