// PlaybackBar: how far a song or a video has played, on a line without a knob that a person presses
// to go to a place in it (T2902; the owner, 2026-12-31: "Let's try a clickable progress bar rather
// than a slider."). ProgressBar only shows a share and Slider has a knob; this is neither. It is the
// line Now Playing had (T555, T837), moved here.
//
// The pointer: a press puts the line under it at once and it follows while held, the times with it;
// the player is asked once, on release, for the place under the pointer (past an end of the line:
// that end). Escape, or a gesture taken away, gives the line back and asks nothing. What was asked
// stays shown until the player says where it is, a second at most, so that the line does not jump
// back meanwhile. Another item under the pointer (`itemKey`) ends the hold: the place was in the
// other one. The place that takes a press reaches past the line, 8 pt over and under it and 4 past
// each end, so that it is 20 pt tall or more and both ends can be reached; an app that clips the bar
// must leave that room. Nothing changes on hover (D63). Playing or paused is the player's: a seek
// asks for a place and nothing else.
//
// Right to left: the line, its fill and the press are all told from the start edge, so that the bar
// mirrors with its layout (the framework does not mirror layouts yet, Q86).
//
// The position is a number of seconds, which the caller advances, or a point in time and a rate
// (`MediaPosition`), which the bar advances itself: the bar knows when a place is held or asked for,
// and then it must not move, so every caller would otherwise write the same timer and be told when
// to stop it. While drawn and moving it has one timer, at the turn of each second of the item, the
// coarsest step the times need; still, asked for, at the end, or not drawn, it has none.
//
// The times, the time played and the time left, are the bar's own (`hasTimes`), because they follow
// the pointer, which only the bar knows.
//
// Where it takes a press it is a slider to assistive technology, with its name and the time as its
// value. The keyboard reaches it unless `isFocusable` is false, with the ring around the place that
// takes a press: the arrows go 5 seconds (mirrored by the renderer in a right-to-left element), Page Up and Page Down ten times
// that, Home and End to the ends. With times it is also a group whose name says the time.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AdjustEvent, CompiledStyle, TrackEvent } from "@rouge-kit/react";
import { t, type Text } from "@rouge-kit/intl";
import { mediaPositionAt, type MediaPosition } from "@rouge-kit/system";
import { Row } from "./row.tsx";

//
// Constants.
//

/** How far around the line a press is taken (pt): 4 at its ends, 8 over and under it. */
const REACH = { x: 4, y: 8 } as const;

/** How far an arrow key goes, in seconds (ten times that for Page Up and Page Down). */
const STEP = 5;

/** How long a place asked for is shown while the player has not said where it is. */
const WAIT_MS = 1000;

/** m:ss, and −m:ss for what is left (a minus sign: with figures of one width a hyphen stood apart
 *  from the digits). */
