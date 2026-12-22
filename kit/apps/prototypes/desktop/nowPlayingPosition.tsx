// The position in the now-playing panel (T313): the time played, a line of how far the track is,
// and the time left, under the panel's head. Its own component since the bar's middle as one
// system (T194) cross-fades it with a system change shown in its place.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { nowPlayingTime, type NowPlayingTrack } from "./nowPlaying.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

const S = strings.nowPlaying;

//
// Props.
//

interface NowPlayingPositionProps {
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  /** The line's width, in points: the panel's less the times and their insets. */
  readonly trackWidth: number;
  /** The row's width where it is not stretched by what holds it (a cross-fade's layer). */
  readonly width?: number;
}

//
// Style.
//

const Position = tiwi(Row)`
  items-center
  gap-2
  px-4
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
  w-8
  text-[11px]
  leading-[12px]
  text-white/50
  tabular-nums

  ${{
    side: {
      start: `text-start`,
      end: `text-end`,
    },
  }}
`;

//
// Component.
//

export const NowPlayingPosition: FC<NowPlayingPositionProps> = props => {
  const { track, elapsed, trackWidth, width } = props;
  const share = Math.min(1, elapsed / track.length);

  return (
    <Position role="group" aria-label={S.position} style={width === undefined ? undefined : { w: width }}>
      <Time $side="start">{nowPlayingTime(elapsed)}</Time>
      <Track role="none">
        <Played role="none" style={{ abs: [0, 0], w: Math.max(4, trackWidth * share) }} />
      </Track>
      <Time $side="end">{nowPlayingTime(track.length - elapsed, true)}</Time>
    </Position>
  );
};
