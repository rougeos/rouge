// The menu bar on the canvas (T430): the bar's own components over fakes of its controllers,
// on a screen of the laptop's size (1463 by 915 points: 2560 by 1600 pixels at 1.75). Under the
// bar, the wallpaper in a rounded area on black, as the Desktop prototype's black bar has it
// (T133): on the laptop that area's corners are the compositor's (T431) and the wallpaper the
// background's; here they are drawn by the entry, at 16 pt, to show the bar as it will sit.
//
// The design was settled with the owner in T430's thread on 2026-12-22 ("Ok that's good. Ship it.
// Icon size 16."): the status icons at 16 pt, the asterisk as the system menu's placeholder, the
// battery drawn to its level (the icon set's batteryLevel). Sound can be put beside the battery, as
// the owner judged the icons' scale with it: it is the canvas's only, as the bar has no sound item
// yet. It is the set's filled twin; Wi-Fi's glyph is our own drawing, shaped by the owner over
// several rounds here and now the set's (T676), and the bar's own item (T1897).
import { useEffect, useRef, useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs, runNow } from "@rouge-kit/canvas";
import { batteryLevel, volume2 } from "@rouge-kit/icons";
import { Button, Icon, Preview, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BarCenter } from "./barCenter.tsx";
import { PLAIN_BAR, type BarShape } from "./barShape.ts";
import { BatteryStatus } from "./batteryStatus.tsx";
import { Clock } from "./clock.tsx";
import { BAR_SURFACE_HEIGHT, VOLUME_STEPS, overlayBoxes, type SystemChange } from "./overlay.ts";
import { TopBar } from "./topBar.tsx";
import { useRecording, type RecordingController } from "./useRecording.ts";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { useAppMenus, type OpenAppMenu } from "./useAppMenus.ts";
import { useAppName } from "./useAppName.ts";
import { useAppNameMenu } from "./useAppNameMenu.ts";
import { useAppStatusIcons } from "./useAppStatusIcons.ts";
import { useBarCenter } from "./useBarCenter.ts";
import { useBattery, type KnownBattery } from "@rouge-kit/shell-db/battery";
import { useCenterRules } from "./useCenterRules.ts";
import { useClock } from "./useClock.ts";
import { useDesktops } from "./useDesktops.ts";
import { useFocusedApp, type FocusedApp } from "./useFocusedApp.ts";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { readAppMenuRows } from "@rouge-kit/system";
import { bluetoothFixture, fixtureHeadphones } from "@rouge-kit/shell-controls/bluetoothFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { useNowPlaying, type NowPlayingController } from "./useNowPlaying.ts";
import { useNowPlayingLevels } from "./useNowPlayingLevels.ts";
import { NowPlayingArtwork } from "./nowPlayingArtwork.tsx";
import { NowPlayingExpanded } from "./nowPlayingExpanded.tsx";
import { NowPlayingPanel } from "./nowPlayingPanel.tsx";
import { NowPlayingPosition } from "./nowPlayingPosition.tsx";
import { NowPlayingSource } from "./nowPlayingSource.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { NOW_PLAYING_COVERS, NOW_PLAYING_PANEL, nowPlayingElapsed, nowPlayingPanelBox, type NowPlaying } from "./nowPlaying.ts";
// The prototype's own item and panel, beside the bar's in the entry that compares them (T555).
import { NowPlayingIndicator as PrototypeItem } from "../../../../kit/apps/prototypes/desktop/nowPlayingIndicator.tsx";
import { NowPlayingPanel as PrototypePanel } from "../../../../kit/apps/prototypes/desktop/nowPlayingPanel.tsx";
import { NOW_PLAYING_GROW as PROTOTYPE_GROW, NOW_PLAYING_TRACKS, type NowPlayingTrack } from "../../../../kit/apps/prototypes/desktop/nowPlaying.ts";

//
// Types.
//

type Case = "tasks" | "none" | "long" | "marks" | "charging" | "full" | "low" | "noBattery";
type Wallpaper = "dark" | "light";
type Extras = "shown" | "hidden";
type Center = "rest" | "capsOn" | "capsOff" | "volume" | "volumeMuted" | "volumeFull" | "volumeSilent" | "brightness" | "keyboardLight";
type Display = "housing" | "plain";
type Visualizer = "quiet" | "middle" | "loud";
type Playing = "none" | "playing" | "paused" | "noArtist" | "long" | "stream" | "firstTrack";

interface State {
  readonly label: string;
  readonly app: FocusedApp | undefined;
  readonly battery: KnownBattery | undefined;
  /** The titles of the app's menus, and the number of the first: another in each bar of an entry, as a menu hangs from its number. */
  readonly menus?: readonly string[];
  readonly firstMenu?: number;
  readonly openMenu?: { readonly title: string; readonly state: OpenAppMenu["state"]; readonly rows?: OpenAppMenu["rows"] };
}

/** A case of the app's menus: which is open, if one is, and what is known of it. */
interface MenusCase {
  readonly label: string;
  readonly app: "Files" | "Writer";
  readonly menus: readonly string[];
  readonly open?: string;
  readonly state?: OpenAppMenu["state"];
  readonly playing?: Playing;
}

/** A way to show the menus that have no room (T2516): what stands in the bar, and what is in the last menu if it is open. */
interface RoomCase {
  readonly label: string;
  readonly menus: readonly string[];
  readonly rest?: readonly string[];
  readonly isPlayerSmall?: boolean;
}

//
// Constants.
//

const GROUP = "Desktop/Menu bar";
const SCREEN: [number, number] = [1463, 915];

/** A bar around a camera housing, and the housing's height: made up, as T606's. */
const HOUSING_H = 34;
const HOUSING_BAR: BarShape = { height: HOUSING_H, housing: 220 };
const DISPLAYS: { value: Display; label: string }[] = [
  { value: "housing", label: "With a Camera Housing" },
  { value: "plain", label: "Plain" },
];
/** The level of what plays, held still: made up, to see its place and look. */
const VISUALIZERS: Readonly<Record<Visualizer, readonly number[]>> = {
  quiet: [0.1, 0.3, 0.2, 0.1],
  middle: [0.35, 0.8, 0.55, 0.25],
  loud: [0.75, 1, 0.65, 0.9],
};
const VISUALIZER_OPTIONS: { value: Visualizer; label: string }[] = [
  { value: "quiet", label: "Quiet" },
  { value: "middle", label: "Middle" },
  { value: "loud", label: "Loud" },
];
const OUTLINES = [
  { value: "on", label: "Outlined" },
  { value: "off", label: "As It Is Seen" },
];

/** Thursday, January 15, 2026, 4:40 PM in UTC: the prototype's fixed clock. */
const NOW = runNow(Date.UTC(2026, 0, 15, 16, 40)).getTime();