const clock = (seconds: number, isLeft: boolean) => {
  const s = Math.max(0, Math.floor(seconds));
  return `${isLeft ? "\u2212" : ""}${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};

//
// Props.
//

export interface PlaybackBarProps {
  /** The accessible name (`` t`Position` ``). */
  readonly label: Text;
  /** What tells the song or the file from another: when it changes, a hold ends and nothing is
   *  asked. */
  readonly itemKey: string | number | undefined;
  /** Where the player is: seconds, or a point in time and a rate, which the bar advances. */
  readonly position: number | MediaPosition;
  /** The length in seconds; undefined while not known: the line is empty and takes no press. */
  readonly length: number | undefined;
  /** The player can go to a place. */
  readonly canSeek: boolean;
  /** The time played before the line and the time left after it. */
  readonly hasTimes?: boolean;
  /** White, and thinner, for a ground that is dark in light and in dark: the menu bar's panel, a
   *  player's controls over its picture. */
  readonly isOnDarkGround?: boolean;
  /** Tab reaches it. False in what never takes the keyboard (the menu bar). */
  readonly isFocusable?: boolean;
  readonly className?: string;
  readonly style?: CompiledStyle;
  readonly testID?: string;
  /** Go to this place, in seconds: once, on release or by a key. */
  readonly onSeek: (seconds: number) => void;
  /** The pointer holds the line, or has let it go. */
  readonly onHoldChange?: (isHeld: boolean) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-2
`;

// The white line's round ends are plain half circles, as the menu bar drew them; only the thicker line
// of a window takes continuous corners.
const Line = tiwi.view`
  relative
  flex
  flex-row
  flex-1
  rounded-full

  ${{
    app: `
      h-1.5
      corner-continuous
      bg-fill-3
    `,
    dark: `
      h-1
      bg-white/20
    `,
  }}
`;

const Played = tiwi.view`
  h-full
  rounded-full

  ${{
    app: `
      min-w-1.5
      corner-continuous
      bg-accent
    `,
    dark: `
      min-w-1
      bg-white/85
    `,
  }}
`;

// The place that takes a press, and what takes the keyboard: its ring goes around the whole of it.
const Catcher = tiwi.view`
  absolute
  rounded-md
  corner-continuous
  focus-visible:ring-2
  ring-focus-ring
`;

const Time = tiwi.text`
  w-8
  text-[11px]
  leading-[12px]
  tabular-nums

  ${{
    app: `text-secondary`,
    dark: `text-white/50`,
    start: `text-start`,
    end: `text-end`,
  }}
`;

//
// Component.
//

export const PlaybackBar: FC<PlaybackBarProps> = props => {
  const {
    label, itemKey, position, length, canSeek, hasTimes, isOnDarkGround, isFocusable = true,
    className, style, testID, onSeek, onHoldChange,
  } = props;
  const [now, setNow] = useState(() => performance.now());
  // The place under the pointer, then the one asked for until the player says where it is.
  const [asked, setAsked] = useState<number | undefined>(undefined);
  const isHeld = useRef(false);
  // The item the line was pressed on.
  const pressed = useRef(itemKey);
  const waiting = useRef<ReturnType<typeof setTimeout>>(undefined);
  const rate = typeof position === "number" ? 0 : position.rate;
  const isKnown = length !== undefined && length > 0;
  const isTaking = canSeek && isKnown;
  const end = length ?? Infinity;
  const elapsed = Math.max(0, Math.min(end, asked ?? (typeof position === "number" ? position : mediaPositionAt(position, length, now))));

  // At the turn of the item's next second, while it moves, has not ended and something shows it.
  useEffect(() => {
    if (rate <= 0 || asked !== undefined || elapsed >= end || (!isKnown && !hasTimes)) {
      return undefined;
    }
    const toNext = ((Math.floor(elapsed) + 1 - elapsed) / rate) * 1000;
    const tick = setTimeout(() => setNow(performance.now()), Math.max(16, toNext));
    return () => clearTimeout(tick);
  }, [now, rate, position, length, asked, hasTimes]);

  // A new position (a seek, another item): read from it at once.
  useEffect(() => {
    setNow(performance.now());
    if (!isHeld.current || itemKey !== pressed.current) {
      clearTimeout(waiting.current);
      setAsked(undefined);
    }
  }, [position, itemKey]);

  // A player that can no longer go to a place takes the line away from under the pointer.
  useEffect(() => {
    if (!isTaking && isHeld.current) {
      isHeld.current = false;
      onHoldChange?.(false);
      setAsked(undefined);
    }
  }, [isTaking]);

  // Gone while held: let go, and nothing asked.
  useEffect(
    () => () => {
      clearTimeout(waiting.current);
      if (isHeld.current) {
        onHoldChange?.(false);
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
    }, WAIT_MS);
    onSeek(seconds);
  };

  const onTrack = (e: TrackEvent) => {
    const place = Math.min(1, Math.max(0, (e.x - REACH.x) / Math.max(1, e.w - 2 * REACH.x))) * (length ?? 0);
    if (e.phase === "down") {
      pressed.current = itemKey;
    }
    const isAnotherItem = itemKey !== pressed.current;
    if (e.phase === "up") {
      isHeld.current = false;
      onHoldChange?.(false);
      if (e.canceled || isAnotherItem) {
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
      onHoldChange?.(true);
    }
    setAsked(isAnotherItem ? undefined : place);
  };

  const onAdjust = (e: AdjustEvent) => {
    if (e.limit) {
      seek(e.limit === "min" ? 0 : length ?? 0);
    } else {
      seek(Math.min(end, Math.max(0, e.value ?? elapsed + (e.step ?? 0) * STEP)));
    }
  };

  const share = isKnown ? elapsed / length : 0;
  const played = Math.floor(elapsed);
  const name = String(label);
  const time = clock(played, false);
  const total = clock(length ?? 0, false);
  const range = isKnown ? { v: elapsed, min: 0, max: length, step: STEP, text: t.string`${time} of ${total}` } : undefined;
  // What only shows, with no times to say it in words, is a progress bar of its own.
  const isShownOnly = !isTaking && !hasTimes;

  return (
    <Layout
      role={hasTimes ? "group" : "none"}
      aria-label={hasTimes ? (isKnown ? t`${name}, ${time} of ${total}` : t`${name}, ${time}`) : undefined}
      className={className}
      style={style}
      testID={testID}
    >
      {hasTimes ? <Time $app={!isOnDarkGround} $dark={isOnDarkGround} $start>{time}</Time> : undefined}
      <Line $app={!isOnDarkGround} $dark={isOnDarkGround} role={isShownOnly ? "progressbar" : "none"}
        aria-label={isShownOnly ? label : undefined} range={isShownOnly ? range : undefined}>
        {isKnown ? <Played $app={!isOnDarkGround} $dark={isOnDarkGround} role="none" style={{ w: `${share * 100}%` }} /> : undefined}
        {isTaking ? (
          <Catcher
            role="slider"
            aria-label={label}
            range={range}
            focusable={isFocusable}
            style={{ abs: [-REACH.x, -REACH.y, -REACH.x, -REACH.y] }}
            testID={testID && `${testID}-line`}
            onTrack={onTrack}
            onAdjust={onAdjust}
          />
        ) : null}
      </Line>
      {hasTimes ? <Time $app={!isOnDarkGround} $dark={isOnDarkGround} $end>{isKnown ? clock(Math.floor(length) - played, true) : ""}</Time> : undefined}
    </Layout>
  );
};
