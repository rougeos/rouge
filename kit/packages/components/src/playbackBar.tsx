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
// The position is a point in time and a rate (`MediaPosition`), which the bar moves the fill by
// itself, or a number of seconds, which is shown as it is. The fill moves a screen pixel at a time,
// each step when it is due: a three minute song on 300 pt at scale 2 takes about three steps a
// second, a two hour film one in twelve seconds, and none is a render of the app (a shared value
// that the fill's width is bound to). The words change once a second. A new report up to 1.5 s from
// where the fill is is taken up over 2 s or more, never backwards; a farther one is a jump, shown at
// once. A pause stops the fill where it is. A press, a drag and a seek are shown with no easing.
// With Reduce Motion it is as ProgressBar there, each new value at once: the fill moves with the
// words, once a second. Still, asked for, at the end, or not drawn, it has no timer. The bar is not
// told that its window is minimized or covered: its timers go on there.
//
// The times are the bar's own (`times`), because they follow the pointer, which only the bar knows:
// the time played before the line, and after it the time left or the length, as m:ss, or h:mm:ss
// from an hour. Each keeps the width of the longest text it will show, so that the line does not
// shift. In a window they are `text-xs`, centered, in 40 pt at least. Where the bar is too narrow to
// leave the line 96 pt, they give way: first the room around their words, then the time after the
// line, then the time played; a screen reader still hears them.
//
// From the moment the app says that it plays (a new position with a rate), the fill moves from where
// it stood, before the player reports. The bar never guesses that a player plays: one that is still
// loading is said by a rate of 0.
//
// Where it takes a press it is a slider to assistive technology, with its name and the time as its
// value. The keyboard reaches it unless `isFocusable` is false, with the ring around the place that
// takes a press: the arrows go 5 seconds (mirrored by the renderer in a right-to-left element), Page Up and Page Down ten times
// that, Home and End to the ends. With times it is also a group whose name says the time.
import { useEffect, useId, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, useDisplayScale, useIsMotionReduced, useViewSize, type AdjustEvent, type CompiledStyle, type HostNode, type TrackEvent } from "@rouge-kit/react";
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

/** A report this far from where the fill is, in seconds, or nearer is taken up gently. */
const NEAR = 1.5;
/** The shortest time it is taken up in. */
const TAKE_UP_MS = 2000;

/** What the player last said, and how far from it the fill still is: `offset` seconds, which go to
 *  none over `ms` from `at`, or stay while `ms` is 0 (paused where the fill was). */
interface Said {
  readonly position: number | MediaPosition;
  readonly itemKey: string | number | undefined;
  readonly offset: number;
  readonly at: number;
  readonly ms: number;
}

/** Where the fill is at `now`, in seconds. */
const shownAt = (said: Said, length: number | undefined, now: number) =>
  (typeof said.position === "number" ? said.position : mediaPositionAt(said.position, length, now))
  + said.offset * (said.ms === 0 ? 1 : Math.max(0, 1 - (now - said.at) / said.ms));

/** The line's least width beside the times. */
const LINE_MIN = 96;
/** A time's width in a window, where there is room, and on the dark ground under an hour. */
const TIME_W = { app: 40, dark: 32 } as const;

/** How wide a time's words are at most, in ems: figures of one width, the colon and the minus. */
const wordsW = (words: string, size: number) =>
  Math.ceil([...words].reduce((w, c) => w + (c === ":" ? 0.3 : 0.66), 0) * size);

/** m:ss, or h:mm:ss from an hour, and −m:ss for what is left (a minus sign: with figures of one width a hyphen stood apart
 *  from the digits). */