const TASKS: FocusedApp = { appId: "com.rougeos.Tasks", title: "Tasks" };
/** The apps installed here; any other id shows as itself. */
const INSTALLED = new Map([[TASKS.appId, "Tasks"], ["org.example.Files", "Files"], ["org.example.Writer", "Writer"]]);

/** What Files has in its File menu, as the reader of the menus tells it, and some more kinds of rows. */
const MENU_ROWS = readAppMenuRows([
  { id: 11, title: "New Window", shortcut: ["Super", "N"] },
  { id: 12, title: "New Folder", shortcut: ["Shift", "Super", "N"] },
  { id: 13, title: "Rename", shortcut: ["Enter"], isDisabled: true },
  { id: 14, isSeparator: true },
  { id: 15, title: "Show Hidden Files", mark: "checkmark", isMarked: true },
  { id: 16, title: "Open Recent", isMenu: true, items: [{ id: 17, title: "Harbor Plans" }, { id: 18, title: "Letters" }] },
  { id: 19, isSeparator: true },
  { id: 20, title: "Close Window", shortcut: ["Super", "W"] },
]);
const WRITER_MENUS = ["File", "Edit", "View", "Insert", "Format", "Styles", "Table", "Form", "Tools", "Window", "Help"];
const MENUS_CASES: readonly MenusCase[] = [
  { label: "Files: its one menu", app: "Files", menus: ["File"] },
  { label: "Its menu open", app: "Files", menus: ["File"], open: "File", state: "ready" },
  { label: "An app with many", app: "Writer", menus: WRITER_MENUS, open: "Insert", state: "ready" },
  { label: "Many, and something plays", app: "Writer", menus: WRITER_MENUS, playing: "playing" },
  { label: "An app that takes longer than a person takes for at once", app: "Writer", menus: WRITER_MENUS.slice(0, 4), open: "File", state: "late" },
  { label: "An app that does not answer", app: "Writer", menus: WRITER_MENUS.slice(0, 4), open: "File", state: "silent" },
];

/** The menu for those that have no room, after the last one that has. */
const MORE = "»";
/** What plays without its title: its picture and its level, as around a camera housing, with no housing between them. */
const SMALL_PLAYER: BarShape = { height: PLAIN_BAR.height, housing: 0 };
const ROOM_CASES: readonly RoomCase[] = [
  { label: "Now: the last ones are under what plays", menus: WRITER_MENUS },
  { label: "A: those without room are in one last menu", menus: [...WRITER_MENUS.slice(0, 8), MORE] },
  { label: "A, that menu open", menus: [...WRITER_MENUS.slice(0, 8), MORE], rest: WRITER_MENUS.slice(8) },
  { label: "B: what plays gives up its title first, and the last menu comes only where that is not enough", menus: WRITER_MENUS, isPlayerSmall: true },
];

const charge = (percentage: number, state: KnownBattery["state"]): KnownBattery => ({ percentage, state, timeToEmpty: undefined, timeToFull: undefined });

// Each case's focused app and battery. Made up: no real window or machine.
const CASES: Readonly<Record<Case, State>> = {
  tasks: { label: "Tasks focused", app: TASKS, battery: charge(82, "discharging") },
  none: { label: "No focused app", app: undefined, battery: charge(82, "discharging") },
  long: {
    label: "A long app name",
    app: { appId: "org.example.ReallyQuiteLongApplicationNameThatKeepsGoingOnAndOnForTheSakeOfIt", title: "Untitled" },
    battery: charge(64, "discharging"),
  },
  marks: {
    label: "An app id of stacked marks",
    // A window may set any app id: one letter under a pile of combining marks above and below,
    // which the name's box must clip (T431's review).
    app: { appId: "Z" + "\u0300\u0301\u0302\u0303\u0304\u0306\u0307\u0308\u030a\u030b\u0316\u0317\u0318\u0319\u031c\u031d\u031e\u031f".repeat(6), title: "" },
    battery: charge(64, "discharging"),
  },
  charging: { label: "Charging", app: TASKS, battery: charge(46, "charging") },
  full: { label: "Full, on power", app: TASKS, battery: charge(100, "full") },
  low: { label: "Low battery", app: TASKS, battery: charge(8, "discharging") },
  noBattery: { label: "No battery", app: TASKS, battery: undefined },
};

/** The battery's levels shown side by side, each charging and not. */
const LEVELS: readonly number[] = [0, 5, 20, 50, 100];

const CASE_ORDER: readonly Case[] = ["tasks", "none", "long", "charging", "full", "low", "noBattery"];

/** Every case: the laptop's entry's, and the ones only a review needs to see. */
const EVERY_CASE: readonly Case[] = ["tasks", "none", "long", "marks", "charging", "full", "low", "noBattery"];

/** What the middle of the bar holds: nothing, or the overlay of a change: Caps Lock turned on or
 *  off, or the volume at 9 of its 16 steps, the same muted (its level kept, faint), full, and
 *  silent, the display's brightness at 12 of 16 or the keyboard's light at 6. Made up: no real
 *  output and no real light. */
const CENTER_ORDER: readonly Center[] = ["rest", "capsOn", "capsOff", "volume", "volumeMuted", "volumeFull", "volumeSilent", "brightness", "keyboardLight"];
const CENTER_LABELS: Readonly<Record<Center, string>> = {
  rest: "Nothing",
  capsOn: "Caps Lock on",
  capsOff: "Caps Lock off",
  volume: "Volume 56%",
  volumeMuted: "Muted",
  volumeFull: "Full",
  volumeSilent: "Silent",
  brightness: "Brightness 75%",
  keyboardLight: "Keyboard light 38%",
};
const CENTER_CHANGES: Readonly<Record<Exclude<Center, "rest">, SystemChange>> = {
  capsOn: { kind: "capsLock", isOn: true },
  capsOff: { kind: "capsLock", isOn: false },
  volume: { kind: "volume", level: 9 / VOLUME_STEPS, isMuted: false },
  volumeMuted: { kind: "volume", level: 9 / VOLUME_STEPS, isMuted: true },
  volumeFull: { kind: "volume", level: 1, isMuted: false },
  volumeSilent: { kind: "volume", level: 0, isMuted: false },
  brightness: { kind: "brightness", level: 0.75 },
  keyboardLight: { kind: "keyboard", level: 0.375 },
};

/** The prototype's first track, as the system would give it (the compare's), and the cases of what
 *  plays. Made up: no real artist, album or player. Still (rate 0), so that a picture is steady. */
