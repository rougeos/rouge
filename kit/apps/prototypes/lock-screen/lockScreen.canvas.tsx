// The lock screen put to the owner (T205): three candidates (A, B, C: lockScreen.tsx) over the
// user's wallpaper and two animated backgrounds drawn by the renderer (bandsBackground.tsx, in the
// manner the owner named; dunesBackground.tsx, ours). The first entry is the whole screen, live:
// the keyboard and the pointer choose a person, type, submit (PASSWORD in users.ts is accepted) and
// go back. The others lay the cases side by side with the backgrounds frozen, so that their pictures
// are the same from run to run: every candidate over every background, one, three and twelve
// people, the field's states and the people's tiles, the controls, and the rounded screen. The last
// is the backgrounds alone, for measuring what they cost (tests/bench/lock_frames.mjs). The people
// and the values are made up. Research and numbers: kit/design/lock-screen.md.
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { native, notifyOnNextCommit, type HostNode } from "@rouge-kit/react";
import { entry, isSnapshot, knob, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl, Select } from "@rouge-kit/components";
import { LockScreen, type LockDesign, type SessionPlace } from "./lockScreen.tsx";
import { LockBackground, isOwnWallpaper, type LockBackgroundKind } from "./lockBackground.tsx";
import { PersonWallpaper } from "./personWallpaper.tsx";
import { DustBackground } from "./dustBackground.tsx";
import { GoldBackground, type GoldLight, type TimeLook } from "./goldBackground.tsx";
import type { BackgroundDensity } from "./bandsBackground.tsx";
import { SecretField, type SecretCheck } from "./secretField.tsx";
import { UserTile } from "./userTile.tsx";
import { LockControls, type LockMachine } from "./lockControls.tsx";
import { LOCK_MINUTES, LockClock } from "./lockClock.tsx";
import { LockDay } from "./lockDay.tsx";
import { BarPeople } from "./barPeople.tsx";
import { ScreenMask } from "../desktop/screenMask.tsx";
import { Desktop } from "../desktop/desktop.tsx";
import { DESKTOP_BAR } from "../desktop/desktop.canvas.tsx";
import { barFrame } from "../desktop/screen-corners.ts";
import { Frost, isZoomable, percent } from "../frost.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

/** The desktop's apps' data, for the desktop shown after signing in. */
const DESKTOP_DB = `${FILES}\n${MESSAGES}`;
import { USERS, usersOf, type LockUser } from "./users.ts";

//
// Types.
//

type People = "1" | "3" | "8" | "12";

/** One background for everybody, or each person's own choice (T310). */
type LiveBackground = LockBackgroundKind | "mixed";

