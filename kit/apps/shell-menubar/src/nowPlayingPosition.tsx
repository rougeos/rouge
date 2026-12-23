// The position in the now-playing panel (T555, step 3; the prototype's NowPlayingPosition, T313):
// the time played, a line of how far the track is, and the time left, under the panel's head. The
// system gives the position as a point in time (T610: where the track was, when, and its rate),
// and the row advances it by itself: while it is drawn and the track moves, once a second, at the
// turn of each second of the track, the coarsest step its words need; drawn with the track still,
// or not drawn (the panel in), it has no timer, so a playing player costs the bar no wakeup.
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Row } from "@rouge-kit/components";
import { NOW_PLAYING_PANEL, nowPlayingElapsed, nowPlayingTime, type NowPlaying } from "./nowPlaying.ts";

//
// Constants.
//

/** The line's width: the panel's less the times (32 each), their insets (16) and the gaps (8). */
const LINE_W = NOW_PLAYING_PANEL.w - 2 * 16 - 2 * 32 - 2 * 8;

//
// Props.
//

interface NowPlayingPositionProps {
  /** What plays, with its length and position known. */
  readonly nowPlaying: NowPlaying;
}

//
// Style.
//

const Position = tiwi(Row)`
  items-center
  gap-2
  px-4
`;

const Line = tiwi.view`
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
  const { nowPlaying } = props;
  const [now, setNow] = useState(() => performance.now());
  const rate = nowPlaying.position?.rate ?? 0;
  const elapsed = nowPlayingElapsed(nowPlaying, now) ?? 0;
  const length = nowPlaying.length ?? 0;

  // At the turn of the track's next second, while it moves and has not ended.
  useEffect(() => {
    if (rate <= 0 || elapsed >= length) {
      return undefined;
    }
    const toNext = ((Math.floor(elapsed) + 1 - elapsed) / rate) * 1000;
    const tick = setTimeout(() => setNow(performance.now()), Math.max(16, toNext));
    return () => clearTimeout(tick);
  }, [now, rate, nowPlaying.position, length]);

  // A new position (a seek, a track): read from it at once.
  useEffect(() => setNow(performance.now()), [nowPlaying.position]);

  const share = length > 0 ? Math.min(1, elapsed / length) : 0;
  const played = Math.floor(elapsed);
  const time = nowPlayingTime(played, false);
  const total = nowPlayingTime(length, false);
  const label = t`Position, ${time} of ${total}`;

  return (
    <Position role="group" aria-label={label} style={{ w: NOW_PLAYING_PANEL.w }}>
      <Time $side="start">{time}</Time>
      <Line role="none">
        <Played role="none" style={{ abs: [0, 0], w: Math.max(4, LINE_W * share) }} />
      </Line>
      <Time $side="end">{nowPlayingTime(Math.floor(length) - played, true)}</Time>
    </Position>
  );
};
