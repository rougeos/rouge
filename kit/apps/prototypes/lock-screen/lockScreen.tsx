// The lock screen and sign-in screen prototype (T205), in three candidates put to the owner:
// - A: the clock at the top, the people in a row at the middle, the password field under the chosen
//   one (in the manner of macOS's login window and the consoles' user selection).
// - B: the clock and the date alone first; a key or a press brings the chosen person large, the
//   field under them, and the others small in a row at the bottom (Windows, GNOME, iPadOS).
// - C: the clock and the last person's field at once, the others small under the field: one person
//   first, for a machine one person uses most of the time.
// - D (T232, a trial the owner asked for on T205): one person alone in the middle with the field, as
//   C without the row; every indicator and control in one bar at the top right, the other people as
//   small pictures at its start (otherPeople.tsx); nothing at the bottom.
//
// One field, mounted in every state and kept focused, so the keyboard alone does everything: typing
// goes to the field (on B's clock it brings the field, the key typed in it); Left and Right, while
// the field is empty, choose the person before or after; Return submits; Escape clears the field,
// then goes back (to the clock in B, to the row with nobody chosen in A, to the first person in C
// and D).
// Every person is also a button. A press on it, as any press outside a field, takes the keys from the
// field (the framework's rule today); a press on the field gives them back (kit/design/lock-screen.md). The power
// menu is at the bottom end in every state, so nobody is stuck. Nothing of a session behind the
// screen is shown, only that one is open ("Signed in"). No entrance or exit motion: each state
// appears whole in its first frame.
//
// The check is made up: PASSWORD (users.ts) is accepted after 0.7 s, anything else refused and the
// field emptied; after ATTEMPTS refusals the field closes for 60 s, counted down.
import { useEffect, useLayoutEffect, useRef, useState, type FC } from "react";
import { native, notifyOnNextCommit } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CrossFade, Text } from "@rouge-kit/components";
import { LockBackground, type LockBackgroundKind } from "./lockBackground.tsx";
import type { BackgroundDensity } from "./bandsBackground.tsx";
import { LOCK_MINUTES, LockClock } from "./lockClock.tsx";
import { dayTop, LockDay } from "./lockDay.tsx";
import { GoldBackground, type GoldLight, type TimeLook } from "./goldBackground.tsx";
import { UserRow } from "./userRow.tsx";
import { ChosenUser } from "./chosenUser.tsx";
import { SecretField, type SecretCheck } from "./secretField.tsx";
import { LockControls, type LockMachine } from "./lockControls.tsx";
import { BarPeople } from "./barPeople.tsx";
import { AVATAR, TILE_GAP, TILE_W, rowSize, rowWindow, slotX, type AvatarSize } from "./metrics.ts";
import { ATTEMPTS, PASSWORD, type LockUser } from "./users.ts";
import { strings } from "./strings.ts";
import { Frost, isZoomable, percent } from "../frost.ts";

//
// Types.
//

export type LockDesign = "a" | "b" | "c" | "d";

/** Where "Signed in" goes in layout D (T310): under the name (the space taken back when nobody's
 *  session is open), or in the line under the field. */
export type SessionPlace = "name" | "field";

/** The lock screen leaving at sign-in (T232): it fades out over `length` seconds while, over the
 *  gold, the camera moves forward through the flakes (`travel`), and the whole screen grows to
 *  `zoom` and blurs to `blur` points as it fades (T310: "it's not just the flakes, but everything
 *  that should zoom in"). The move's progress, 0 to 1, is published as the value
 *  `<testID>-leave`, so the desktop arriving behind can blur in step. `at` holds the move at that
 *  point of it, 0 to 1 (previews); `isReduced`, reduced motion: the fade alone. */