interface FieldCase {
  readonly label: string;
  readonly text: string;
  readonly check: SecretCheck;
  readonly isCapsLockOn?: boolean;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const W = 1440;
const H = 900;

/** Displays, in the points the desktop would use them at (T1618). */
const DISPLAYS = [
  { value: "laptop", label: "Laptop 1440", w: 1440, h: 900 },
  { value: "24", label: "24 inch", w: 1920, h: 1080 },
  { value: "27", label: "27 inch", w: 2560, h: 1440 },
  { value: "32", label: "32 inch", w: 3008, h: 1692 },
  { value: "wide", label: "Ultrawide", w: 3440, h: 1440 },
];
/** Where the person and the field stand (T1618): the bottom place mirrors the time's at the top. */
const PROMPTS = [
  { value: "center", label: "Centered (today)" },
  { value: "bottom", label: "At the bottom" },
];
const VIEWS = [
  { value: "fitted", label: "Fitted" },
  { value: "full", label: "Full size" },
];
/** The row of switches over the screen. */
const BAR_H = 40;

const DESIGNS: { value: LockDesign; label: string }[] = [
  { value: "a", label: "A: row" },
  { value: "b", label: "B: clock first" },
  { value: "c", label: "C: one person first" },
];

/** The live entry's switch: the trial of T232 first (one person, a bar at the top right), then the
 *  three the other entries show. */
const LIVE_DESIGNS: { value: LockDesign; label: string }[] = [{ value: "d", label: "D: one person, a bar" }, ...DESIGNS];

const BACKGROUNDS: { value: LockBackgroundKind; label: string }[] = [
  { value: "dust", label: "Dust" },
  { value: "bands", label: "Light bands" },
  { value: "dunes", label: "Dunes" },
  { value: "wallpaper", label: "Wallpaper" },
  { value: "bright", label: "Bright wallpaper" },
];

/** The live entry's switch: the gold (T232) first, then each person's own choice, then their own
 *  wallpaper for everybody, sharp or blurred, which the desktop behind shows too (T310), then the
 *  backgrounds the other entries show. */
const LIVE_BACKGROUNDS: { value: LiveBackground; label: string }[] = [
  { value: "gold", label: "Gold" },
  { value: "mixed", label: "Each their own" },
  { value: "own", label: "Their wallpaper" },
  { value: "ownBlurred", label: "Their wallpaper, blurred" },
  ...BACKGROUNDS,
];

/** "Each their own" (T310): what each person has chosen, in the order of the list, over again. The
 *  first has the gold, the next two their wallpaper, sharp and blurred. */
const THEIR_BACKGROUNDS: readonly LockBackgroundKind[] = ["gold", "own", "ownBlurred", "own"];

/** How long one person's background takes to cross into another's. */
const FADES: { value: string; label: string }[] = [
  { value: "600", label: "0.6 s, as the gold's color" },
  { value: "300", label: "0.3 s, as the person" },
];

/** The gold's light: its strength, what it passes through, and the flakes' shine (goldBackground.tsx). */
const RAYS: Record<string, number> = { none: 0, soft: 0.5, designed: 1, strong: 1.6 };
const LIGHTS: { value: GoldLight; label: string }[] = [
  { value: "shafts", label: "Broad shafts, through a window's frame" },
  { value: "leaves", label: "Fine shafts, through leaves" },
  { value: "beam", label: "One wide beam" },
];
const SHINE: Record<string, number> = { matte: 0, soft: 0.5, designed: 1, glittering: 2 };

/** How the gold lights the time (T310), tuned in the live entry's knobs. T232's look was tint 0.28,
 *  shade 0.3, light 0.95, glow 0.6, contrast 4.5: the contrast floor lifted the whole time to near
 *  white, so the shafts and the flakes barely showed on it. */
const TIME_LOOK: TimeLook = { tint: 0.6, shade: 0.1, light: 0.7, glow: 2, contrast: 1.5 };
const TIME_TINT = [0, 0.15, 0.28, 0.45, 0.6, 0.8, 1];
const TIME_SHADE = [0.03, 0.06, 0.1, 0.15, 0.2, 0.3];
const TIME_LIGHT = [0.25, 0.5, 0.7, 0.95, 1.4, 2];
const TIME_GLOW = [0.6, 1, 1.5, 2, 3, 4];
const TIME_CONTRAST = [1, 1.5, 2, 3, 4.5];

/** Signing in (T232): the move's length, the camera's travel through the flakes, the scale the
 *  desktop starts from (it settles to 1), and a moment to hold the move at, for looking at it. */
/** T310: "Let's try slightly shorter timing for the animation." (12:12Z, after 1.2 s.) */
const SIGN_IN_LENGTH: Record<string, number> = { "0.8 s": 0.8, "0.9 s": 0.9, "1 s": 1, "1.1 s": 1.1, "1.2 s (before)": 1.2 };
/** How far the camera travels through the flakes. T310: "the flakes animation is too dramatic"
 *  (11:37Z), then, with the streaks gone, "increase the Z distances, to give a feeling of
 *  acceleration" (11:47Z): 1.6 is the default; 1 was the first design, 0.4 the gentle one. */
const TRAVEL: Record<string, number> = { "0.4": 0.4, "1": 1, "1.6": 1.6, "2.4": 2.4, "3.2": 3.2 };
/** T310: "The flake get distorted during the animation. Could we not?" */
const STREAKS: Record<string, number> = { "keep their shape": 0, "streak (before)": 1 };
/** Locking (T310, 16:34Z): "the problem is the animation curve of the zoom. I want it to be way
 *  softer ending." Locking takes its own curve and length; the screen, the desktop, the blur and
 *  the flakes all take them. */
const LOCK_CURVES: Record<string, readonly [number, number, number, number]> = {
  "long glide": [0.2, 0, 0, 1],
  "softer landing": [0.4, 0, 0, 1],
  "even": [0.3, 0, 0.3, 1],
  "as signing in (before)": [0.5, 0, 0.1, 1],
};
const LOCK_LENGTH: Record<string, number> = { "1 s": 1, "1.2 s": 1.2, "1.4 s": 1.4, "1.8 s (before)": 1.8 };
/** T310, 16:41Z: "Long glide is fine, but again, the curve needs to be steeper at the end. I want a
 *  BUTTER smooth ending (for the flakes, the UI can already be interactive and in final position by
 *  that point)." The flakes glide on, on the same curve, for longer than the screen's move. */
const LOCK_FLAKES_LENGTH: Record<string, number> = { "as the screen (before)": 0, "2.4 s": 2.4, "3 s": 3, "4 s": 4 };
/** T310, 16:19Z, of locking: "the end is too brutal". As the camera goes back, the flakes it had
 *  passed came back all at once, large, near the lens, at the end of the move: they fade in now,
 *  over this band of depth (the scene's units). */
const LENS_FADES: Record<string, number> = { "fade in": 0.6, "fade in slowly": 1.2, "all at once (before)": 0 };
/** T310: "the animation curve feels wrong. I want something much smoother." (11:37Z), then "The
 *  start should be SMOOTH and the end as well. Like a very soft landing." (11:57Z). The lock
 *  screen, the desktop, the blur and the flight through the flakes all take the one curve, played
 *  exactly. The default starts as gently as an ease-in-out and spends most of its time slowing
 *  down (its second handle at 0.1, 1: a long, soft landing); the others are the standard ones:
 *  quart in-out (both ends very soft, a quicker middle), CSS's ease-in-out (0.42, 0, 0.58, 1,
 *  the platform default on Apple's and the web's), and the sine in-out of iteration 17. */
const CURVES: Record<string, readonly [number, number, number, number] | undefined> = {
  "soft landing": [0.5, 0, 0.1, 1],
  "quart in-out": [0.76, 0, 0.24, 1],
  "CSS ease-in-out": [0.42, 0, 0.58, 1],
  "sine in-out": [0.37, 0, 0.63, 1],
};
const DESKTOP_FROM: Record<string, number> = { smaller: 0.94, larger: 1.06, none: 1 };
/** T310: the scale the whole lock screen grows to as it leaves, and the blur, in points, that it
 *  fades out with and that the desktop fades in from. */
const ZOOM: Record<string, number> = { none: 1, "1.05": 1.05, "1.1": 1.1, "1.2": 1.2, "1.4": 1.4 };
const LEAVE_BLUR: Record<string, number> = { none: 0, "4 pt": 4, "8 pt": 8, "12 pt": 12, "20 pt": 20 };
const HOLD_AT: Record<string, number | undefined> = { off: undefined, "0": 0, "0.25": 0.25, "0.5": 0.5, "0.75": 0.75, "1": 1 };

type Phase = "locked" | "leaving" | "in" | "locking";

/** The live entry's clock (T310): still at 10:24, or a minute every three seconds, to see the
 *  digits roll. */
/** How long the gold takes to change to another person's color, in seconds (T310). */
const COLOR_LENGTHS = [0, 0.3, 0.6, 1, 1.5, 2];

const CLOCKS: Record<string, number | undefined> = { "a minute every 3 s": 3000, still: undefined };

/** Layout D's "Signed in" (T310): in the line under the field, or under the name with its space
 *  taken back when the person has no session open. */
const SESSION_PLACES: { value: SessionPlace; label: string }[] = [
  { value: "field", label: "Under the field" },
  { value: "name", label: "Under the name" },
];

/** T310 (the owner, 2026-12-22: "The animated numbers still crop and don't blur. Can we have a
 *  version with the updated animated numbers?"): the time as the interface's own text, rolling and
 *  blurring as the animated number draws it, or drawn by the gold, lit by it. */
const TIMES = [
  { value: "text", label: "Text: rolls and blurs" },
  { value: "lit", label: "Lit by the gold" },
];

/** Layout D's bar (T310): a laptop's (battery, Wi-Fi) or a desktop's (a wired network). */
const MACHINES: { value: LockMachine; label: string }[] = [
  { value: "laptop", label: "Laptop" },
  { value: "desktop", label: "Desktop" },
];

const PEOPLE: { value: People; label: string }[] = [
  { value: "1", label: "One" },
  { value: "3", label: "Three" },
  { value: "12", label: "Twelve" },
];

/** The live entry's switch: eight too, where layout D's bar first folds people into its menu. */
const LIVE_PEOPLE: { value: People; label: string }[] = [...PEOPLE.slice(0, 2), { value: "8", label: "Eight" }, PEOPLE[2]!];

/** The backgrounds' colors: the chosen person's (undefined), the accent, two of ours. */
const COLORS: Record<string, string | undefined> = { person: undefined, accent: "#f0b100", blue: "#3b6fd1", rose: "#c43b6e", teal: "#1f9c94" };

const SPEEDS: Record<string, number> = { still: 0, slow: 0.5, normal: 1, fast: 2 };

/** The dust's depth of field (dustBackground.tsx): 0 is all in focus. */
const FOCUS: Record<string, number> = { none: 0, half: 0.5, designed: 1, deep: 2 };

const BRIGHTNESS: Record<string, number> = { dim: 0.6, designed: 1, bright: 1.5 };

/** Moments of the dust's own time shown side by side, in seconds. */
const MOMENTS = [0, 20, 40, 75];

/** The rest about the designs, the backgrounds and the knobs is in design/lock-screen.md. */
const NOTE = "For the owner to choose (T205): the screen shown when the machine is locked or nobody is signed in. Three layouts, over the person's own wallpaper or an animated background. Try it: type anything and Return (refused; five refusals close the field for a minute), or \"letmein\" (accepted). Left and Right choose the person while the field is empty, Escape clears and then goes back, and every person is also a button. The knobs (in the canvas's knob panel) set the background's color, speed and density, the screen's corners and caps lock.";

const FIELD_CASES: readonly FieldCase[] = [
  { label: "Empty", text: "", check: "idle" },
  { label: "Typing", text: "hunter", check: "idle" },
  { label: "Checking", text: "hunter", check: "checking" },
  { label: "Refused", text: "", check: "refused" },
  { label: "Too many attempts", text: "", check: "locked" },
  { label: "Caps Lock on", text: "ab", check: "idle", isCapsLockOn: true },
];

//
// Props.
//

interface ShrunkProps {
  readonly scale: number;
  readonly caption: string;
  readonly children: ReactNode;
}

interface CropProps {
  readonly w: number;
  readonly h: number;
  readonly caption: string;
  readonly children: ReactNode;
}

interface LiveProps {
  /** The screen's size. */
  readonly w: number;
  readonly h: number;
  /** LockScreen's: where the person and the field stand. */
  readonly promptBottom?: number;
  /** What to draw around the screen instead of the switches beside it; `lockAgain` is there once
   *  signed in. */
  readonly frame?: (screen: ReactNode, lockAgain: ReactNode) => ReactNode;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Side = tiwi(Column)`
  w-[392px]
  gap-3
`;

const Control = tiwi(Column)`
  gap-1
`;

const ControlLabel = tiwi.text`
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Grid = tiwi(Column)`
  gap-3
`;

const GridRow = tiwi(Row)`
  items-start
  gap-4
`;

// Two crops, one above the other, in one cell of a row.
const Stack = tiwi(Column)`
  gap-3
`;

const Cell = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Stage = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Behind = tiwi.view`
  absolute
`;

const Box = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
`;

const Inner = tiwi.view`
  absolute
`;

const ClockLine = tiwi(Column)`
  absolute
  items-center
  gap-1
`;

const FieldBox = tiwi(Column)`
  absolute
  items-center
  justify-center
`;

const Tiles = tiwi(Row)`
  absolute
  items-start
  justify-center
  gap-4
`;

const CasesNote = tiwi.text`
  w-[1800px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Window = tiwi(Column)`
  w-full
  h-full
`;

const Switches = tiwi(Row)`
  h-10
  items-center
  justify-center
  gap-4
`;

const Pan = tiwi.scroll`
  grow
  min-h-0
`;

const Page = tiwi.view`
  relative
  overflow-hidden
  self-center
  shrink-0
`;

//
// Component.
//

/** A whole 1440 by 900 screen drawn at `scale`, in a box of the scaled size. */
const Shrunk: FC<ShrunkProps> = props => {
  const { scale, caption, children } = props;
  const w = Math.round(W * scale);
  const h = Math.round(H * scale);

  return (
    <Cell>
      <Caption>{caption}</Caption>
      <Box style={{ w, h }}>
        <Inner role="none" style={{ abs: [(w - W) / 2, (h - H) / 2], w: W, h: H, scale }}>{children}</Inner>
      </Box>
    </Cell>
  );
};

/** A part of the screen at full size, over the frozen light bands in the user's color. */
const Crop: FC<CropProps> = props => {
  const { w, h, caption, children } = props;

  return (
    <Cell>
      <Caption>{caption}</Caption>
      <Box style={{ w, h }}>
        <LockBackground kind="bands" w={w} h={h} color={USERS[0]!.color} speed={1} density="medium" isFrozen />
        {children}
      </Box>
    </Cell>
  );
};

const Live: FC<LiveProps> = props => {
  const { w, h, promptBottom, frame } = props;
  const [design, setDesign] = useState<LockDesign>("d");
  const [liveBackground, setLiveBackground] = useState<LiveBackground>("gold");
  const [fadeName, setFadeName] = useState("600");
  const [people, setPeople] = useState<People>("3");
  const [sessionPlace, setSessionPlace] = useState<SessionPlace>("field");
  const [machine, setMachine] = useState<LockMachine>("laptop");
  const [curveName, setCurveName] = useState("soft landing");
  const [lengthName, setLengthName] = useState("1 s");
  const [timeName, setTimeName] = useState("lit");
  const [personID, setPersonID] = useState(USERS[0]!.id);
  const [travelName, setTravelName] = useState("1.6");
  const [streakName, setStreakName] = useState("keep their shape");
  const [lensFadeName, setLensFadeName] = useState("fade in slowly");
  const [lockCurveName, setLockCurveName] = useState("long glide");
  const [lockLengthName, setLockLengthName] = useState("1.2 s");
  const [lockFlakesName, setLockFlakesName] = useState("3 s");
  const k = useKnobs({
    color: knob<string>("person", Object.keys(COLORS)),
    speed: knob<string>("normal", Object.keys(SPEEDS)),
    density: knob<BackgroundDensity>("medium", ["low", "medium", "high"]),
    glows: knob<boolean>(false),
    focus: knob<string>("designed", Object.keys(FOCUS)),
    brightness: knob<string>("designed", Object.keys(BRIGHTNESS)),
    rays: knob<string>("designed", Object.keys(RAYS)),
    light: knob<GoldLight>("shafts", LIGHTS.map(l => l.value)),
    shine: knob<string>("designed", Object.keys(SHINE)),
    corners: knob<number>(16, [0, 16, 22]),
    capsLock: knob<boolean>(false),
    desktopFrom: knob<string>("smaller", Object.keys(DESKTOP_FROM)),
    zoom: knob<string>("1.1", Object.keys(ZOOM)),
    blur: knob<string>("8 pt", Object.keys(LEAVE_BLUR)),
    holdAt: knob<string>("off", Object.keys(HOLD_AT)),
    reduceMotion: knob<boolean>(false),
    colorChange: knob<number>(0.6, COLOR_LENGTHS),
    clock: knob<string>("a minute every 3 s", Object.keys(CLOCKS)),
    timeTint: knob<number>(TIME_LOOK.tint, TIME_TINT),
    timeShade: knob<number>(TIME_LOOK.shade, TIME_SHADE),
    timeLight: knob<number>(TIME_LOOK.light, TIME_LIGHT),
    timeGlow: knob<number>(TIME_LOOK.glow, TIME_GLOW),
    timeContrast: knob<number>(TIME_LOOK.contrast, TIME_CONTRAST),
  });
  // The person chosen, kept when the screen is locked again; the first when they are not listed.
  const users = usersOf(Number(people));
  const chosen = Math.max(0, users.findIndex(u => u.id === personID));
  const person = users[chosen]!;
  const background = liveBackground === "mixed" ? THEIR_BACKGROUNDS[chosen % THEIR_BACKGROUNDS.length]! : liveBackground;
  const speed = SPEEDS[k.speed] ?? 1;
  const [minutes, setMinutes] = useState(LOCK_MINUTES);
  const tick = isSnapshot() ? undefined : CLOCKS[k.clock];
  useEffect(() => {
    if (tick === undefined) return;
    const t = setInterval(() => setMinutes(m => m + 1), tick);
    return () => clearInterval(t);
  }, [tick]);
  // Signing in: the desktop is mounted at its start scale, then (the next commit) set to 1 on the
  // move's own curve; the lock screen fades on it and is removed when it has. Held, both stand
  // at that point of the move. Reduced motion: the fade alone.
  const [phase, setPhase] = useState<Phase>("locked");
  const [hasArrived, setHasArrived] = useState(false);
  // Locking has its own curve and length (T310, 16:34Z).
  const isLocking = phase === "locking";
  const signInLength = SIGN_IN_LENGTH[lengthName] ?? 1;
  const lockLength = LOCK_LENGTH[lockLengthName] ?? 1.2;
  const lockFlakes = Math.max(lockLength, LOCK_FLAKES_LENGTH[lockFlakesName] ?? 0);
  const length = isLocking ? lockLength : signInLength;
  const curve = isLocking ? LOCK_CURVES[lockCurveName] : CURVES[curveName];
  const holdAt = HOLD_AT[k.holdAt];
  useEffect(() => {
    if (phase !== "leaving" || holdAt !== undefined) return;
    setHasArrived(true);
    const t = setTimeout(() => setPhase("in"), signInLength * 1000 + 150);
    return () => clearTimeout(t);
  }, [phase, holdAt, signInLength]);
  // Locking again (T310): the sign-in's move backward. The lock screen comes in from grown and
  // blurred over the desktop, which shrinks back and blurs; then the desktop is removed. The same
  // while the sign-in still moves; held part way, it is locked at once. Each lock is a new lock
  // screen (its key), so nothing of what was typed in the last one is kept.
  const [lockCount, setLockCount] = useState(0);
  const lockAgain = () => {
    setLockCount(n => n + 1);
    setPhase(phase === "leaving" && holdAt !== undefined ? "locked" : "locking");
    setHasArrived(false);
  };
  // Locking: once the screen's own move is done (the flakes glide on), the desktop behind it is
  // removed. It is covered by then, and while it is there it keeps the keyboard focus, so the
  // password field could not take it (T310, 16:43Z: "don't wait so long to focus the password
  // again. It should be as soon as the UI animation is done, not the full animation.").
  const [isLockScreenIn, setIsLockScreenIn] = useState(false);
  useEffect(() => {
    if (phase !== "locking") { setIsLockScreenIn(false); return; }
    const t = setTimeout(() => setIsLockScreenIn(true), lockLength * 1000 + 100);
    return () => clearTimeout(t);
  }, [phase, lockLength]);
  useEffect(() => {
    if (phase !== "locking") return;
    // A second after the flakes' move, so that a move whose first frames came late is never cut
    // short.
    const t = setTimeout(() => setPhase("locked"), lockFlakes * 1000 + 1000);
    return () => clearTimeout(t);
  }, [phase, lockFlakes]);
  // Over the person's own wallpaper the background is the desktop's: it stays where it is, and only
  // what is over it moves (T310: "The enter animation will also be different when it's the same
  // background"). Blurred, it comes into focus as the desktop.
  const isOwn = isOwnWallpaper(background);
  // Over the gold the whole desktop zooms in, its bar with it (T310, 12:19Z: "When it's the gold
  // animation, no need for the menu bar to be animated differently. just the zoom with the rest.").
  // Over the person's own wallpaper the wallpaper and the bar stay; the windows zoom as over the
  // gold, and the bar comes down as a crop (12:19Z: "the windows should have the same zoom
  // animation as in the gold case (and without moving down with the bar appearing").
  const from = k.reduceMotion ? 1 : DESKTOP_FROM[k.desktopFrom] ?? 1;
  const zoomed = holdAt !== undefined ? from + (1 - from) * holdAt : hasArrived ? 1 : from;
  const desktopScale = isOwn ? 1 : zoomed;
  const windowsScale = zoomed;
  const leaveBlur = k.reduceMotion ? 0 : LEAVE_BLUR[k.blur] ?? 0;
  const desktopBlur = background === "own" ? 0 : background === "ownBlurred" ? 40 : leaveBlur;
  // Over the gold the desktop appears and leaves as one drawing, on the renderer's own zoom, when
  // that can play the move (T310: "There are still slowdowns during signin/signout"). Locking, it
  // leaves once its frost is off and the lock screen's field is there: the keyboard focus it had
  // goes to that field, and would go elsewhere if it left first.
  const isDesktopDrawnOnce = !isOwn && !!curve && holdAt === undefined && from !== 1 && isZoomable(from, desktopBlur);
  const [isDesktopLeft, setIsDesktopLeft] = useState(false);
  useEffect(() => { if (phase !== "locking") setIsDesktopLeft(false); }, [phase]);
  const desktopPlace = { abs: [0, 0] as [number, number], w, h };
  const desktopMotion = curve ? { motion: { d: length, e: [...curve] } } : {};
  const screen = (
    <LockScreen
      key={`${design}-${people}-${lockCount}`}
      design={design}
      users={users}
      w={w}
      h={h}
      promptBottom={promptBottom}
      background={background}
      fadeLength={fadeName === "300" ? 300 : 600}
      color={COLORS[k.color]}
      speed={speed === 0 ? 1 : speed}
      density={k.density}
      isFrozen={speed === 0 || isSnapshot()}
      hasGlows={k.glows}
      focus={FOCUS[k.focus]}
      brightness={BRIGHTNESS[k.brightness]}
      rays={RAYS[k.rays]}
      light={k.light}
      shine={SHINE[k.shine]}
      colorLength={k.colorChange}
      isTimeLit={timeName === "lit"}
      timeLook={{ tint: k.timeTint, shade: k.timeShade, light: k.timeLight, glow: k.timeGlow, contrast: k.timeContrast }}
      cornerRadius={k.corners}
      isCapsLockOn={k.capsLock}
      initialChosen={chosen}
      isInitiallyAtRest={design === "b"}
      onUnlock={() => setPhase("leaving")}
      onArrive={() => setIsDesktopLeft(true)}
      onChoose={u => setPersonID(u.id)}
      sessionPlace={sessionPlace}
      minutes={minutes}
      machine={machine}
      leaving={phase === "leaving" ? { length, travel: TRAVEL[travelName] ?? 1.6, streak: STREAKS[streakName] ?? 0, zoom: ZOOM[k.zoom] ?? 1, blur: leaveBlur, curve, at: holdAt, isReduced: k.reduceMotion } : phase === "locking" ? { length, travel: TRAVEL[travelName] ?? 1.6, streak: STREAKS[streakName] ?? 0, zoom: ZOOM[k.zoom] ?? 1, blur: leaveBlur, curve, isReduced: k.reduceMotion, isArriving: true, lensFade: LENS_FADES[lensFadeName] ?? 0, sceneLength: lockFlakes } : undefined}
    />
  );
  const corner = k.corners === 16 ? "r16" : k.corners === 22 ? "r22" : "square";
  const stage = (
    <Stage style={{ w, h }}>
      {phase === "locked" || isLockScreenIn || (isDesktopDrawnOnce && isDesktopLeft) ? null : (
        <Frost.Provider value={!isDesktopDrawnOnce || phase === "in"}>
          <Behind
            role="none"
            spring={curve ? undefined : [length, 0]}
            style={isDesktopDrawnOnce ? { ...desktopPlace, enter: `zoom-${percent(from)}`, exit: `scale-${percent(from)}`, blur_fade: desktopBlur, ...desktopMotion } : { ...desktopPlace, scale: desktopScale, ...desktopMotion }}
            bind={desktopBlur > 0 && !isDesktopDrawnOnce ? [{ p: "blur", src: "lock-leave", i: [0, 1], o: [desktopBlur, 0] }] : undefined}
          >
            <Desktop layout="bar-and-dock" barFrame={barFrame(corner, "black", DESKTOP_BAR)} wallpaper={isOwn ? <PersonWallpaper user={person} w={w} h={h} /> : undefined} isBarHidden={isOwn && holdAt === undefined && !hasArrived && !k.reduceMotion} windowsScale={isOwn ? windowsScale : 1} barMotion={curve ? { d: length, e: curve } : undefined} testID="lock-desktop" />
          </Behind>
        </Frost.Provider>
      )}
      {phase === "in" ? null : screen}
    </Stage>
  );

  const masked = k.corners === 0 ? stage : <ScreenMask corner={k.corners === 16 ? "r16" : "r22"} w={w} h={h}>{stage}</ScreenMask>;
  const again = phase === "locked" || phase === "locking" ? null : <Button testID="lock-sign-out" onPress={lockAgain}>Lock again</Button>;
  if (frame) return <>{frame(masked, again)}</>;

  return (
    <Layout>
      {masked}
      <Side>
        <Control>
          <ControlLabel>Design</ControlLabel>
          <SegmentedControl label="Design" options={LIVE_DESIGNS} value={design} size="small" testID="lock-design" onChange={setDesign} />
        </Control>
        <Control>
          <ControlLabel>Background</ControlLabel>
          <Select label="Background" options={LIVE_BACKGROUNDS} value={liveBackground} size="small" testID="lock-background-choice" onChange={v => setLiveBackground(v as LiveBackground)} />
        </Control>
        <Control>
          <ControlLabel>One background into another</ControlLabel>
          <SegmentedControl label="One background into another" options={FADES} value={fadeName} size="small" testID="lock-fade-choice" onChange={setFadeName} />
        </Control>
        <Control>
          <ControlLabel>People</ControlLabel>
          <SegmentedControl label="People" options={LIVE_PEOPLE} value={people} size="small" testID="lock-people" onChange={setPeople} />
        </Control>
        {design === "d" ? (
          <Control>
            <ControlLabel>Signed in</ControlLabel>
            <SegmentedControl label="Signed in" options={SESSION_PLACES} value={sessionPlace} size="small" testID="lock-session-place" onChange={setSessionPlace} />
          </Control>
        ) : null}
        {design === "d" ? (
          <Control>
            <ControlLabel>Machine</ControlLabel>
            <SegmentedControl label="Machine" options={MACHINES} value={machine} size="small" testID="lock-machine" onChange={setMachine} />
          </Control>
        ) : null}
        <Control>
          <ControlLabel>The time over the gold</ControlLabel>
          <SegmentedControl label="The time over the gold" options={TIMES} value={timeName} size="small" testID="lock-time-choice" onChange={setTimeName} />
        </Control>
        <Control>
          <ControlLabel>Sign-in length</ControlLabel>
          <SegmentedControl label="Sign-in length" options={Object.keys(SIGN_IN_LENGTH).map(l => ({ value: l, label: l }))} value={lengthName} size="small" testID="lock-length" onChange={setLengthName} />
        </Control>
        <Control>
          <ControlLabel>Sign-in curve</ControlLabel>
          <SegmentedControl label="Sign-in curve" options={Object.keys(CURVES).map(c => ({ value: c, label: c }))} value={curveName} size="small" testID="lock-curve" onChange={setCurveName} />
        </Control>
        <Control>
          <ControlLabel>Flight through the flakes</ControlLabel>
          <SegmentedControl label="Flight through the flakes" options={Object.keys(TRAVEL).map(t => ({ value: t, label: t }))} value={travelName} size="small" testID="lock-travel" onChange={setTravelName} />
        </Control>
        <Control>
          <ControlLabel>Flakes during the move</ControlLabel>
          <SegmentedControl label="Flakes during the move" options={Object.keys(STREAKS).map(t => ({ value: t, label: t }))} value={streakName} size="small" testID="lock-streak" onChange={setStreakName} />
        </Control>
        <Control>
          <ControlLabel>Locking curve</ControlLabel>
          <SegmentedControl label="Locking curve" options={Object.keys(LOCK_CURVES).map(c => ({ value: c, label: c }))} value={lockCurveName} size="small" testID="lock-lock-curve" onChange={setLockCurveName} />
        </Control>
        <Control>
          <ControlLabel>Locking length (the screen)</ControlLabel>
          <SegmentedControl label="Locking length" options={Object.keys(LOCK_LENGTH).map(l => ({ value: l, label: l }))} value={lockLengthName} size="small" testID="lock-lock-length" onChange={setLockLengthName} />
        </Control>
        <Control>
          <ControlLabel>The flakes' glide when locking</ControlLabel>
          <SegmentedControl label="The flakes' glide when locking" options={Object.keys(LOCK_FLAKES_LENGTH).map(l => ({ value: l, label: l }))} value={lockFlakesName} size="small" testID="lock-lock-flakes" onChange={setLockFlakesName} />
        </Control>
        <Control>
          <ControlLabel>Flakes at the end of locking</ControlLabel>
          <SegmentedControl label="Flakes at the end of locking" options={Object.keys(LENS_FADES).map(t => ({ value: t, label: t }))} value={lensFadeName} size="small" testID="lock-lens-fade" onChange={setLensFadeName} />
        </Control>
        {again}
        <Note>{NOTE}</Note>
      </Side>
    </Layout>
  );
};

/** `testID` must differ between screens that show the gold side by side: it names the clock's
 *  time, which the scene draws (goldBackground.tsx). */
const screenOf = (design: LockDesign, background: LockBackgroundKind, users: readonly LockUser[], isAtRest: boolean, density: BackgroundDensity = "medium", testID = "lock") => (
  <LockScreen design={design} users={users} w={W} h={H} background={background} color={undefined} speed={1} density={density} isFrozen cornerRadius={0} initialChosen={0} isInitiallyAtRest={isAtRest} testID={testID} />
);

/** The login screen at the sizes of real displays (T1618), whole in the window or at full size.
 *  The screen keeps its state as the view changes; another display is another screen. */
const LargerDisplays: FC = () => {
  const [display, setDisplay] = useState("27");
  const [prompt, setPrompt] = useState("center");
  const [view, setView] = useState("fitted");
  const root = useRef<HostNode>(null);
  const [room, setRoom] = useState<readonly [number, number]>([1000, 700]);
  // The window's room, read from the screen: it opens at any size and may be resized.
  useEffect(() => {
    const read = () => {
      const r = root.current ? native.rect(root.current) : null;
      if (r && r[2] > 0) setRoom(was => (was[0] === r[2] && was[1] === r[3] ? was : [r[2], r[3]]));
    };
    void notifyOnNextCommit().then(read);
    const t = isSnapshot() ? undefined : setInterval(read, 300);
    return () => clearInterval(t);
  }, []);
  const { w, h } = DISPLAYS.find(d => d.value === display)!;
  const scale = view === "full" ? 1 : Math.min(1, room[0] / w, (room[1] - BAR_H) / h);
  const size = { w: Math.floor(w * scale), h: Math.floor(h * scale) };
  // At full size the window opens on the prompt: the middle across, and as far down as it stands.
  const pan = useRef<HostNode>(null);
  useEffect(() => {
    if (view !== "full") return;
    const y = Math.max(0, h - (room[1] - BAR_H));
    void notifyOnNextCommit().then(() => { if (pan.current) native.scrollTo(pan.current, Math.max(0, (w - room[0]) / 2), prompt === "bottom" ? y : y / 2); });
  }, [view, prompt, w, h]);

  return (
    <Window ref={root} measure>
      <Live
        key={display}
        w={w}
        h={h}
        promptBottom={prompt === "bottom" ? Math.round(h * 0.1) : undefined}
        frame={(screen, lockAgain) => (
          <>
            <Switches>
              <SegmentedControl label="Display" options={DISPLAYS} value={display} size="small" testID="large-display" onChange={setDisplay} />
              <SegmentedControl label="Prompt" options={PROMPTS} value={prompt} size="small" testID="large-prompt" onChange={setPrompt} />
              <SegmentedControl label="View" options={VIEWS} value={view} size="small" testID="large-view" onChange={setView} />
              {lockAgain}
            </Switches>
            <Pan ref={pan} horizontal vertical panning="free">
              <Page style={size}>
                <Inner role="none" style={{ abs: [(size.w - w) / 2, (size.h - h) / 2], w, h, ...(scale === 1 ? {} : { scale }) }}>{screen}</Inner>
              </Page>
            </Pan>
          </>
        )}
      />
    </Window>
  );
};

export const LockScreenLargerDisplays = entry("Login screen: larger displays (compare)", () => <LargerDisplays />,
  { group: GROUP, padding: 0, center: false, background: "sunken", moving: true, db: DESKTOP_DB, now: NOW });

export const LockScreenCompare = entry("Lock screen (compare)", () => <Live w={W} h={H} />,
  { group: GROUP, size: [1904, 1000], padding: 24, background: "sunken", moving: true, db: DESKTOP_DB, now: NOW });

export const LockScreenBackgrounds = entry("Lock screen: A, B and C over each background (compare)", () => (
  <Grid>
    {DESIGNS.map(d => (
      <GridRow key={d.value}>
        {BACKGROUNDS.map(b => (
          <Shrunk key={b.value} scale={0.24} caption={`${d.label}, ${b.label}${d.value === "b" ? ", after a key" : ""}`}>
            {screenOf(d.value, b.value, usersOf(3), false)}
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1888, 860], padding: 24, background: "sunken" });

export const LockScreenDust = entry("Lock screen: the dust at four moments (compare)", () => (
  <Grid>
    {[MOMENTS.slice(0, 2), MOMENTS.slice(2)].map(row => (
      <GridRow key={row[0]}>
        {row.map(t => (
          <Shrunk key={t} scale={0.5} caption={`The dust at ${t} s`}>
            <Box style={{ w: W, h: H }}>
              <DustBackground w={W} h={H} color={USERS[0]!.color} speed={1} density="medium" isFrozen time={t} />
            </Box>
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1520, 1040], padding: 24, background: "sunken" });

export const LockScreenDustLook = entry("Lock screen: the dust's depth of field and density (compare)", () => (
  <Grid>
    <GridRow>
      {Object.entries(FOCUS).filter(([key]) => key !== "half").map(([key, focus]) => (
        <Shrunk key={key} scale={0.34} caption={`Depth of field: ${key}`}>
          <Box style={{ w: W, h: H }}>
            <DustBackground w={W} h={H} color={USERS[0]!.color} speed={1} density="medium" isFrozen focus={focus} />
          </Box>
        </Shrunk>
      ))}
    </GridRow>
    <GridRow>
      {(["low", "medium", "high"] as const).map(density => (
        <Shrunk key={density} scale={0.34} caption={`Density: ${density}, over design C`}>
          {screenOf("c", "dust", usersOf(3), false, density)}
        </Shrunk>
      ))}
    </GridRow>
  </Grid>
), { group: GROUP, size: [1560, 760], padding: 24, background: "sunken" });

/** The scene alone at a stage's size, frozen at `time`, in `color`, with the clock lit in it. */
const goldScreen = (color: string | undefined, users: readonly LockUser[], chosen: number, testID: string, time = 40, light: GoldLight = "shafts", design: LockDesign = "c") => (
  <LockScreen design={design} users={users} w={W} h={H} background="gold" color={color} speed={1} density="medium" isFrozen frozenAt={time} light={light} cornerRadius={0} initialChosen={chosen} isInitiallyAtRest={design === "b"} testID={testID} />
);

export const LockScreenGoldPeople = entry("Lock screen: the scene in each person's color (compare)", () => (
  <Grid>
    {[0, 4, 8].map(first => (
      <GridRow key={first}>
        {USERS.slice(first, first + 4).map((u, i) => (
          <Shrunk key={u.id} scale={0.3} caption={`${u.name} (${u.color})`}>
            {goldScreen(undefined, USERS, first + i, `lock-${u.id}`)}
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1824, 948], padding: 24, background: "sunken" });

export const LockScreenOwnWallpaper = entry("Lock screen: each person's own wallpaper, sharp and blurred (compare)", () => (
  <Grid>
    {(["own", "ownBlurred"] as const).map(kind => (
      <GridRow key={kind}>
        {[0, 1, 2].map(i => (
          <Shrunk key={i} scale={0.3} caption={`${USERS[i]!.name}, ${kind === "own" ? "sharp" : "blurred"}`}>
            <LockScreen design="d" users={usersOf(3)} w={W} h={H} background={kind} color={undefined} speed={1} density="medium" isFrozen cornerRadius={0} initialChosen={i} testID={`lock-${kind}-${i}`} />
          </Shrunk>
        ))}
      </GridRow>
    ))}
    <GridRow>
      {[0, 1, 2].map(i => (
        <Shrunk key={i} scale={0.3} caption={i === 0 ? "Sign-in starts: the area over the bar" : `${USERS[i]!.name}'s desktop, behind`}>
          <ScreenMask corner="r16" w={W} h={H}>
            <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", DESKTOP_BAR)} wallpaper={<PersonWallpaper user={USERS[i]!} w={W} h={H} />} isBarHidden={i === 0} testID={`lock-desktop-${i}`} />
          </ScreenMask>
        </Shrunk>
      ))}
    </GridRow>
  </Grid>
), { group: GROUP, size: [1368, 940], padding: 24, background: "sunken", db: DESKTOP_DB, now: NOW });