const TRACK: NowPlayingTrack = NOW_PLAYING_TRACKS[0];
const AT = 72;
const PLAYING: NowPlaying = {
  title: TRACK.title,
  artist: TRACK.artist,
  source: TRACK.app,
  isPlaying: true,
  canPlay: true,
  canPause: true,
  canGoNext: true,
  canGoPrevious: true,
  canSeek: true,
  track: 0,
  length: TRACK.length,
  position: { seconds: AT, at: 0, rate: 0 },
};
const PLAYINGS: Readonly<Record<Playing, NowPlaying | undefined>> = {
  none: undefined,
  playing: PLAYING,
  paused: { ...PLAYING, isPlaying: false },
  noArtist: { ...PLAYING, title: "Morning Field Recording", artist: undefined },
  long: {
    ...PLAYING,
    title: "An Unreasonably Long Song About Trains, Rivers and the Towns Between Them (Live at the Harbor Hall)",
    artist: "Ensemble Nord and the Quiet Orchestra",
  },
  stream: { ...PLAYING, title: "Harbor Radio", artist: "Evening Tide", canSeek: false, length: undefined, position: undefined },
  firstTrack: { ...PLAYING, canGoPrevious: false },
};
const PLAYING_ORDER: readonly Playing[] = ["none", "playing", "paused", "noArtist", "long", "stream", "firstTrack"];
const PLAYING_LABELS: Readonly<Record<Playing, string>> = {
  none: "Nothing",
  playing: "Playing",
  paused: "Paused",
  noArtist: "No artist",
  long: "A long title",
  stream: "A stream (no length)",
  firstTrack: "First track (no previous)",
};

/** The fakes that make a case: the clock fixed in UTC, the app and the battery as the case says,
 *  what plays, the desktops, and the middle of the bar at rest or showing a change. */
const QUIET: RecordingController = { state: "quiet", recorders: [], spoken: undefined };

const RECORDINGS: readonly (readonly [label: string, recording: RecordingController])[] = [
  ["An app records", { state: "recording", recorders: [{ key: TASKS.appId, label: "Tasks", app: { file: undefined }, open: () => undefined }], spoken: undefined }],
  ["Not known", { state: "notKnown", recorders: [], spoken: undefined }],
];

const fakesOf = (state: State, center: Center, player: NowPlayingController, desktops = 1, inSight = 1, levels: readonly number[] = VISUALIZERS.middle, recording: RecordingController = QUIET): readonly Fake[] => [
  fake(useDesktops, () => ({ row: { all: Array.from({ length: desktops }, (_, i) => i + 1), inSight }, go: () => undefined })),
  fake(useFocusedApp, () => ({ app: state.app })),
  fake(useAppMenus, () => ({
    id: "canvas",
    titles: readAppMenuRows((state.menus ?? []).map((title, i) => ({ id: (state.firstMenu ?? 1) + i, title, isMenu: true }))),
    open: state.openMenu && { title: (state.firstMenu ?? 1) + (state.menus ?? []).indexOf(state.openMenu.title), state: state.openMenu.state, rows: state.openMenu.rows ?? MENU_ROWS },
    onOpenChange: () => undefined,
    choose: () => undefined,
  })),
  fake(useAppName, (appId) => ({ name: appId && (INSTALLED.get(appId) ?? appId) })),
  fake(useAppNameMenu, () => ({ window: 1, canQuit: true, onHide: () => undefined, onHideOthers: () => undefined, onShowAll: () => undefined, onQuit: () => undefined })),
  fake(useClock, () => ({ now: NOW, offset: 0 })),
  fake(useBattery, () => ({ battery: state.battery })),
  fake(useWifi, () => ({
    shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" }, isOn: true, rows: [], isBusy: false,
    failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined,
  })),
  fake(useAppStatusIcons, () => ({ icons: [] })),
  fake(useRecording, () => recording),
  fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones])),
  fake(useSound, () => soundFixture()),
  fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
  fake(useHasNewNotices, () => false),
  fake(useBarCenter, () =>
    center === "rest"
      ? { change: undefined, isOverlayShown: false, isPanelBlocked: false, replacement: undefined }
      : { change: CENTER_CHANGES[center], isOverlayShown: true, isPanelBlocked: true, replacement: undefined },
  ),
  fake(useNowPlaying, () => player),
  fake(useNowPlayingLevels, (isPlaying) => (isPlaying ? levels : [0, 0, 0, 0])),
];

//
// Props.
//