export interface LockLeaving {
  readonly length: number;
  readonly travel: number;
  readonly zoom?: number;
  readonly blur?: number;
  readonly at?: number;
  readonly isReduced?: boolean;
  /** Locking (T310, "Locking should play the opposite animation"): the same move backward, the
   *  screen coming in from grown, blurred and clear to its place. */
  readonly isArriving?: boolean;
  /** The move's curve, a CSS cubic Bézier played exactly over `length` (T310: "I want something
   *  much smoother"); without it, a spring of that length. */
  readonly curve?: readonly [number, number, number, number];
  /** How much a flake streaks as the camera passes it: 1 as first designed, 0 none (T310). */
  readonly streak?: number;
  /** Over how deep a band, in the scene's units, a flake near the lens fades as the camera passes
   *  it, instead of going or coming back at once (T310, locking: "the end is too brutal"). */
  readonly lensFade?: number;
  /** How long the flakes' move takes, in seconds, when it is not the screen's `length` (T310,
   *  16:41Z, locking: "I want a BUTTER smooth ending (for the flakes, the UI can already be
   *  interactive and in final position by that point)"). */
  readonly sceneLength?: number;
}

/** Where a CSS cubic Bézier stands at `x` (0 to 1) of its time: its x solved by Newton's
 *  method, then its y. */
export const bezierAt = (curve: readonly [number, number, number, number], x: number): number => {
  const [x1, y1, x2, y2] = curve;
  const at = (a: number, b: number, t: number) => 3 * a * t * (1 - t) ** 2 + 3 * b * t * t * (1 - t) + t ** 3;
  const slope = (a: number, b: number, t: number) => 3 * a * (1 - t) ** 2 + 6 * (b - a) * t * (1 - t) + 3 * (1 - b) * t * t;
  let t = x;
  for (let i = 0; i < 8; i++) {
    const d = slope(x1, x2, t);
    if (Math.abs(d) < 1e-6) break;
    t = Math.min(1, Math.max(0, t - (at(x1, x2, t) - x) / d));
  }
  return at(y1, y2, t);
};

//
// Constants.
//

/** The field's width (secretField.tsx). */
const FIELD_W = 248;
const LOCKOUT_S = 60;
const CHECK_MS = 700;

/** Layout D's block in the middle (T310), in points: the picture and the name over the field. */
const PERSON_H = 96 + 12 + 28;
const SESSION_H = 12 + 20;
const FIELD_GAP = 20;
const FIELD_H = 28;
const MESSAGE_H = 8 + 20;
/** The clock's top and height in A, C and D (lockClock.tsx: 116 + 4 + 24). */
const CLOCK_TOP = 0.1;
const CLOCK_H = 144;
/** Layout D: how far above the lower edge the line under the field ends, as a share of the height:
 *  as far as the time starts below the upper one, so the two mirror each other and the middle stays
 *  free for the picture (T1618; a fixed distance was too little on a large display). */
const PROMPT_BOTTOM = 0.1;
/** The scene's blur of the time against the interface's own, at the same radius: the scene's reads
 *  about half as strong (measured on held pictures, T310), so it is given twice the number. */
const TIME_BLUR = 2;

//
// Props.
//