export const LockScreenGoldLights = entry("Lock screen: the rays, three ways (compare)", () => (
  <Grid>
    {[40, 75].map(t => (
      <GridRow key={t}>
        {LIGHTS.map(l => (
          <Shrunk key={l.value} scale={0.4} caption={`${l.label}${l.value === "shafts" ? " (proposed)" : ""}, at ${t} s`}>
            {goldScreen(undefined, usersOf(3), 0, `lock-${l.value}-${t}`, t, l.value, "b")}
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1824, 860], padding: 24, background: "sunken" });

/** The clock at four moments of the scene's time, in seconds, chosen by looking at it every five
 *  seconds over five minutes: a shaft across it, its right half in the shadow between shafts, a
 *  mote near the lens passing in front of it, a flare beside it. */
const CLOCK_MOMENTS: { readonly t: number; readonly label: string }[] = [
  { t: 220, label: "a shaft across it" },
  { t: 0, label: "its right half in the shadow between shafts" },
  { t: 46, label: "a mote near the lens in front of it" },
  { t: 185, label: "a flare beside it" },
];

/** The part of B's resting screen around its clock, at full size. Built from the screen's own
 *  layers (the scene under the time, the time, the scene's near part and the lit time over it),
 *  placed as the screen places them, so that no control of the screen lies outside the picture. */
const CLOCK_CROP = { x: 320, y: 200, w: 800, h: 320 };

export const LockScreenGoldClock = entry("Lock screen: the clock in the light, at four moments (compare)", () => (
  <Grid>
    {[CLOCK_MOMENTS.slice(0, 2), CLOCK_MOMENTS.slice(2)].map(row => (
      <GridRow key={row[0]!.t}>
        {row.map(m => (
          <Cell key={m.t}>
            <Caption>{`At ${m.t} s: ${m.label}`}</Caption>
            <Box style={{ w: CLOCK_CROP.w, h: CLOCK_CROP.h }}>
              <ScreenMask corner="square" w={CLOCK_CROP.w} h={CLOCK_CROP.h}>
                <Inner role="none" style={{ abs: [-CLOCK_CROP.x, -CLOCK_CROP.y], w: W, h: H }}>
                  <LockBackground kind="gold" w={W} h={H} color={USERS[0]!.color} speed={1} density="medium" isFrozen time={m.t} light="shafts" shapeOf={`lock-clock-${m.t}-time`} />
                </Inner>
                <ClockLine role="none" style={{ abs: [-CLOCK_CROP.x, Math.round(H * 0.3) - CLOCK_CROP.y], w: W }}>
                  <LockClock timeID={`lock-clock-${m.t}-time`} minutes={LOCK_MINUTES} isLarge />
                  <LockDay isLarge />
                </ClockLine>
                <Inner role="none" style={{ abs: [-CLOCK_CROP.x, -CLOCK_CROP.y], w: W, h: H }}>
                  <GoldBackground w={W} h={H} color={USERS[0]!.color} speed={1} density="medium" isFrozen time={m.t} light="shafts" shapeOf={`lock-clock-${m.t}-time`} layer="front" />
                </Inner>
              </ScreenMask>
            </Box>
          </Cell>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1680, 820], padding: 24, background: "sunken" });

const BANDS: { readonly only: "near" | "mid" | "far" | undefined; readonly label: string }[] = [
  { only: undefined, label: "All of it" },
  { only: "near", label: "Near: motes close to the lens, large soft discs" },
  { only: "mid", label: "Mid: around the clock's depth, in focus" },
  { only: "far", label: "Far: small and dim" },
];

export const LockScreenGoldDepth = entry("Lock screen: near, mid and far (compare)", () => (
  <Grid>
    {[BANDS.slice(0, 2), BANDS.slice(2)].map(row => (
      <GridRow key={row[0]!.label}>
        {row.map(b => (
          <Shrunk key={b.label} scale={0.5} caption={b.label}>
            <Box style={{ w: W, h: H }}>
              <GoldBackground w={W} h={H} color={USERS[0]!.color} speed={1} density="medium" isFrozen time={60} only={b.only} />
            </Box>
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1520, 1040], padding: 24, background: "sunken" });

/** Moments of the sign-in move shown side by side, 0 to 1. */
const SIGN_IN_MOMENTS = [0, 0.25, 0.5, 0.75];

export const LockScreenSignIn = entry("Lock screen: signing in over the gold, held at four moments (compare)", () => (
  <Grid>
    {[SIGN_IN_MOMENTS.slice(0, 2), SIGN_IN_MOMENTS.slice(2)].map(row => (
      <GridRow key={row[0]}>
        {row.map(at => (
          <Shrunk key={at} scale={0.5} caption={`Signing in, ${at * 100}% of the move`}>
            {/* The design the owner settled (T310): D over the gold, its time lit by the scene, 16 pt corners, the move on the soft landing. */}
            <ScreenMask corner="r16" w={W} h={H}>
              <Behind role="none" style={{ abs: [0, 0], w: W, h: H, scale: DESKTOP_FROM.smaller! + (1 - DESKTOP_FROM.smaller!) * at }} bind={[{ p: "blur", src: `lock-${at}-leave`, i: [0, 1], o: [8, 0] }]}>
                {/* The Files window alone: Messages' thread settles its scroll after it opens, so a held picture with it would not be still from its first frame. */}
                <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", DESKTOP_BAR)} initialFocus="files" showsFocusedOnly testID={`lock-desktop-${at}`} />
              </Behind>
              <LockScreen design="d" users={usersOf(3)} w={W} h={H} background="gold" color={undefined} speed={1} density="medium" isFrozen cornerRadius={16} initialChosen={0} machine="laptop" sessionPlace="field" leaving={{ length: 1, travel: 1.6, streak: 0, zoom: 1.1, blur: 8, curve: CURVES["soft landing"], at }} testID={`lock-${at}`} />
            </ScreenMask>
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1520, 1040], padding: 24, background: "sunken", db: DESKTOP_DB, now: NOW });

export const LockScreenPeople = entry("Lock screen: one, three and twelve people (compare)", () => (
  <Grid>
    {DESIGNS.map(d => (
      <GridRow key={d.value}>
        {PEOPLE.map(p => (
          <Shrunk key={p.value} scale={0.34} caption={`${d.label}, ${p.label.toLowerCase()}`}>
            {screenOf(d.value, "dunes", usersOf(Number(p.value)), false)}
          </Shrunk>
        ))}
      </GridRow>
    ))}
  </Grid>
), { group: GROUP, size: [1560, 1056], padding: 24, background: "sunken" });

export const LockScreenOneBar = entry("Lock screen: one person, a bar at the top right (compare)", () => (
  <Grid>
    <GridRow>
      {[1, 3].map(n => (
        <Shrunk key={n} scale={0.5} caption={n === 1 ? "One person" : `${n} people`}>
          {screenOf("d", "gold", usersOf(n), false, "medium", `lock-bar-${n}`)}
        </Shrunk>
      ))}
    </GridRow>
    <GridRow>
      <Shrunk scale={0.5} caption="8 people: four pictures and a menu of the other four">
        {screenOf("d", "gold", usersOf(8), false, "medium", "lock-bar-8")}
      </Shrunk>
      <Stack>
      <Crop w={680} h={86} caption="The bar with 8 people, at full size (over the light bands)">
        <LockControls inset={24} isOneBar>
          <BarPeople users={usersOf(8)} chosen={0} onChoose={() => undefined} />
        </LockControls>
      </Crop>
      <Crop w={680} h={86} caption="A desktop's bar: no battery, a wired network">
        <LockControls inset={24} isOneBar machine="desktop">
          <BarPeople users={usersOf(3)} chosen={0} onChoose={() => undefined} />
        </LockControls>
      </Crop>
      </Stack>
    </GridRow>
  </Grid>
), { group: GROUP, size: [1520, 1010], padding: 24, background: "sunken" });

export const LockScreenStates = entry("Lock screen: the field, the people and the controls (compare)", () => (
  <Grid>
    <CasesNote>The field's states under the chosen person, the tiles of people signed in and not (chosen, not chosen, the row before anyone is chosen), the clock alone of B, and the controls at the edges. Light and dark follow the canvas's appearance: the field and the controls change, the white text does not. No shaking on a refusal.</CasesNote>
    <GridRow>
      {FIELD_CASES.map(c => (
        <Crop key={c.label} w={284} h={120} caption={c.label}>
          <FieldBox role="none" style={{ abs: [0, 0], w: 284, h: 120 }}>
            <SecretField name={USERS[0]!.name} value={c.text} check={c.check} wait={60} isCapsLockOn={c.isCapsLockOn} onChange={() => undefined} onSubmit={() => undefined} onCancel={() => undefined} onArrow={() => undefined} />
          </FieldBox>
        </Crop>
      ))}
    </GridRow>
    <GridRow>
      <Crop w={900} h={260} caption="Tiles: signed in (Ada, Mei) and not; Ada chosen">
        <Tiles role="none" style={{ abs: [0, 24], w: 900 }}>
          {usersOf(5).map((u, i) => <UserTile key={u.id} user={u} size="large" isChosen={i === 0} testID={`case-user-${u.id}`} onPress={() => undefined} />)}
        </Tiles>
      </Crop>
      <Crop w={900} h={260} caption="Tiles before anyone is chosen (A at rest), and small (B and C)">
        <Tiles role="none" style={{ abs: [0, 16], w: 900 }}>
          {usersOf(5).map(u => <UserTile key={u.id} user={u} size="medium" isEqual testID={`case-equal-${u.id}`} onPress={() => undefined} />)}
        </Tiles>
        <Tiles role="none" style={{ abs: [0, 168], w: 900 }}>
          {usersOf(6).map((u, i) => <UserTile key={u.id} user={u} size="tiny" isChosen={i === 1} testID={`case-tiny-${u.id}`} onPress={() => undefined} />)}
        </Tiles>
      </Crop>
    </GridRow>
    <GridRow>
      <Shrunk scale={0.4} caption="B before a key: the clock alone">
        {screenOf("b", "bands", usersOf(3), true)}
      </Shrunk>
      <Shrunk scale={0.4} caption="A before anyone is chosen (Escape with the field empty)">
        {screenOf("a", "bands", usersOf(3), true)}
      </Shrunk>
      <Crop w={560} h={360} caption="The controls at the edges">
        <LockControls inset={24} isOneBar={false} />
      </Crop>
    </GridRow>
  </Grid>
), { group: GROUP, size: [1880, 1000], padding: 24, background: "sunken" });

export const LockScreenCorners = entry("Lock screen: square and rounded screen (compare)", () => (
  <GridRow>
    <Shrunk scale={0.5} caption="Square: the controls 24 pt from the edges">
      {screenOf("a", "bands", usersOf(3), false)}
    </Shrunk>
    <Shrunk scale={0.5} caption="Rounded, 22 pt: the controls 37 pt from the edges, clear of the curve">
      <ScreenMask corner="r22" w={W} h={H}>
        <LockScreen design="a" users={usersOf(3)} w={W} h={H} background="bands" color={undefined} speed={1} density="medium" isFrozen cornerRadius={22} initialChosen={0} />
      </ScreenMask>
    </Shrunk>
  </GridRow>
), { group: GROUP, size: [1504, 520], padding: 24, background: "sunken" });

/** The backgrounds alone at a stage's size, for measuring what each costs a frame
 *  (tests/bench/lock_frames.mjs). Still unless `moving` is on, so the entry rests like the others. */
export const LockBackgroundCost = entry("Lock screen backgrounds: frame cost", () => {
  const k = useKnobs({
    background: knob<LockBackgroundKind>("bands", ["bands", "dunes", "dust", "gold", "wallpaper"]),
    density: knob<BackgroundDensity>("medium", ["low", "medium", "high"]),
    size: knob<string>("1920x1080", ["1920x1080", "2560x1440", "3840x2160"]),
    glows: knob<boolean>(true),
    moving: knob<boolean>(false),
  });
  const [w, h] = k.size.split("x").map(Number) as [number, number];

  return (
    <Box style={{ w, h }}>
      <LockBackground kind={k.background} w={w} h={h} color={USERS[0]!.color} speed={1} density={k.density} isFrozen={!k.moving || isSnapshot()} isLean={!k.glows} />
    </Box>
  );
}, { group: "Lab/Lock screen", size: "1920x1080", padding: 0 });
