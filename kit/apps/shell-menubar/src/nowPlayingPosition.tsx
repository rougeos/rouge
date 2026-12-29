// The position in the now-playing panel (T555, step 3; the prototype's NowPlayingPosition, T313):
// the time played, a line of how far the track is, and the time left, under the panel's head. The
// system gives the position as a point in time (T610: where the track was, when, and its rate),
// and the row advances it by itself: while it is drawn and the track moves, once a second, at the
// turn of each second of the track, the coarsest step its words need; drawn with the track still,
// or not drawn (the panel in), it has no timer, so a playing player costs the bar no wakeup.
//
// The line takes a press where the player can go to a place in its track (the owner, 2026-12-23:
// "Why can't I click the progress bar to adavance the song?"), as a slider's track does: the
// position goes under the pointer at once and follows it while it is held, the times with it, and
// the player is asked on release. Escape gives it back. The place it takes a press in is taller than
// the line, 20 pt, as the line is only 4; it looks the same with the pointer over it (D63). What was
// asked stays shown until the player says where it is, a second at most, so that the line does not
// jump back meanwhile. A song that changes under the pointer ends the hold: the place was in the
// other one, and nothing is asked.
//
// The line is a slider, by its name, for assistive technology. The keyboard does not get to it:
// the bar never takes the keyboard, and the panel is no menu that a key opens (README).
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AdjustEvent, TrackEvent } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { Row } from "@rouge-kit/components";
import { NOW_PLAYING_PANEL, NOW_PLAYING_SEEK_MS, NOW_PLAYING_SEEK_STEP, nowPlayingElapsed, nowPlayingTime, type NowPlaying } from "./nowPlaying.ts";

//
// Constants.
//

/** The line's width: the panel's less the times (32 each), their insets (16) and the gaps (8). */
const LINE_W = NOW_PLAYING_PANEL.w - 2 * 16 - 2 * 32 - 2 * 8;

/** How far around the line a press is taken: 4 at its ends, so that both can be reached, and 8 over
 *  and under it. */
const REACH = { x: 4, y: 8 } as const;

//
// Props.
//

interface NowPlayingPositionProps {
  /** What plays, with its length and position known. */
  readonly nowPlaying: NowPlaying;
  readonly testID: string;
  /** Go to this place in the track, in seconds. */
  readonly onSeek: (seconds: number) => void;
  /** The line is held by the pointer, or let go. */
  readonly onHoldChange: (isHeld: boolean) => void;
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

const Catcher = tiwi.view`
  absolute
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
  const { nowPlaying, testID, onSeek, onHoldChange } = props;
  const [now, setNow] = useState(() => performance.now());
  // The place under the pointer, then the one asked for until the player says where it is.
  const [asked, setAsked] = useState<number | undefined>(undefined);
  const isHeld = useRef(false);
  // The song the line was pressed on.
  const pressed = useRef<number | undefined>(undefined);
  const waiting = useRef<ReturnType<typeof setTimeout>>(undefined);
  const rate = nowPlaying.position?.rate ?? 0;
  const length = nowPlaying.length ?? 0;
  const elapsed = Math.min(length, asked ?? nowPlayingElapsed(nowPlaying, now) ?? 0);

  // At the turn of the track's next second, while it moves and has not ended.
  useEffect(() => {
    if (rate <= 0 || asked !== undefined || elapsed >= length) {
      return undefined;
    }
    const toNext = ((Math.floor(elapsed) + 1 - elapsed) / rate) * 1000;
    const tick = setTimeout(() => setNow(performance.now()), Math.max(16, toNext));
    return () => clearTimeout(tick);
  }, [now, rate, nowPlaying.position, length, asked]);

  // A new position (a seek, a track): read from it at once.
  useEffect(() => {
    setNow(performance.now());
    if (!isHeld.current || nowPlaying.track !== pressed.current) {
      clearTimeout(waiting.current);
      setAsked(undefined);
    }
  }, [nowPlaying.position, nowPlaying.track]);

  // A player that can no longer go to a place takes the line away from under the pointer.
  useEffect(() => {
    if (!nowPlaying.canSeek && isHeld.current) {
      isHeld.current = false;
      onHoldChange(false);
      setAsked(undefined);
    }
  }, [nowPlaying.canSeek]);

  // Gone while held (a change in the panel's place, the track's end): let go, and nothing asked.
  useEffect(
    () => () => {
      clearTimeout(waiting.current);
      if (isHeld.current) {
        onHoldChange(false);
      }
    },
    [],
  );

  const seek = (seconds: number) => {
    setAsked(seconds);
    clearTimeout(waiting.current);
    waiting.current = setTimeout(() => {
      setAsked(undefined);
      setNow(performance.now());
    }, NOW_PLAYING_SEEK_MS);
    onSeek(seconds);
  };

  const onTrack = (e: TrackEvent) => {
    const place = Math.min(1, Math.max(0, (e.x - REACH.x) / Math.max(1, e.w - 2 * REACH.x))) * length;
    if (e.phase === "down") {
      pressed.current = nowPlaying.track;
    }
    const isAnotherSong = nowPlaying.track !== pressed.current;
    if (e.phase === "up") {
      isHeld.current = false;
      onHoldChange(false);
      if (e.canceled || isAnotherSong) {
        setAsked(undefined);
        setNow(performance.now());
      } else {
        seek(place);
      }
      return;
    }
    if (e.phase === "down") {
      isHeld.current = true;
      clearTimeout(waiting.current);
      onHoldChange(true);
    }
    setAsked(isAnotherSong ? undefined : place);
  };

  const onAdjust = (e: AdjustEvent) => {
    if (e.limit) {
      seek(e.limit === "min" ? 0 : length);
    } else {
      seek(Math.min(length, Math.max(0, e.value ?? elapsed + (e.step ?? 0) * NOW_PLAYING_SEEK_STEP)));
    }
  };

  const share = length > 0 ? Math.min(1, elapsed / length) : 0;
  const played = Math.floor(elapsed);
  const time = nowPlayingTime(played, false);
  const total = nowPlayingTime(length, false);
  const label = t`Position, ${time} of ${total}`;
  const valueText = t.string`${time} of ${total}`;

  return (
    <Position role="group" aria-label={label} testID={testID} style={{ w: NOW_PLAYING_PANEL.w }}>
      <Time $side="start">{time}</Time>
      <Line role="none">
        <Played role="none" style={{ abs: [0, 0], w: Math.max(4, LINE_W * share) }} />
        {nowPlaying.canSeek ? (
          <Catcher
            role="slider"
            aria-label={t`Position`}
            range={{ v: elapsed, min: 0, max: length, step: NOW_PLAYING_SEEK_STEP, text: valueText }}
            focusable={false}
            style={{ abs: [-REACH.x, -REACH.y, -REACH.x, -REACH.y] }}
            testID={`${testID}-line`}
            onTrack={onTrack}
            onAdjust={onAdjust}
          />
        ) : null}
      </Line>
      <Time $side="end">{nowPlayingTime(Math.floor(length) - played, true)}</Time>
    </Position>
  );
};