interface LockScreenProps {
  readonly design: LockDesign;
  readonly users: readonly LockUser[];
  readonly w: number;
  readonly h: number;
  readonly background: LockBackgroundKind;
  /** The backgrounds' color; undefined: the chosen person's. */
  readonly color: string | undefined;
  readonly speed: number;
  readonly density: BackgroundDensity;
  readonly isFrozen?: boolean;
  /** With `isFrozen`, the moment the dust or the gold shows, in seconds of its own time. */
  readonly frozenAt?: number;
  /** The screen's corner radius (0: square); the controls keep clear of it. */
  readonly cornerRadius: number;
  readonly isCapsLockOn?: boolean;
  /** The person chosen when it opens. */
  readonly initialChosen: number;
  /** The light bands' glows: a soft shadow each, which costs about four times the rest of the
   *  picture in a software painter (kit/design/lock-screen.md, section 5). */
  readonly hasGlows?: boolean;
  /** The dust's depth of field and brightness (dustBackground.tsx). */
  readonly focus?: number;
  readonly brightness?: number;
  /** The gold's light, what it passes through, and the flakes' shine (goldBackground.tsx). */
  readonly rays?: number;
  readonly light?: GoldLight;
  readonly shine?: number;
  /** How long the gold takes to change to another person's color, in seconds. */
  readonly colorLength?: number;
  /** How long the background takes to cross into another person's, in milliseconds (T310). */
  readonly fadeLength?: 300 | 600;
  /** How the gold lights the time (goldBackground.tsx). */
  readonly timeLook?: TimeLook;
  /** Over the gold, the time drawn by the scene, lit by it (the default), or drawn as the
   *  interface's own text, its digits rolling and blurring as the animated number draws them (T310). */
  readonly isTimeLit?: boolean;
  /** Opens at rest: B's clock alone, A's row with nobody chosen. */
  readonly isInitiallyAtRest?: boolean;
  readonly initialText?: string;
  readonly initialCheck?: SecretCheck;
  /** Called when the password is accepted; without it, the screen shows that it is unlocked. */
  readonly onUnlock?: () => void;
  /** Locking, the interface has been drawn and begins to come: what the screen covers may leave.
   *  Not before: the keyboard focus it holds goes to the password field only if that is there. */
  readonly onArrive?: () => void;
  /** Another person chosen (T310: the canvas shows their wallpaper on the desktop behind). */
  readonly onChoose?: (user: LockUser) => void;
  /** Layout D's bar: a laptop's (battery, Wi-Fi) or a desktop's (wired network). */
  readonly machine?: LockMachine;
  /** The clock's time, in minutes since midnight (10:24 when absent). */
  readonly minutes?: number;
  /** Layout D: where "Signed in" goes (SessionPlace). */
  readonly sessionPlace?: SessionPlace;
  /** Set once signing in: the screen leaves (LockLeaving). */
  readonly leaving?: LockLeaving;
  readonly testID?: string;
}

//
// Style.
//

const Layout = tiwi.view`
  relative
  overflow-hidden
`;

// The background, the time and what is drawn over it: the part that fades as the screen leaves.
const Scene = tiwi.view`
  absolute
  bg-black
`;

// The interface over the scene, grown and blurred as a whole when the screen leaves or arrives
// (T310). The scene is outside it: it makes its own move, and a scene whose size changes every
// frame starts again every frame. The time has one of its own, scaled in place: the scene draws it
// where its text is. All the rest, the date with it, leaves and comes as one drawing (`scale-N`
// and a blur), which costs a fraction of drawing it again at every size.
const Zoom = tiwi.view`
  absolute
`;

const Front = tiwi.view`
  absolute
`;

const Whole = tiwi.view`
  relative
`;

const Place = tiwi.view`
  absolute
`;

const Across = tiwi(Column)`
  absolute
  items-center
`;

// B's clock alone: a press anywhere brings the field (a key does too, through the field).
const Curtain = tiwi.view`
  absolute
`;

const Hint = tiwi.text`
  text-sm
  font-medium
  text-white/80
`;

const Done = tiwi(Column)`
  items-center
  gap-4
  px-8
  py-6
  rounded-3xl
  corner-continuous
  bg-material
  border-hairline
  border-line-1
  shadow-floating

  ${{
    frosted: "backdrop-material",
  }}
`;

//
// Component.
//

