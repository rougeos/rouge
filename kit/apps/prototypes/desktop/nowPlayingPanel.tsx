// What the now-playing panel holds (T313), tight (the owner, 2026-12-21: "tighten the UI. Too much
// white space. Also, use filled icons"): one row with the artwork, the title over the artist, and
// previous, play or pause, next; under it the position, with the time played and the time left
// on either side. White on the black of the shape that holds it (NowPlayingExpanded), with no
// background of its own; its size is fixed, since the shape that comes out of the bar is drawn
// at that size.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Icon, Pressable, Row } from "@rouge-kit/components";
import { pause, play, skipBack, skipForward } from "@rouge-kit/icons";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { nowPlayingTime, type NowPlayingTrack } from "./nowPlaying.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

/** The panel's size, in points. */
export const NOW_PLAYING_PANEL = { w: 320, h: 90 } as const;
// What is in its corners sits on the corner's circles (22 pt; the owner, 2026-12-21: "The margins
// in the pill need to be reworked a little so that the elements appear to be more in the center of
// the corner radius circles"): the artwork's corner turns around the same middle as the panel's
// (14 pt in, as its own corner is 8 pt), and next, and the times, are centered on their corners'
// circles across (8 pt from the side), the times also down (16 pt from the bottom).
const ART = 40;
const ART_IN = 14;
const SIDE_IN = 8;
const TIME_W = 28;
/** The three buttons' width, with their gaps. */
const BUTTONS_W = 28 + 32 + 28 + 2 * 2;

//
// Props.
//

interface NowPlayingPanelProps {
  readonly track: NowPlayingTrack;
  readonly isPlaying: boolean;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly testID: string;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
  pt-3.5
  pb-4
`;

const Head = tiwi(Row)`
  items-center
  gap-2.5
  ps-3.5
  pe-2
`;

const Words = tiwi(Column)`
  flex-1
  min-w-0
`;

const Buttons = tiwi(Row)`
  items-center
  gap-0.5
`;

const Control = tiwi(Pressable)`
  flex
  items-center
  justify-center
  rounded-full
  text-white
  active:bg-white/15

  ${{
    size: {
      small: `
        w-7
        h-7
      `,
      large: `
        w-8
        h-8
      `,
    },
  }}
`;

const Position = tiwi(Row)`
  items-center
  gap-2
  px-2
`;

const Track = tiwi.view`
  relative
  flex-1
  h-1
  rounded-full
  bg-white/20
`;

const Played = tiwi.view`
  absolute
  h-1
  rounded-full
  bg-white/85
`;

const Time = tiwi.text`
  w-7
  text-[10px]
  leading-[12px]
  text-white/50
  text-center
  tabular-nums
`;

//
// Component.
//

export const NowPlayingPanel: FC<NowPlayingPanelProps> = props => {
  const { track, isPlaying, elapsed, testID, onPrevious, onPlayPause, onNext } = props;
  const trackW = NOW_PLAYING_PANEL.w - 2 * SIDE_IN - 2 * TIME_W - 2 * 8;
  const share = Math.min(1, elapsed / track.length);

  return (
    <Layout role="group" aria-label={S.nowPlaying} testID={testID} style={{ w: NOW_PLAYING_PANEL.w, h: NOW_PLAYING_PANEL.h }}>
      <Head role="none">
        <NowPlayingArtwork track={track} size={ART} />
        <Words role="none">
          <NowPlayingTitle track={track} lines="two" maxWidth={NOW_PLAYING_PANEL.w - ART_IN - SIDE_IN - ART - BUTTONS_W - 2 * 10} />
        </Words>
        <Buttons role="none">
          <Control $size="small" label={S.previous} testID={`${testID}-previous`} onPress={onPrevious}>
            <Icon icon={skipBack} isFilled size={14} />
          </Control>
          <Control $size="large" label={isPlaying ? S.pause : S.play} testID={`${testID}-play`} onPress={onPlayPause}>
            <Icon icon={isPlaying ? pause : play} isFilled size={18} />
          </Control>
          <Control $size="small" label={S.next} testID={`${testID}-next`} onPress={onNext}>
            <Icon icon={skipForward} isFilled size={14} />
          </Control>
        </Buttons>
      </Head>
      <Position role="none">
        <Time>{nowPlayingTime(elapsed)}</Time>
        <Track role="image" aria-label={S.position}>
          <Played role="none" style={{ abs: [0, 0], w: Math.max(4, trackW * share) }} />
        </Track>
        <Time>{nowPlayingTime(track.length - elapsed, true)}</Time>
      </Position>
    </Layout>
  );
};
