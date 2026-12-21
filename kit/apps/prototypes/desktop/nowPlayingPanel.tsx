// What a press on the now-playing indicator opens (T313): a black panel under the middle of the
// bar with the artwork, the title and the artist, the app it plays in, a position bar with the
// times, and previous, play or pause, next. Two shapes: joined to the bar (square at the top,
// where it meets the bar, its lower corners round, the caller drawing the inside curves), or apart
// (a pill 8 pt under the bar, as the volume overlay). It comes and goes with a blur fade.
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

/** The panel's width and its padding, in points. */
export const NOW_PLAYING_PANEL_W = 340;
const PAD = 16;
const ART = 56;

//
// Props.
//

interface NowPlayingPanelProps {
  readonly track: NowPlayingTrack;
  readonly isPlaying: boolean;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly shape: "joined" | "apart";
  readonly testID: string;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  gap-3
  p-4
  bg-black
  corner-continuous
  enter-fade
  exit-fade
  blur-fade
  duration-200
  ease-out

  ${{
    shape: {
      joined: `rounded-b-[20px]`,
      apart: `rounded-[24px]`,
    },
  }}
`;

const Head = tiwi(Row)`
  items-center
  gap-3
`;

const Words = tiwi(Column)`
  gap-1
`;

const From = tiwi.text`
  text-[11px]
  leading-[14px]
  text-white/40
`;

const Position = tiwi(Column)`
  gap-1
`;

const Track = tiwi.view`
  relative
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

const Times = tiwi(Row)`
  justify-between
`;

const Time = tiwi.text`
  text-[11px]
  leading-[14px]
  text-white/50
  tabular-nums
`;

const Buttons = tiwi(Row)`
  items-center
  justify-center
  gap-6
`;

const Control = tiwi(Pressable)`
  flex
  items-center
  justify-center
  rounded-full
  text-white/90
  active:bg-white/12

  ${{
    size: {
      small: `
        w-9
        h-9
      `,
      large: `
        w-11
        h-11
      `,
    },
  }}
`;

//
// Component.
//

export const NowPlayingPanel: FC<NowPlayingPanelProps> = props => {
  const { track, isPlaying, elapsed, shape, testID, onPrevious, onPlayPause, onNext } = props;
  const inner = NOW_PLAYING_PANEL_W - 2 * PAD;
  const share = Math.min(1, elapsed / track.length);

  return (
    <Panel $shape={shape} role="group" aria-label={S.nowPlaying} testID={testID} style={{ w: NOW_PLAYING_PANEL_W }}>
      <Head role="none">
        <NowPlayingArtwork track={track} size={ART} />
        <Words role="none">
          <NowPlayingTitle track={track} lines="two" maxWidth={inner - ART - 12} />
          <From>{S.from(track.app)}</From>
        </Words>
      </Head>
      <Position role="none">
        <Track role="image" aria-label={S.position} style={{ w: inner }}>
          <Played role="none" style={{ abs: [0, 0], w: Math.max(4, inner * share) }} />
        </Track>
        <Times role="none">
          <Time>{nowPlayingTime(elapsed)}</Time>
          <Time>{nowPlayingTime(track.length - elapsed, true)}</Time>
        </Times>
      </Position>
      <Buttons role="none">
        <Control $size="small" label={S.previous} testID={`${testID}-previous`} onPress={onPrevious}>
          <Icon icon={skipBack} size={20} stroke={1.75} />
        </Control>
        <Control $size="large" label={isPlaying ? S.pause : S.play} testID={`${testID}-play`} onPress={onPlayPause}>
          <Icon icon={isPlaying ? pause : play} size={26} stroke={1.75} />
        </Control>
        <Control $size="small" label={S.next} testID={`${testID}-next`} onPress={onNext}>
          <Icon icon={skipForward} size={20} stroke={1.75} />
        </Control>
      </Buttons>
    </Panel>
  );
};