interface ScreenProps {
  readonly state: State;
  readonly wallpaper: Wallpaper;
  /** The screen's height, in points: the whole screen, or a strip of its top. */
  readonly height: number;
  /** Puts sound beside the battery, to judge the scale (the canvas's only). */
  readonly hasExtras: boolean;
  /** What the middle of the bar holds. */
  readonly center: Center;
  /** What plays. */
  readonly playing: Playing;
  /** How many desktops there are, one if not said, and the one shown, from 1. */
  readonly desktops?: number;
  readonly inSight?: number;
  /** Who uses the microphone; nobody if not said. */
  readonly recording?: RecordingController;
  /** What plays has its picture and its level alone. */
  readonly isPlayerSmall?: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const ScreenBox = tiwi.view`
  relative
  flex
  flex-col
  w-[1463px]
  overflow-hidden
  bg-black
`;

// The wallpaper in its rounded area under the bar, its corners at 16 pt with continuous curvature:
// always the screen's height less the bar's, so that a strip of the screen's top shows the area's
// top corners only.
const Area = tiwi.view`
  shrink-0
  h-[887px]
  rounded-[16px]
  corner-continuous
  overflow-hidden

  ${{
    wallpaper: {
      dark: `
        bg-linear-to-br
        from-[#3d4a5c]
        via-[#5b4a6b]
        to-[#8a6a52]
      `,
      light: `
        bg-linear-to-br
        from-[#dce6f0]
        via-[#ece3ef]
        to-[#f4e6d6]
      `,
    },
  }}
`;

const Levels = tiwi.view`
  flex
  flex-row
  gap-2
`;

// One battery on the bar's black, in its ink.
const Cell = tiwi.view`
  flex
  flex-col
  items-center
  justify-center
  gap-1
  w-[64px]
  h-[48px]
  bg-black
  text-white/90
`;

// The bar on a narrow screen: its two ends are what is looked at.
const ShortBar = tiwi.view`
  relative
  flex
  flex-col
  w-[480px]
  h-7
  bg-black
`;

const StateLabel = tiwi.text`
  w-[180px]
  text-xs
  text-secondary
`;

const Large = tiwi.view`
  flex
  flex-col
  items-center
  w-[126px]
  py-2
  bg-black
  text-white/90
`;

// The clock where the bar has it: 12 pt after the battery, 16 pt from the screen's end.
const ClockCell = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  gap-3
  w-[220px]
  h-7
  pe-4
  bg-black
  text-white/90
`;

const CellLabel = tiwi.text`
  text-[10px]
  text-white/60
`;

// A panel as it rests under the bar: the black shape with its 22 pt continuous corners.
const PanelBox = tiwi.view`
  flex
  items-center
  justify-center
  w-[320px]
  h-[90px]
  overflow-hidden
  bg-black
  rounded-[22px]
  corner-continuous
  corner-smoothing-bar-pill
`;

const Panels = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-4
  p-4
  bg-black
`;

const PanelCell = tiwi.view`
  flex
  flex-col
  gap-2
`;

// The twelve gradients at the panel's size, then at the bar's.
const Covers = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-center
  gap-2
  w-[280px]
`;

const PanelLabel = tiwi.text`
  text-[10px]
  text-white/60
`;

// The prototype's item, in a strip of the bar's black as wide as the screen.
const BarStrip = tiwi.view`
  relative
  w-[1463px]
  h-[28px]
  bg-black
`;

// A strip of the screen's middle, as wide as shows the panel, the bar over the dark wallpaper.
const Strip = tiwi.view`
  relative
  w-[420px]
  h-[140px]
  overflow-hidden
  bg-black
`;

// The camera housing covers whatever passes under it, as a real one does.
const HousingPlace = tiwi.view`
  absolute
  top-0
  inset-x-0
  flex
  flex-row
  justify-center
`;

const Housing = tiwi.view`
  bg-black
  rounded-b-[10px]
  corner-continuous

  ${{
    outlined: `
      border-x
      border-b
      border-white/30
    `,
  }}
`;

const Controls = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-center
  gap-4
`;

const Control = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[1463px]
`;

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { state, wallpaper, height, hasExtras, center, playing, desktops, inSight, recording, isPlayerSmall } = props;
  // The player's buttons work on the fake: next and previous go through the prototype's songs,
  // from the case's own.
  const [step, setStep] = useState(0);
  const [isToggled, setToggled] = useState(false);
  const [place, setPlace] = useState(AT);
  useEffect(() => {
    setStep(0);
    setToggled(false);
    setPlace(AT);
  }, [playing]);
  const first = PLAYINGS[playing];
  const song = NOW_PLAYING_TRACKS[Math.abs(step) % NOW_PLAYING_TRACKS.length] ?? TRACK;
  const player: NowPlayingController = {
    nowPlaying: first && {
      ...first,
      ...(step === 0 ? {} : { track: step, title: song.title, artist: song.artist }),
      isPlaying: first.isPlaying !== isToggled,
      position: first.position && { seconds: place, at: 0, rate: 0 },
    },
    onPlayPause: () => setToggled(!isToggled),
    onNext: () => setStep(step + 1),
    onPrevious: () => setStep(step - 1),
    onSeek: setPlace,
  };
  const extras = hasExtras ? (
    <>
      <Icon icon={volume2} isFilled label="Sound" />
    </>
  ) : undefined;

  return (
    <ScreenBox role="none" style={{ h: height }}>
      <Fakes fakes={fakesOf(state, center, player, desktops, inSight, undefined, recording)}>
        <TopBar shape={PLAIN_BAR} status={extras} openAppMenu={state.openMenu?.title} />
        <Area role="none" $wallpaper={wallpaper} />
        <BarCenter shape={isPlayerSmall ? SMALL_PLAYER : PLAIN_BAR} />
      </Fakes>
    </ScreenBox>
  );
};

//
// Entries.
//

export const OnTheLaptop = entry("Menu bar: on the laptop's screen", () => {
  const k = useKnobs({
    state: knob<Case>("tasks", CASE_ORDER),
    wallpaper: knob<Wallpaper>("dark", ["dark", "light"]),
    extras: knob<Extras>("hidden", ["hidden", "shown"]),
    center: knob<Center>("rest", CENTER_ORDER),
    playing: knob<Playing>("none", PLAYING_ORDER),
  });
  return (
    <Page>
      <Screen
        state={CASES[k.state]}
        wallpaper={k.wallpaper}
        height={SCREEN[1]}
        hasExtras={k.extras === "shown"}
        center={k.center}
        playing={k.playing}
      />
      <Controls>
        <Control>
          <Label>Case</Label>
          <SegmentedControl
            label="Case"
            options={CASE_ORDER.map((c) => ({ value: c, label: CASES[c].label }))}
            value={k.state}
            size="small"
            testID="menu-bar-case"
            onChange={(v) => setKnobs({ state: v })}
          />
        </Control>
        <Control>
          <Label>Wallpaper</Label>
          <SegmentedControl
            label="Wallpaper"
            options={[{ value: "dark", label: "Dark" }, { value: "light", label: "Light" }]}
            value={k.wallpaper}
            size="small"
            testID="menu-bar-wallpaper"
            onChange={(v) => setKnobs({ wallpaper: v })}
          />
        </Control>
      </Controls>
      <Controls>
        <Control>
          <Label>Sound</Label>
          <SegmentedControl
            label="Sound"
            options={[{ value: "hidden", label: "Hidden" }, { value: "shown", label: "Shown" }]}
            value={k.extras}
            size="small"
            testID="menu-bar-extras"
            onChange={(v) => setKnobs({ extras: v })}
          />
        </Control>
        <Control>
          <Label>Middle</Label>
          <SegmentedControl
            label="Middle"
            options={CENTER_ORDER.map((c) => ({ value: c, label: CENTER_LABELS[c] }))}
            value={k.center}
            size="small"
            testID="menu-bar-center"
            onChange={(v) => setKnobs({ center: v })}
          />
        </Control>
        <Control>
          <Label>Now playing</Label>
          <SegmentedControl
            label="Now playing"
            options={PLAYING_ORDER.map((c) => ({ value: c, label: PLAYING_LABELS[c] }))}
            value={k.playing}
            size="small"
            testID="menu-bar-playing"
            onChange={(v) => setKnobs({ playing: v })}
          />
        </Control>
      </Controls>
      <Note>
        The early menu bar: the system menu's mark and the focused app's name at its start, Wi-Fi, the battery and the clock at its end, on the black band of the Desktop prototype. Sound is here only to judge the icons' scale: the bar has no such item yet. The system menu opens nothing yet, and the app's menus come later, in the room left for them. The corners under the bar are drawn here as the compositor will draw them on the laptop. The middle shows the overlay of a system change, as settled in the Desktop prototype: Caps Lock, which the compositor's feed tells the bar, and the volume, read from the sound output and set by the volume keys, and the brightness of the display and of the keyboard's light, as the power service answers their keys; it grows out of the bar at a change (a change from the canvas's switch shows it at rest).
      </Note>
    </Page>
  );
}, { group: GROUP, size: [SCREEN[0] + 48, SCREEN[1] + 180], padding: 24, background: "sunken" });

export const States = entry("Menu bar: every case", () => (
  <Page>
    {EVERY_CASE.flatMap((c) => [
      <Label key={`${c}-label`}>{CASES[c].label}</Label>,
      <Screen key={`${c}-dark`} state={CASES[c]} wallpaper="dark" height={64} hasExtras={false} center="rest" playing="none" />,
      <Screen key={`${c}-light`} state={CASES[c]} wallpaper="light" height={64} hasExtras={false} center="rest" playing="none" />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, EVERY_CASE.length * (18 + 2 * 64 + 3 * 12) + 48], padding: 24, background: "sunken" });

export const AppMenus = entry("Menu bar: the app's menus", () => (
  <Page>
    {MENUS_CASES.map(({ label, app, menus, open, state = "ready", playing = "none" }, i) => (
      <Preview key={label}>
        <Label>{label}</Label>
        <Screen
          state={{ label, app: { appId: `org.example.${app}`, title: "" }, battery: CASES.tasks.battery, menus, firstMenu: 100 * i + 1, openMenu: open === undefined ? undefined : { title: open, state } }}
          wallpaper="dark"
          height={open === undefined ? 64 : state === "ready" ? 216 : 100}
          hasExtras={false}
          center="rest"
          playing={playing}
        />
      </Preview>
    ))}
    <Note>
      The menus of the app in front, after its name, as the Desktop prototype's black bar has them. An app with no menus has its name alone. The last titles have no place yet where something plays.
    </Note>
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 1080], padding: 24, background: "sunken" });

export const MoreMenusThanFit = entry("Menu bar: more menus than fit", () => (
  <Page>
    {ROOM_CASES.map(({ label, menus, rest, isPlayerSmall }, i) => (
      <Preview key={label}>
        <Label>{label}</Label>
        <Screen
          state={{
            label,
            app: { appId: "org.example.Writer", title: "" },
            battery: CASES.tasks.battery,
            menus,
            firstMenu: 100 * i + 1,
            openMenu: rest && {
              title: MORE,
              state: "ready",
              rows: readAppMenuRows(rest.map((title, k) => ({ id: 100 * i + 50 + k, title, isMenu: true, items: [{ id: 100 * i + 80 + k, title: `In ${title}` }] }))),
            },
          }}
          wallpaper="dark"
          height={rest ? 140 : 64}
          hasExtras={false}
          center="rest"
          playing="playing"
          isPlayerSmall={isPlayerSmall}
        />
      </Preview>
    ))}
    <Note>
      An app may have more menus than there is room for before what plays, or before the status on a small display. The menus in the last one open to its side, and hold what they hold in the bar.
    </Note>
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 560], padding: 24, background: "sunken" });

/** The menu under the app's name, open. An entry each: in one, the menus of all screens would hang from one title. */
const nameMenu = (label: string, appId: string, name: string, menus: readonly string[]) =>
  entry(`Menu bar: the menu under the app's name, ${label}`, () => (
    <Page>
      {/* (In a `Preview`, an open menu leaves the rest of the canvas to be read and pressed.) */}
      <Preview>
        <Screen
          state={{ label, app: { appId, title: "" }, battery: CASES.tasks.battery, menus, openMenu: { title: name, state: "ready" } }}
          wallpaper="dark"
          height={180}
          hasExtras={false}
          center="rest"
          playing="none"
        />
      </Preview>
    </Page>
  ), { group: GROUP, size: [SCREEN[0] + 48, 228], padding: 24, background: "sunken" });

const LONG_NAME = "org.example.ReallyQuiteLongApplicationNameThatKeepsGoingOnAndOnForTheSakeOfIt";

export const NameMenuAlone = nameMenu("an app without menus", "org.example.Writer", "Writer", []);
export const NameMenuBeside = nameMenu("an app with menus", "org.example.Files", "Files", ["File"]);
export const NameMenuLong = nameMenu("a long name", LONG_NAME, LONG_NAME, WRITER_MENUS);

/** One desktop, which shows nothing; then the first, a middle one and the last of several. */
const ROWS: readonly (readonly [desktops: number, inSight: number])[] = [[1, 1], [2, 1], [3, 2], [8, 8]];

export const SeveralDesktops = entry("Menu bar: several desktops", () => (
  <Page>
    {ROWS.flatMap(([desktops, inSight]) => [
      <Label key={`${desktops}-label`}>{`Desktop ${inSight} of ${desktops}`}</Label>,
      <Screen key={`${desktops}-screen`} state={CASES.tasks} wallpaper="dark" height={64} hasExtras={false} center="rest" desktops={desktops} inSight={inSight} playing="none" />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, ROWS.length * (18 + 64 + 2 * 12) + 48], padding: 24, background: "sunken" });

export const Recording = entry("Menu bar: microphone in use", () => (
  <Page>
    {RECORDINGS.flatMap(([label, recording]) => [
      <Label key={`${label}-label`}>{label}</Label>,
      <Screen key={`${label}-dark`} state={CASES.tasks} wallpaper="dark" height={64} hasExtras={false} center="rest" playing="none" recording={recording} />,
      <Screen key={`${label}-light`} state={CASES.tasks} wallpaper="light" height={64} hasExtras={false} center="rest" playing="none" recording={recording} />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, RECORDINGS.length * (18 + 2 * 64 + 3 * 12) + 48], padding: 24, background: "sunken" });

export const CapsLock = entry("Menu bar: Caps Lock overlay", () => (
  <Page>
    {(["capsOn", "capsOff"] as const).flatMap((center) => [
      <Label key={`${center}-label`}>{CENTER_LABELS[center]}</Label>,
      <Screen key={`${center}-dark`} state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} playing="none" />,
      <Screen key={`${center}-light`} state={CASES.tasks} wallpaper="light" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} playing="none" />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 2 * (18 + 2 * BAR_SURFACE_HEIGHT + 3 * 12) + 48], padding: 24, background: "sunken" });

/** The volume's states, each over the dark and the light wallpaper. */
const VOLUME_ORDER = ["volume", "volumeMuted", "volumeFull", "volumeSilent"] as const;

export const Volume = entry("Menu bar: volume overlay", () => (
  <Page>
    {VOLUME_ORDER.flatMap((center) => [
      <Label key={`${center}-label`}>{CENTER_LABELS[center]}</Label>,
      <Screen key={`${center}-dark`} state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} playing="none" />,
      <Screen key={`${center}-light`} state={CASES.tasks} wallpaper="light" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} playing="none" />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, VOLUME_ORDER.length * (18 + 2 * BAR_SURFACE_HEIGHT + 3 * 12) + 48], padding: 24, background: "sunken" });

export const Lights = entry("Menu bar: brightness and keyboard light overlays", () => (
  <Page>
    {(["brightness", "keyboardLight"] as const).flatMap((center) => [
      <Label key={`${center}-label`}>{CENTER_LABELS[center]}</Label>,
      <Screen key={`${center}-dark`} state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} playing="none" />,
      <Screen key={`${center}-light`} state={CASES.tasks} wallpaper="light" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} playing="none" />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 2 * (18 + 2 * BAR_SURFACE_HEIGHT + 3 * 12) + 48], padding: 24, background: "sunken" });

export const BatteryLevels = entry("Menu bar: battery levels", () => (
  <Page>
    <Levels>
      {LEVELS.flatMap((level) => [false, true].map((isCharging) => (
        <Cell key={`${level}-${isCharging}`}>
          <Fakes fakes={[fake(useBattery, () => ({ battery: charge(level, isCharging ? "charging" : "discharging") }))]}>
            <BatteryStatus />
          </Fakes>
          <CellLabel>{`${level}%${isCharging ? " +" : ""}`}</CellLabel>
        </Cell>
      )))}
    </Levels>
  </Page>
), { group: GROUP, size: [10 * 64 + 9 * 8 + 48, 48 + 48], padding: 24, background: "sunken" });

/** The battery's three states of power (T2846), by level. */
const PLUG_LEVELS: readonly number[] = [5, 20, 57, 80, 100];
const PLUG_STATES: readonly (readonly [label: string, state: KnownBattery["state"]])[] = [
  ["On battery", "discharging"],
  ["Charging", "charging"],
  ["On power, not charging or full", "notCharging"],
];
/** The player that plays nothing. */
const SILENT: NowPlayingController = {
  nowPlaying: undefined, onPlayPause: () => undefined, onNext: () => undefined, onPrevious: () => undefined, onSeek: () => undefined,
};

export const BatteryPluggedIn = entry("Battery: plugged in", () => {
  const k = useKnobs({ "Plugged In": false });
  const bars = [
    ["Try the Plugged In switch", charge(57, k["Plugged In"] ? "charging" : "discharging")],
    ...PLUG_STATES.map(([label, state]) => [label, charge(state === "notCharging" ? 80 : 57, state)] as const),
  ] as const;
  return (
    <Page>
      {bars.map(([label, battery]) => (
        <Control key={label}>
          <StateLabel>{label}</StateLabel>
          <ShortBar role="none">
            <Fakes fakes={fakesOf({ label, app: TASKS, battery }, "rest", SILENT)}>
              <TopBar shape={PLAIN_BAR} />
            </Fakes>
          </ShortBar>
        </Control>
      ))}
      <Label>At its size, at 5, 20, 57, 80 and 100%</Label>
      {PLUG_STATES.map(([label, state]) => (
        <Control key={label}>
          <StateLabel>{label}</StateLabel>
          {PLUG_LEVELS.map((level) => (
            <Cell key={level}>
              <Fakes fakes={[fake(useBattery, () => ({ battery: charge(level, state) }))]}>
                <BatteryStatus />
              </Fakes>
              <CellLabel>{`${level}%`}</CellLabel>
            </Cell>
          ))}
        </Control>
      ))}
      <Control>
        <StateLabel>Or: the plug alone, no level</StateLabel>
        {PLUG_LEVELS.map((level) => (
          <Cell key={level}>
            <Icon icon={batteryLevel(0, false, 1.75, true)} size={16} />
            <CellLabel>{`${level}%`}</CellLabel>
          </Cell>
        ))}
      </Control>
      <Label>Enlarged, at 57%</Label>
      <Control>
        {([["On battery", false, false], ["Charging", true, false], ["On power: the plug", false, true], ["Or: the plug alone", false, true], ["Or: the bolt for both", true, false]] as const).map(([label, isCharging, isPluggedIn]) => (
          <Large key={label}>
            <Icon icon={batteryLevel(label === "Or: the plug alone" ? 0 : 57, isCharging, 1.75, isPluggedIn)} size={96} />
            <CellLabel>{label}</CellLabel>
          </Large>
        ))}
      </Control>
    </Page>
  );
}, { group: GROUP, size: [720, 660], padding: 24, background: "sunken" });

/** The now-playing item in the bar, each case on the dark and the light wallpaper. */
const ITEM_ORDER: readonly Playing[] = ["playing", "paused", "noArtist", "long", "stream"];

export const NowPlayingInTheBar = entry("Menu bar: now playing", () => (
  <Page>
    {ITEM_ORDER.flatMap((playing) => [
      <Label key={`${playing}-label`}>{PLAYING_LABELS[playing]}</Label>,
      <Screen key={`${playing}-dark`} state={CASES.tasks} wallpaper="dark" height={64} hasExtras={false} center="rest" playing={playing} />,
      <Screen key={`${playing}-light`} state={CASES.tasks} wallpaper="light" height={64} hasExtras={false} center="rest" playing={playing} />,
    ])}
    <Label>Playing, with the volume's pill (the item stays)</Label>
    <Screen state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center="volume" playing="playing" />
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, ITEM_ORDER.length * (18 + 2 * 64 + 3 * 12) + 18 + BAR_SURFACE_HEIGHT + 2 * 12 + 48], padding: 24, background: "sunken" });

/** The panel's lower row for a case: the position where it is known, the player's name where not. */
const footerOf = (n: NowPlaying) =>
  n.length !== undefined && n.position !== undefined ? <NowPlayingPosition nowPlaying={n} testID="panel-position" onSeek={() => {}} onHoldChange={() => {}} /> : <NowPlayingSource source={n.source} />;

/** The panel's cases, as it rests under the bar. */
const PANEL_ORDER: readonly Playing[] = ["playing", "paused", "noArtist", "long", "stream", "firstTrack"];

export const NowPlayingPanels = entry("Menu bar: now playing panel", () => (
  <Panels>
    {PANEL_ORDER.map((playing) => {
      const n = PLAYINGS[playing] ?? PLAYING;
      return (
        <PanelCell key={playing}>
          <PanelLabel>{PLAYING_LABELS[playing]}</PanelLabel>
          <PanelBox>
            <NowPlayingPanel nowPlaying={n} footer={footerOf(n)} testID={`panel-${playing}`} onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
          </PanelBox>
        </PanelCell>
      );
    })}
    <PanelCell>
      <PanelLabel>The gradients a song can have, by a hash of its title and artist</PanelLabel>
      <Covers>
        {NOW_PLAYING_COVERS.map((cover) => <NowPlayingArtwork key={cover} cover={cover} size={40} />)}
        {NOW_PLAYING_COVERS.map((cover) => <NowPlayingArtwork key={`${cover}-small`} cover={cover} size={16} />)}
      </Covers>
    </PanelCell>
  </Panels>
), { group: GROUP, size: [3 * 320 + 4 * 16, 3 * (90 + 8 + 12) + 22 + 4 * 16], padding: 0, background: "sunken" });

/** What the owner tries (T555): the bar's own rules and components over a player and a volume made up
 *  here. The changes come a moment after the press, so that the pointer can be over the bar or the
 *  panel by then. */
export const NowPlayingToTry = entry("Menu bar: try now playing", () => {
  const k = useKnobs({
    display: knob<Display>("housing", ["housing", "plain"]),
    outline: knob<string>("on", ["on", "off"]),
    visualizer: knob<Visualizer>("middle", ["quiet", "middle", "loud"]),
  });
  const shape = k.display === "housing" ? HOUSING_BAR : PLAIN_BAR;
  const [song, setSong] = useState(0);
  const [isPlaying, setPlaying] = useState(true);
  const [position, setPosition] = useState(() => ({ seconds: AT, at: performance.now(), rate: 1 }));
  const level = useRef(9);
  const isCapsOn = useRef(false);
  const listeners = useRef(new Set<(change: SystemChange) => void>()).current;
  const track = NOW_PLAYING_TRACKS[song % NOW_PLAYING_TRACKS.length] ?? TRACK;
  const nowPlaying: NowPlaying = { ...PLAYING, track: song, title: track.title, artist: track.artist, length: track.length, isPlaying, position };
  const moveTo = (seconds: number, isMoving: boolean) => setPosition({ seconds, at: performance.now(), rate: isMoving ? 1 : 0 });
  const go = (by: number) => {
    setSong((song + by + NOW_PLAYING_TRACKS.length) % NOW_PLAYING_TRACKS.length);
    moveTo(0, isPlaying);
  };

  const latestGo = useRef(go);
  latestGo.current = go;

  const tell = (change: SystemChange) => listeners.forEach(l => l(change));
  const volume = (steps: number) => {
    level.current = Math.min(VOLUME_STEPS, Math.max(0, level.current + steps));
    tell({ kind: "volume", level: level.current / VOLUME_STEPS, isMuted: false });
  };
  const later = (act: () => void, ms = 0) => void setTimeout(act, 2000 + ms);

  const fakes = [
    ...fakesOf(CASES.tasks, "rest", {
      nowPlaying,
      onPlayPause: () => {
        moveTo(nowPlayingElapsed(nowPlaying, performance.now()) ?? 0, !isPlaying);
        setPlaying(!isPlaying);
      },
      onNext: () => go(1),
      onPrevious: () => go(-1),
      onSeek: seconds => moveTo(seconds, isPlaying),
    }, 1, 1, VISUALIZERS[k.visualizer]),
    // The rules are the bar's own; only what tells them is made up.
    fake(useBarCenter, (hasNowPlaying, isPanelWanted) => {
      const { show, ...center } = useCenterRules(hasNowPlaying, isPanelWanted);
      const latest = useRef(show);
      latest.current = show;
      useEffect(() => {
        const hear = (change: SystemChange) => latest.current(change);
        listeners.add(hear);
        return () => void listeners.delete(hear);
      }, []);
      return center;
    }),
  ];

  return (
    <Page>
      <ScreenBox role="none" style={{ h: 420 }}>
        <Fakes fakes={fakes}>
          <TopBar shape={shape} />
          <Area role="none" $wallpaper="dark" />
          <BarCenter shape={shape} />
        </Fakes>
        {shape.housing === undefined ? null : (
          <HousingPlace role="none">
            <Housing role="none" $outlined={k.outline === "on"} style={{ w: shape.housing, h: HOUSING_H }} />
          </HousingPlace>
        )}
      </ScreenBox>
      <Controls>
        <Control>
          <Label>Bar</Label>
          <SegmentedControl label="Bar" options={DISPLAYS} value={k.display} size="small" testID="try-display" onChange={display => setKnobs({ display })} />
        </Control>
        <Control>
          <Label>Visualizer</Label>
          <SegmentedControl label="Visualizer" options={VISUALIZER_OPTIONS} value={k.visualizer} size="small" testID="try-visualizer" onChange={visualizer => setKnobs({ visualizer })} />
        </Control>
        {k.display === "housing" ? (
          <Control>
            <Label>Housing</Label>
            <SegmentedControl label="Housing" options={OUTLINES} value={k.outline} size="small" testID="try-outline" onChange={outline => setKnobs({ outline })} />
          </Control>
        ) : null}
      </Controls>
      <Controls>
        <Label>In 2 seconds, so that the pointer can be over the bar by then:</Label>
        <Button size="small" testID="try-volume" onPress={() => later(() => volume(1))}>Volume up</Button>
        <Button
          size="small"
          testID="try-volume-held"
          onPress={() => Array.from({ length: 8 }, (_, i) => later(() => volume(i === 0 && level.current > 8 ? 1 - level.current : 1), i * 60))}
        >
          Volume up, held
        </Button>
        <Button
          size="small"
          testID="try-caps"
          onPress={() => later(() => {
            isCapsOn.current = !isCapsOn.current;
            tell({ kind: "capsLock", isOn: isCapsOn.current });
          })}
        >
          Caps Lock
        </Button>
        <Button
          size="small"
          testID="try-volume-caps"
          onPress={() => {
            later(() => volume(-1));
            later(() => {
              isCapsOn.current = !isCapsOn.current;
              tell({ kind: "capsLock", isOn: isCapsOn.current });
            }, 700);
          }}
        >
          Volume, then Caps Lock
        </Button>
        <Button size="small" testID="try-next" onPress={() => later(() => latestGo.current(1))}>Next song</Button>
      </Controls>
      <Note>
        The bar&apos;s own rules and components, over a made-up player and volume. Rest the pointer on the song in the bar: its panel comes out. Press Volume up and go back there within two seconds: the volume takes the panel&apos;s place, and the panel comes back after it if the pointer is still over the bar or where the panel was. Press or drag the line under the song to go to another place in it. With a camera housing, the artwork is before it, and a new song&apos;s title shows under it for a moment while the panel is not out. The housing&apos;s size is made up.
      </Note>
    </Page>
  );
}, { group: GROUP, size: [SCREEN[0] + 48, 420 + 160], padding: 24, background: "sunken" });

/** The three moments at rest when the volume changes while the panel is out: the shape is the same
 *  one, its place under the bar the surface's middle. */
export const VolumeInThePanelsPlace = entry("Menu bar: the volume in the panel's place", () => {
  const width = 420;
  const { rest, start } = overlayBoxes(width, PLAIN_BAR.height);
  const to = nowPlayingPanelBox(width, PLAIN_BAR.height);
  const moments = [
    { label: "The panel is out", overlay: undefined },
    { label: "The volume changes: the pill in its place, 1.5 s", overlay: CENTER_CHANGES.volume },
    { label: "Caps Lock during it: the same pill", overlay: CENTER_CHANGES.capsOn },
  ];
  return (
    <Panels>
      {moments.map(({ label, overlay }) => (
        <PanelCell key={label}>
          <PanelLabel>{label}</PanelLabel>
          <Strip>
            <Area role="none" $wallpaper="dark" style={{ mt: 28 }} />
            <NowPlayingExpanded
              from={{ x: 86, y: 0, w: 248, h: 28 }}
              to={to}
              overlayRest={rest}
              overlayStart={start}
              isShown
              overlay={overlay && <OverlayContent change={overlay} testID="moment-change" />}
              testID="moment"
              onHoverChange={() => {}}
            >
              <NowPlayingPanel nowPlaying={PLAYING} footer={footerOf(PLAYING)} testID="moment-panel" onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
            </NowPlayingExpanded>
          </Strip>
        </PanelCell>
      ))}
    </Panels>
  );
}, { group: GROUP, size: [3 * 420 + 4 * 16, 140 + 8 + 12 + 2 * 16], padding: 0, background: "sunken" });

export const NowPlayingRealData = entry("Menu bar: now playing, real data", () => (
  <Page>
    <Label>The prototype's item, as the owner settled it (artwork, and the live level after the title)</Label>
    <BarStrip>
      <PrototypeItem
        state="playing"
        track={TRACK}
        elapsed={AT}
        screenWidth={SCREEN[0]}
        isAnimated={false}
        rate={20}
        grow={PROTOTYPE_GROW}
        testID="compare-prototype-item"
        onPrevious={() => {}}
        onPlayPause={() => {}}
        onNext={() => {}}
      />
    </BarStrip>
    <Label>The running bar's item, from the system's value: the song's gradient, no level until the spectrum (step 4)</Label>
    <Screen state={CASES.tasks} wallpaper="dark" height={28} hasExtras={false} center="rest" playing="playing" />
    <Panels>
      <PanelCell>
        <PanelLabel>The prototype's panel</PanelLabel>
        <PanelBox>
          <PrototypePanel track={TRACK} isPlaying elapsed={AT} testID="compare-prototype-panel" onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
        </PanelBox>
      </PanelCell>
      <PanelCell>
        <PanelLabel>The running bar's panel, the same track</PanelLabel>
        <PanelBox>
          <NowPlayingPanel nowPlaying={PLAYING} footer={footerOf(PLAYING)} testID="compare-panel" onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
        </PanelBox>
      </PanelCell>
      <PanelCell>
        <PanelLabel>New: no length or position (a stream): the player's name</PanelLabel>
        <PanelBox>
          <NowPlayingPanel nowPlaying={PLAYINGS.stream ?? PLAYING} footer={footerOf(PLAYINGS.stream ?? PLAYING)} testID="compare-stream" onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
        </PanelBox>
      </PanelCell>
      <PanelCell>
        <PanelLabel>New: no artist, the title alone</PanelLabel>
        <PanelBox>
          <NowPlayingPanel nowPlaying={PLAYINGS.noArtist ?? PLAYING} footer={footerOf(PLAYINGS.noArtist ?? PLAYING)} testID="compare-no-artist" onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
        </PanelBox>
      </PanelCell>
      <PanelCell>
        <PanelLabel>New: a button the player cannot use (no previous)</PanelLabel>
        <PanelBox>
          <NowPlayingPanel nowPlaying={PLAYINGS.firstTrack ?? PLAYING} footer={footerOf(PLAYINGS.firstTrack ?? PLAYING)} testID="compare-first-track" onPrevious={() => {}} onPlayPause={() => {}} onNext={() => {}} />
        </PanelBox>
      </PanelCell>
    </Panels>
    <Note>
      The same made-up track, drawn by the prototype the owner settled (T194) and by the running bar from the system's value of the player shown. The artwork is a gradient picked by a hash of the title and the artist, as it will be for a song with no picture; players' own pictures are not read yet. The buttons are the library's round icon buttons. The tiny level comes with the spectrum (step 4). The position row is the prototype's, advanced by the bar from the system's position (T610); where the length or the position is not known, the row says the player's name. With no artist, the title stands alone; a button the player says it cannot use is the library's disabled button.
    </Note>
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 18 + 28 + 18 + 28 + 2 * (90 + 8 + 12) + 4 * 16 + 80 + 6 * 12 + 48], padding: 24, background: "sunken" });

/** The clock's states: text, as the bar has it today, then the control, closed and open, and the Do
 *  Not Disturb glyph before it. The bar uses none but the first until T203 says what opens. */
export const ClockStates = entry("Menu bar: the clock's states", () => (
  <Page>
    <Fakes fakes={[fake(useClock, () => ({ now: NOW, offset: 0 })), fake(useBattery, () => ({ battery: CASES.tasks.battery }))]}>
      <Label>Text</Label>
      <ClockCell testID="clock-text"><BatteryStatus /><Clock /></ClockCell>
      <Label>Control</Label>
      <ClockCell testID="clock-control"><BatteryStatus /><Clock onPress={() => {}} /></ClockCell>
      <Label>Open</Label>
      <ClockCell testID="clock-open"><BatteryStatus /><Clock isOpen onPress={() => {}} /></ClockCell>
      <Label>Do Not Disturb</Label>
      <ClockCell testID="clock-dnd"><BatteryStatus /><Clock isDoNotDisturb onPress={() => {}} /></ClockCell>
    </Fakes>
  </Page>
), { group: GROUP, size: [220 + 48, 4 * (18 + 28) + 7 * 12 + 48], padding: 24, background: "sunken" });

/** The hour and the minute, in the afternoon and as the hour gains a figure. */
const MINUTES: readonly (readonly [hour: number, minute: number])[] = [[16, 9], [16, 10], [16, 11], [16, 12], [21, 59], [22, 0]];

/** The clock keeps its width as the minute turns, so what is before it stands still (T2505). It moves as the
 *  hour gains or loses a figure. */
export const ClockMinutes = entry("Menu bar: the clock through the minutes", () => (
  <Page>
    {MINUTES.map(([hour, minute]) => (
      <Fakes key={`${hour}:${minute}`} fakes={[fake(useClock, () => ({ now: Date.UTC(2026, 0, 15, hour, minute), offset: 0 })), fake(useBattery, () => ({ battery: CASES.tasks.battery }))]}>
        <ClockCell testID={`clock-${hour}-${minute}`}><BatteryStatus /><Clock onPress={() => {}} /></ClockCell>
      </Fakes>
    ))}
  </Page>
), { group: GROUP, size: [220 + 48, MINUTES.length * 28 + (MINUTES.length - 1) * 12 + 48], padding: 24, background: "sunken" });
