// A new song's title under a camera housing (T555; the prototype's NowPlayingNotch, T313, T194). The
// bar has no room for a title there, so when the song changes the black behind the housing grows down
// into a shape joined to the bar, with the artwork, the title and the artist, as wide as what it holds
// and no narrower than the housing, then goes back up. At rest it is inside the bar, black on black, so it is not seen. Its
// size moves on a spring with no bounce; its inside curves (BarFillet) travel with its sides. It
// takes no pointer. When it shows is useNewSong's.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { BarFillet } from "./barFillet.tsx";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { NOW_PLAYING_HOUSING, NOW_PLAYING_NEW_SONG, nowPlayingCover, type NowPlaying } from "./nowPlaying.ts";

//
// Props.
//

interface NowPlayingNewSongProps {
  readonly nowPlaying: NowPlaying;
  readonly isShown: boolean;
  readonly barHeight: number;
  /** The camera housing's width, in points. */
  readonly housing: number;
  readonly testID: string;
}

//
// Style.
//

const Middle = tiwi(Row)`
  absolute
  top-0
  inset-x-0
  justify-center
  items-start
`;

// The shape and its curves, moved together as its width changes.
const Joined = tiwi(Row)`
  items-start
  transition
  spring-smooth
`;

const Shape = tiwi.view`
  overflow-hidden
  bg-black
  rounded-b-[16px]
  corner-continuous
  transition
  spring-smooth
`;

const Content = tiwi(Row)`
  items-center
  justify-center
  gap-2.5
  px-3
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out
`;

//
// Component.
//

export const NowPlayingNewSong: FC<NowPlayingNewSongProps> = props => {
  const { nowPlaying, isShown, barHeight, housing, testID } = props;
  const { drop, max } = NOW_PLAYING_NEW_SONG;

  return (
    <Middle role="none">
      <Joined role="none">
        <BarFillet side="start" isShown={isShown} top={barHeight} />
        <Shape role="none" testID={testID} style={isShown ? { min_w: housing, h: barHeight + drop } : { w: housing, h: barHeight }}>
          {isShown ? (
            <Content role="none" style={{ h: drop, off: [0, barHeight] }}>
              <NowPlayingArtwork cover={nowPlayingCover(nowPlaying)} song={nowPlaying} size={NOW_PLAYING_HOUSING.art} />
              <NowPlayingTitle title={nowPlaying.title} artist={nowPlaying.artist} lines="one" maxWidth={max} isDim={!nowPlaying.isPlaying} testID={`${testID}-text`} />
            </Content>
          ) : undefined}
        </Shape>
        <BarFillet side="end" isShown={isShown} top={barHeight} />
      </Joined>
    </Middle>
  );
};