const clock = (seconds: number, isLeft: boolean) => {
  const s = Math.max(0, Math.floor(seconds));
  const two = (n: number) => String(n).padStart(2, "0");
  const hours = Math.floor(s / 3600);
  const minutes = Math.floor(s / 60) % 60;
  return `${isLeft ? "\u2212" : ""}${hours > 0 ? `${hours}:${two(minutes)}` : minutes}:${two(s % 60)}`;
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
  /** Where the player is: a point in time and a rate, which the bar moves by itself, or seconds.
   *  The same object until the player says something new. */
  readonly position: number | MediaPosition;
  /** The length in seconds; undefined while not known: the line is empty and takes no press. */
  readonly length: number | undefined;
  /** The player can go to a place. */
  readonly canSeek: boolean;
  /** The time played before the line, and after it the time left (`left`) or the length (`total`);
   *  left out: the line alone. */
  readonly times?: "left" | "total";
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

// The fill is as long as the line and stands before its start by what is not yet played, inside a
// box that clips it to the line's round ends: nothing at 0, its round end exactly at the place from
// there on, the whole line only at the end.
const Clip = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-full

  ${{
    app: `corner-continuous`,
  }}
`;

const Played = tiwi.view`
  absolute
  h-full
  w-full
  rounded-full

  ${{
    app: `
      corner-continuous
      bg-accent
    `,
    dark: `bg-white/85`,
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
  shrink-0
  tabular-nums

  ${{
    app: `
      text-xs
      text-center
      text-secondary-material
    `,
    dark: `
      text-[11px]
      leading-[12px]
      text-white/50
    `,
    start: `text-start`,
    end: `text-end`,
  }}
`;

//
// Component.
//

export const PlaybackBar: FC<PlaybackBarProps> = props => {
  const {
    label, itemKey, position, length, canSeek, times, isOnDarkGround, isFocusable = true,
    className, style, testID, onSeek, onHoldChange,
  } = props;
  const [beat, setBeat] = useState(0);
  // The place under the pointer, then the one asked for until the player says where it is.
  const [asked, setAsked] = useState<number | undefined>(undefined);
  const isHeld = useRef(false);
  // The item the line was pressed on.
  const pressed = useRef(itemKey);
  const waiting = useRef<ReturnType<typeof setTimeout>>(undefined);
  const said = useRef<Said>({ position, itemKey, offset: 0, at: 0, ms: 0 });
  const line = useRef<HostNode>(null);
  const size = useViewSize(line);
  const layout = useRef<HostNode>(null);
  const room = useViewSize(layout)?.width;
  const scale = useDisplayScale();
  const isMotionReduced = useIsMotionReduced();
  // The position whose steps the fill's width is bound to.
  const [bound, setBound] = useState<number | MediaPosition | undefined>(undefined);
  const step = `playback${useId()}`;
  const now = performance.now();
  const rate = typeof position === "number" ? 0 : position.rate;
  const isKnown = length !== undefined && length > 0;
  const isTaking = canSeek && isKnown;
  const end = length ?? Infinity;
  // A new report, taken before it is drawn, so that the fill does not jump to it for a frame.
  if (position !== said.current.position || itemKey !== said.current.itemKey) {
    const last = said.current;
    const offset = shownAt(last, length, now) - shownAt({ position, itemKey, offset: 0, at: 0, ms: 0 }, length, now);
    const isTakenUp = itemKey === last.itemKey && asked === undefined && !isMotionReduced && Math.abs(offset) <= NEAR
      && typeof position !== "number" && typeof last.position !== "number" && (rate > 0 || last.position.rate > 0);
    said.current = {
      position, itemKey, at: now,
      offset: isTakenUp ? offset : 0,
      ms: isTakenUp && rate > 0 ? Math.max(TAKE_UP_MS, (Math.abs(offset) / rate) * TAKE_UP_MS) : 0,
    };
  }
  const elapsed = Math.max(0, Math.min(end, asked ?? shownAt(said.current, length, now)));
  // The line in screen pixels, the steps the fill moves in.
  const width = size?.width ?? 0;
  const pixels = Math.round(width * scale);
  const isGliding = rate > 0 && asked === undefined && !isMotionReduced && isKnown && pixels > 0 && elapsed < length;

  // At the turn of the item's next second, while it moves, has not ended and something shows it.
  useEffect(() => {
    if (rate <= 0 || asked !== undefined || elapsed >= end || (!isKnown && times === undefined)) {
      return undefined;
    }
    const toNext = ((Math.floor(elapsed) + 1 - elapsed) / rate) * 1000;
    const tick = setTimeout(() => setBeat(n => n + 1), Math.max(16, toNext));
    return () => clearTimeout(tick);
  }, [beat, rate, position, length, asked, times]);

  // Between the words' renders the fill goes on a screen pixel at a time, by itself.
  useEffect(() => {
    if (!isGliding) {
      setBound(undefined);
      return undefined;
    }
    let timer: ReturnType<typeof setTimeout>;
    let drawn = -1;
    const wait = () => {
      const here = shownAt(said.current, length, performance.now());
      const next = ((Math.round((here / length) * pixels) + 0.5) / pixels) * length;
      timer = setTimeout(() => {
        const there = Math.min(length, shownAt(said.current, length, performance.now()));
        const pixel = Math.round((there / length) * pixels);
        if (pixel !== drawn) {
          // The bind is told once, at the first step: saying it again, though the same, can render.
          if (drawn < 0) {
            setBound(position);
          }
          drawn = pixel;
          native.setValue(step, pixel / scale - width);
        }
        if (there < length) {
          wait();
        }
      }, Math.max(16, ((next - here) / rate) * 1000 + 1));
    };
    wait();
    return () => clearTimeout(timer);
  }, [isGliding, position, pixels, length]);

  // A new position (a seek, another item): what was asked is answered.
  useEffect(() => {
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
    said.current = { ...said.current, offset: 0 };
    setAsked(seconds);
    clearTimeout(waiting.current);
    waiting.current = setTimeout(() => {
      setAsked(undefined);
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

  // On a whole pixel while it glides, so that no render draws less than a step, and while it is paused, so
  // that it stands where it stopped and does not step back when it plays on.
  const isOnPixels = isGliding || (typeof position !== "number" && rate === 0 && asked === undefined && !isMotionReduced && pixels > 0);
  const share = !isKnown ? 0 : isOnPixels ? Math.round((elapsed / length) * pixels) / pixels : elapsed / length;
  const played = Math.floor(elapsed);
  const name = String(label);
  const time = clock(played, false);
  const total = clock(length ?? 0, false);
  const range = isKnown ? { v: elapsed, min: 0, max: length, step: STEP, text: t.string`${time} of ${total}` } : undefined;
  // What only shows, with no times to say it in words, is a progress bar of its own.
  const isShownOnly = !isTaking && times === undefined;
  const after = !isKnown ? "" : times === "total" ? clock(length, false) : clock(Math.floor(length) - played, true);
  // The longest words each time will show.
  const longest = Math.max(length ?? 0, elapsed);
  const playedWords = clock(longest, false);
  const afterWords = clock(longest, times !== "total");
  const textSize = isOnDarkGround ? 11 : 13;
  const isLong = longest >= 3600;
  const tight = (words: string) => (isOnDarkGround && !isLong ? TIME_W.dark : wordsW(words, textSize));
  const roomy = (words: string) => (isOnDarkGround ? tight(words) : Math.max(TIME_W.app, wordsW(words, textSize)));
  const fits = (a: number, b: number) => room === undefined || room >= a + b + 2 * 8 + LINE_MIN;
  const widthOf = fits(roomy(playedWords), roomy(afterWords)) ? roomy : tight;
  const hasAfter = times !== undefined && fits(widthOf(playedWords), widthOf(afterWords));
  const hasPlayed = times !== undefined && (hasAfter || room === undefined || room >= tight(playedWords) + 8 + LINE_MIN);

  const isBound = isGliding && bound === position;

  return (
    <Layout
      ref={layout}
      role={times ? "group" : "none"}
      aria-label={times ? (isKnown ? t`${name}, ${time} of ${total}` : t`${name}, ${time}`) : undefined}
      className={className}
      style={style}
      testID={testID}
    >
      {hasPlayed ? (
        <Time $app={!isOnDarkGround} $dark={isOnDarkGround} $start={isOnDarkGround} style={{ w: widthOf(playedWords) }}>{time}</Time>
      ) : undefined}
      <Line ref={line} $app={!isOnDarkGround} $dark={isOnDarkGround} role={isShownOnly ? "progressbar" : "none"}
        aria-label={isShownOnly ? label : undefined} range={isShownOnly ? range : undefined}>
        {isKnown ? (
          <Clip $app={!isOnDarkGround} role="none">
            <Played $app={!isOnDarkGround} $dark={isOnDarkGround} role="none" testID={testID && `${testID}-played`}
              style={{ abs: [isBound ? 0 : `${(share - 1) * 100}%`, 0] }}
              bind={isBound ? [{ p: "x", src: step, i: [0, 1], o: [0, 1], extend: true }] : undefined} />
          </Clip>
        ) : undefined}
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
      {hasAfter ? (
        <Time $app={!isOnDarkGround} $dark={isOnDarkGround} $end={isOnDarkGround} style={{ w: widthOf(afterWords) }}>{after}</Time>
      ) : undefined}
    </Layout>
  );
};