export const LockScreen: FC<LockScreenProps> = props => {
  const { design, users, w, h, background, color, speed, density, isFrozen, frozenAt, hasGlows, focus, brightness, rays, light, shine, colorLength, fadeLength = 600, timeLook, isTimeLit = true, cornerRadius, isCapsLockOn, initialChosen, isInitiallyAtRest, initialText, initialCheck, onUnlock, onArrive, onChoose, sessionPlace = "name", minutes = LOCK_MINUTES, machine, leaving, testID = "lock" } = props;
  const [chosen, setChosen] = useState(Math.min(initialChosen, users.length - 1));
  const [isAtRest, setIsAtRest] = useState(!!isInitiallyAtRest);
  const [text, setText] = useState(initialText ?? "");
  const [check, setCheck] = useState<SecretCheck>(initialCheck ?? "idle");
  const [wait, setWait] = useState(LOCKOUT_S);
  const [attempts, setAttempts] = useState(0);
  const [isUnlocked, setIsUnlocked] = useState(false);
  const [hasChosen, setHasChosen] = useState(false);
  const user = users[chosen]!;

  // The made-up check, and the count-down after too many refusals. Started by a submit only, so a
  // case that opens "checking" or "locked" stays as it is. The field keeps its dots until the answer
  // is there (T310). Refused, it is emptied. Accepted, the password is dropped and as many dots
  // stand in for it while the screen leaves.
  const [submitted, setSubmitted] = useState("");
  useEffect(() => {
    if (submitted === "") {
      return;
    }
    const t = setTimeout(() => {
      if (submitted === PASSWORD) {
        if (onUnlock) {
          onUnlock();
          setText(t => "•".repeat(t.length));
        } else {
          setIsUnlocked(true);
          setText("");
        }
        setCheck("idle");
        setAttempts(0);
      } else {
        setCheck(attempts + 1 >= ATTEMPTS ? "locked" : "refused");
        setAttempts(a => a + 1);
        setWait(LOCKOUT_S);
        setText("");
      }
      setSubmitted("");
    }, CHECK_MS);
    return () => clearTimeout(t);
  }, [submitted]);
  const isCounting = check === "locked" && attempts >= ATTEMPTS;
  useEffect(() => {
    if (!isCounting) {
      return;
    }
    const t = setInterval(() => setWait(s => {
      if (s <= 1) {
        setCheck("idle");
        setAttempts(0);
        return LOCKOUT_S;
      }
      return s - 1;
    }), 1000);
    return () => clearInterval(t);
  }, [isCounting]);

  const choose = (i: number) => {
    const next = Math.min(Math.max(0, i), users.length - 1);
    setChosen(next);
    onChoose?.(users[next]!);
    setHasChosen(true);
    setText("");
    setCheck(c => (c === "locked" ? c : "idle"));
    setIsAtRest(false);
  };
  const change = (t: string) => {
    setText(t);
    setIsAtRest(false);
    setCheck(c => (c === "refused" ? "idle" : c));
  };
  const submit = () => {
    if (isAtRest) {
      setIsAtRest(false);
      return;
    }
    if (text === "" || check === "checking" || check === "locked") {
      return;
    }
    setCheck("checking");
    setSubmitted(text);
  };
  const cancel = () => {
    if (check === "checking") {
      return;
    }
    if (text !== "") {
      setText("");
      return;
    }
    if (design === "c" || design === "d") {
      choose(0);
      return;
    }
    setIsAtRest(true);
  };
  const lockAgain = () => {
    setIsUnlocked(false);
    setIsAtRest(!!isInitiallyAtRest);
  };

  // Where things are. A: the row at 40% of the height, the field under the chosen tile. B and C:
  // the chosen person large and the field under them, the others in a small row lower down.
  const inset = 24 + Math.round(cornerRadius * 0.6);
  const isRow = design === "a";
  const rowAvatar: AvatarSize = isRow ? rowSize(users.length, w) : "tiny";
  const cap = Math.floor((w - 192 + TILE_GAP) / (TILE_W[rowAvatar] + TILE_GAP));
  const win = rowWindow(users.length, chosen, cap);
  const slot = (chosen - win.start) + (win.before > 0 ? 1 : 0);
  const rowTop = isRow ? Math.round(h * 0.4) : design === "b" ? Math.round(h * 0.8) : Math.round(h * 0.74);
  const bigAvatar: AvatarSize = design === "b" ? "huge" : "large";
  // D: the person and the field at the bottom of the screen (T1618); "Signed in" under the name
  // takes its space only when it is shown, or sits in the line under the field.
  const isOneBar = design === "d";
  const isSessionUnderName = !isOneBar || sessionPlace === "name";
  const personH = PERSON_H + (isSessionUnderName && (user.isSignedIn || !isOneBar) ? SESSION_H : 0);
  const blockH = personH + FIELD_GAP + FIELD_H + (isSessionUnderName ? 0 : MESSAGE_H);
  // The message's line counts whether or not it is part of the block. On a low display the space
  // under it gives way first, so that the block starts below the time; lower still, the block stays
  // on the screen and lies over the time. The controls are drawn over both, never covered.
  const oneH = blockH + (isSessionUnderName ? MESSAGE_H : 0);
  const oneTop = Math.min(Math.max(h - Math.round(h * PROMPT_BOTTOM) - oneH, Math.round(h * CLOCK_TOP) + CLOCK_H), h - oneH);
  const bigTop = design === "b" ? Math.round(h * 0.24) : isOneBar ? oneTop : Math.round(h * 0.36);
  const fieldTop = isRow ? rowTop + AVATAR[rowAvatar].d + 8 + 16 + 64 : bigTop + personH + FIELD_GAP;
  const fieldLeft = isRow
    ? Math.min(Math.max(inset, slotX(slot, win.slots, rowAvatar, w) + TILE_W[rowAvatar] / 2 - FIELD_W / 2), w - inset - FIELD_W)
    : (w - FIELD_W) / 2;
  const showsClock = !(design === "b" && !isAtRest);
  const showsPerson = !isRow && !(design === "b" && isAtRest);
  const showsRow = isRow || (showsPerson && users.length > 1 && !isOneBar);
  const isFieldHidden = isAtRest || isUnlocked;
  // The gold is drawn around the clock's time: its far part under it, its near part and the time
  // itself, lit by the scene, over it.
  const isGold = background === "gold";
  const isTimeInScene = isGold && isTimeLit;
  // The time over a wallpaper is another element than the one the gold draws: while the two cross,
  // the scene leaves out only its own.
  const timeID = isTimeInScene ? `${testID}-time` : `${testID}-time-plain`;
  const sceneColor = color ?? user.color;
  // Leaving: the move runs in the scene from the moment it is asked for, the fade on the
  // renderer's own curve; held, both stand at that point.
  const moves = !!leaving && !leaving.isReduced;
  const isEntering = moves && leaving.at === undefined;
  const isReversed = moves && !!leaving.isArriving;
  const enterAt = moves ? leaving.at : undefined;
  const zoom = moves ? leaving.zoom ?? 1 : 1;
  const blur = moves ? leaving.blur ?? 0 : 0;
  // How far gone the screen is, 0 (in place) to 1 (gone): leaving, 1 on the move's spring; held,
  // at that point; arriving (locking), drawn gone first and then brought to 0 on the spring.
  const isArriving = !!leaving?.isArriving;
  const [hasArrivalStarted, setHasArrivalStarted] = useState(false);
  useEffect(() => {
    if (!isArriving) { setHasArrivalStarted(false); return; }
    const t = setTimeout(() => {
      void notifyOnNextCommit().then(() => onArrive?.());
      setHasArrivalStarted(true);
    }, 30);
    return () => clearTimeout(t);
  }, [isArriving]);
  const gone = !leaving ? 0 : leaving.at !== undefined ? leaving.at : isArriving ? (hasArrivalStarted ? 0 : 1) : 1;
  const isMoving = !!leaving && leaving.at === undefined && (!isArriving || hasArrivalStarted);
  // On the move's curve, played exactly, or else a spring of its length.
  const curve = leaving?.curve;
  const moveLength = leaving?.length ?? 0.7;
  const motion = isMoving && curve ? { motion: { d: leaving!.length, e: [...curve] } } : {};
  const leaveStyle = leaving ? { opacity: 1 - gone, ...motion } : {};
  const zoomStyle = { left: 0, top: 0, w, h, ...(leaving ? { scale: 1 + (zoom - 1) * gone, ...motion } : {}) };
  // Everything but the time leaves and comes with the renderer's own zoom, when the move is one
  // it can play (a curve, a scale and a blur within its limits). Nothing in it is frosted
  // meanwhile, from a frame before it leaves until it has come: a frosted panel would have the
  // whole drawn again at every size. That frame is waited for, not timed: what leaves is drawn as
  // it was last drawn, and the desktop's first frame, at the same moment, is a long one.
  const isDrawnOnce = !!curve && leaving?.at === undefined && zoom !== 1 && isZoomable(zoom, blur);
  const [isInterfaceGone, setIsInterfaceGone] = useState(false);
  const [isSettled, setIsSettled] = useState(true);
  useEffect(() => {
    if (!isDrawnOnce) { setIsSettled(true); setIsInterfaceGone(false); return; }
    let isCurrent = true;
    if (!isArriving) void notifyOnNextCommit().then(() => { if (isCurrent) setIsInterfaceGone(true); });
    setIsSettled(false);
    const t = isArriving ? setTimeout(() => setIsSettled(true), moveLength * 1000 + 100) : undefined;
    return () => { isCurrent = false; clearTimeout(t); };
  }, [isDrawnOnce, isArriving, moveLength]);
  const hasInterface = !isDrawnOnce || (isArriving ? hasArrivalStarted : !isInterfaceGone);
  const interfaceStyle = isDrawnOnce ? { left: 0, top: 0, w, h, enter: `scale-${percent(zoom)}`, exit: `scale-${percent(zoom)}`, blur_fade: blur, motion: { d: moveLength, e: [...curve] } } : zoomStyle;
  // In place, or on a move that is not that one: frosted, and the date under the scene's near grains.
  const isAtHome = !isDrawnOnce || isSettled;
  const isLarge = design === "b";
  const clockTop = Math.round(h * (isLarge ? 0.3 : CLOCK_TOP));
  const day = showsClock ? <Across role="none" style={{ abs: [0, clockTop + dayTop(isLarge), 0, null] }}><LockDay isLarge={isLarge} /></Across> : null;
  const spring: [number, number] | undefined = isMoving && !curve ? [leaving!.length, 0] : undefined;
  // The blur follows the same value, published for the desktop behind to blur in step. It is set
  // once a change, and the renderer eases a bound value on its own (about a third of a second),
  // so nothing is sent every frame.
  const leaveValue = `${testID}-leave`;
  const leaveBind = blur > 0 ? [{ p: "blur" as const, src: leaveValue, i: [0, 1] as [number, number], o: [0, blur] as [number, number] }] : undefined;
  // On a curve, the blur follows it, a value a frame from here to there; else one change, eased
  // by the renderer on its own.
  const lastGone = useRef(gone);
  const curveKey = curve?.join(",");
  useLayoutEffect(() => {
    const from = lastGone.current;
    lastGone.current = gone;
    const bezier = curveKey ? (curveKey.split(",").map(Number) as [number, number, number, number]) : undefined;
    if (!isMoving || !bezier || from === gone) { native.setValue(leaveValue, gone); return; }
    const start = Date.now();
    const t = setInterval(() => {
      const x = Math.min(1, (Date.now() - start) / 1000 / moveLength);
      native.setValue(leaveValue, from + (gone - from) * bezierAt(bezier, x));
      if (x >= 1) clearInterval(t);
    }, 16);
    return () => clearInterval(t);
  }, [gone, leaveValue, isMoving, curveKey, moveLength]);

  return (
    <Layout
      role="group"
      aria-label={strings.lockScreen}
      testID={testID}
      spring={spring}
      style={{ w, h, ...(isDrawnOnce ? {} : leaveStyle) }}
    >
      <Scene role="none" style={{ left: 0, top: 0, w, h, ...(isDrawnOnce ? leaveStyle : {}) }}>
        <LockBackground kind={background} person={user} w={w} h={h} color={sceneColor} speed={speed} density={density} isFrozen={isFrozen} time={frozenAt} isLean={!hasGlows} focus={focus} brightness={brightness} rays={rays} light={light} shine={shine} shapeOf={isTimeInScene ? timeID : undefined} isEntering={isEntering} enterAt={enterAt} enterLength={leaving?.sceneLength ?? leaving?.length} travel={leaving?.travel} isReversed={isReversed} curve={leaving?.curve} streak={leaving?.streak} lensFade={leaving?.lensFade} cornerRadius={cornerRadius} colorLength={colorLength} fadeLength={fadeLength} />
        {showsClock ? (
          <Zoom role="none" spring={spring} style={zoomStyle} bind={isDrawnOnce && isTimeInScene ? undefined : leaveBind}>
            <Across role="none" style={{ abs: [0, clockTop, 0, null] }}>
              <LockClock timeID={timeID} fadeLength={fadeLength} minutes={minutes} isLarge={isLarge} />
            </Across>
            {isAtHome ? day : null}
          </Zoom>
        ) : null}
        {/* The gold's part over the time, and the time itself, cross with the background (T310). */}
        <Front role="none" style={{ left: 0, top: 0, w, h }}>
          <CrossFade contentKey={isTimeInScene && showsClock ? "gold" : "none"} duration={fadeLength} blurFade={12} resize="instant">
            <Whole role="none" style={{ w, h }}>
              {isTimeInScene && showsClock ? <GoldBackground w={w} h={h} color={sceneColor} speed={speed} density={density} isFrozen={isFrozen} time={frozenAt} focus={focus} brightness={brightness} rays={rays} light={light} shine={shine} colorLength={colorLength} timeLook={timeLook} shapeOf={timeID} layer="front" isEntering={isEntering} enterAt={enterAt} enterLength={leaving?.sceneLength ?? leaving?.length} travel={leaving?.travel} isReversed={isReversed} curve={leaving?.curve} streak={leaving?.streak} lensFade={leaving?.lensFade} cornerRadius={cornerRadius} timeBlur={blur * TIME_BLUR} /> : null}
            </Whole>
          </CrossFade>
        </Front>
      </Scene>
      <Frost.Provider value={isAtHome}>
        {hasInterface ? (
          <Zoom role="none" spring={isDrawnOnce ? undefined : spring} style={interfaceStyle} bind={isDrawnOnce ? undefined : leaveBind}>
          {isAtHome ? null : day}
            {design === "b" && isAtRest ? (
              <>
                <Curtain role="button" aria-label={strings.pressAnyKey} focusable={false} testID="lock-curtain" style={{ abs: [0, 0], w, h }} onPress={() => setIsAtRest(false)} />
                <Across role="none" style={{ abs: [0, Math.round(h * 0.86), 0, null] }}>
                  <Hint role="none">{strings.pressAnyKey}</Hint>
                </Across>
              </>
            ) : null}
            {showsPerson && !isUnlocked ? (
              <Across role="none" style={{ abs: [0, bigTop, 0, null] }}>
                {/* When another person is chosen, the picture and the name cross with a blur fade (T310). */}
                <CrossFade contentKey={user.id} duration={300} testID="lock-person">
                  <ChosenUser user={user} size={bigAvatar} isSessionShown={isSessionUnderName} />
                </CrossFade>
              </Across>
            ) : null}
            {showsRow && !isUnlocked ? (
              <Place role="none" style={{ abs: [slotX(0, win.slots, rowAvatar, w), rowTop] }}>
                <UserRow users={users} chosen={isRow && isAtRest ? undefined : chosen} size={rowAvatar} window={win} onChoose={choose} />
              </Place>
            ) : null}
            {isUnlocked ? (
              <Across role="none" style={{ abs: [0, Math.round(h * 0.4), 0, null] }}>
                <Done $frosted={isAtHome} role="status" aria-label={strings.unlocked(user.name)} testID="lock-unlocked">
                  <Text role="none" $size="lg" $weight="semibold">{strings.unlocked(user.name)}</Text>
                  <Button testID="lock-again" onPress={lockAgain}>{strings.lockAgain}</Button>
                </Done>
              </Across>
            ) : (
              <Place key={check === "locked" ? "closed" : "open"} role="none" style={{ abs: [fieldLeft, fieldTop] }}>
                <SecretField
                  name={user.name}
                  value={text}
                  check={check}
                  wait={wait}
                  isCapsLockOn={isCapsLockOn}
                  note={!isSessionUnderName && user.isSignedIn ? strings.signedIn : undefined}
                  isNoteFading={hasChosen}
                  isHidden={isFieldHidden}
                  onChange={change}
                  onSubmit={submit}
                  onCancel={cancel}
                  onArrow={k => (isAtRest && design === "b" ? setIsAtRest(false) : choose(chosen + (k === "ArrowLeft" ? -1 : 1)))}
                />
              </Place>
            )}
            <LockControls inset={inset} isOneBar={isOneBar} machine={machine}>
              {isOneBar && !isUnlocked ? <BarPeople users={users} chosen={chosen} onChoose={choose} /> : null}
            </LockControls>
          </Zoom>
        ) : null}
      </Frost.Provider>
    </Layout>
  );
};
