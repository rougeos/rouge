// A new song's title under a camera housing (T555; the prototype's NowPlayingNotch, T313, T194). The
// bar has no room for a title there, so when the song changes the black behind the housing grows down
// into a shape joined to the bar, with the artwork, the title and the artist, as wide as what it holds
// and no narrower than the housing, then goes back up. At rest it is inside the bar, black on black, so it is not seen. Its
// size moves on a spring with no bounce; its inside curves (BarFillet) travel with its sides. It
// takes no pointer. When it shows is useNewSong's.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { BarFillet } from "./barFillet.tsx";
import { PillRoundContext } from "./barPill.tsx";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { NOW_PLAYING_HOUSING, NOW_PLAYING_NEW_SONG, nowPlayingCover, type NowPlaying } from "./nowPlaying.ts";

//
// Constants.
//

/** The curves' height (BarFillet). */
const BAR_FILLET = 10;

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

// The shape and its curves, moved together as its width changes. The curves are placed at its sides
// and drawn after it, so that the line of their edge laps over its black.
const Joined = tiwi(Row)`
  relative
  px-[10px]
  items-start
  transition
  spring-smooth
`;

const Before = tiwi.view`
  absolute
  top-0
  start-0
`;

const After = tiwi.view`
  absolute
  top-0
  end-0
`;

const Shape = tiwi.view`
  overflow-hidden
  bg-black
  rounded-b-[16px]
  corner-continuous
  transition
  spring-smooth
`;

// The shape's light edge (T2915), its sides and bottom, shown from under the curves down: nothing of it
// crosses the bar or the camera housing. It is the shape's whole height, so that its bottom corners are
// the shape's, and clipped above the curves' foot.
const EdgeClip = tiwi.view`
  absolute
  inset-x-0
  bottom-0
  overflow-hidden
  transition
  spring-smooth

  ${{
    shown: {
      yes: `opacity-100`,
      no: `opacity-0`,
    },
  }}
`;

const Edge = tiwi.view`
  absolute
  inset-x-0
  bottom-0
  rounded-b-[16px]
  corner-continuous

  ${{
    line: {
      hairline: `border-x-[0.5px] border-b-[0.5px] border-white/20`,
      point: `border-x border-b border-white/20`,
      faint: `border-x border-b border-white/10`,
      none: ``,
    },
  }}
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
  const { rim } = useContext(PillRoundContext);

  return (
    <Middle role="none">
      <Joined role="none">
        <Shape role="none" testID={testID} style={isShown ? { min_w: housing, h: barHeight + drop } : { w: housing, h: barHeight }}>
          {isShown ? (
            <Content role="none" style={{ h: drop, off: [0, barHeight] }}>
              <NowPlayingArtwork cover={nowPlayingCover(nowPlaying)} size={NOW_PLAYING_HOUSING.art} />
              <NowPlayingTitle title={nowPlaying.title} artist={nowPlaying.artist} lines="one" maxWidth={max} isDim={!nowPlaying.isPlaying} testID={`${testID}-text`} />
            </Content>
          ) : undefined}
          <EdgeClip role="none" $shown={isShown ? "yes" : "no"} style={{ h: isShown ? drop - BAR_FILLET : 0 }}>
            <Edge role="none" $line={rim} style={{ h: barHeight + drop }} />
          </EdgeClip>
        </Shape>
        <Before role="none">
          <BarFillet side="start" isShown={isShown} top={barHeight} />
        </Before>
        <After role="none">
          <BarFillet side="end" isShown={isShown} top={barHeight} />
        </After>
      </Joined>
    </Middle>
  );
};
