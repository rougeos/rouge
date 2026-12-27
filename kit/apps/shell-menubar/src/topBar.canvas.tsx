// The menu bar on the canvas (T430): the bar's own components over fakes of its controllers,
// on a screen of the laptop's size (1463 by 915 points: 2560 by 1600 pixels at 1.75). Under the
// bar, the wallpaper in a rounded area on black, as the Desktop prototype's black bar has it
// (T133): on the laptop that area's corners are the compositor's (T431) and the wallpaper the
// background's; here they are drawn by the entry, at 16 pt, to show the bar as it will sit.
//
// The design was settled with the owner in T430's thread on 2026-12-22 ("Ok that's good. Ship it.
// Icon size 16."): the status icons at 16 pt, the asterisk as the system menu's placeholder, the
// battery drawn to its level (the icon set's batteryLevel). Wi-Fi and sound can be put beside the battery,
// as the owner judged the icons' scale with them: those two are the canvas's only, as the bar has
// no network or sound item yet. Sound is the set's filled twin; Wi-Fi is our own drawing, shaped
// by the owner over several rounds here and now the set's (T676).
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { volume2, wifi } from "@rouge-kit/icons";
import { Icon, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BarCenter } from "./barCenter.tsx";
import { BatteryStatus } from "./batteryStatus.tsx";
import { Clock } from "./clock.tsx";
import { BAR_SURFACE_HEIGHT, VOLUME_STEPS, type SystemChange } from "./overlay.ts";
import { TopBar } from "./topBar.tsx";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { useAppName } from "./useAppName.ts";
import { useBarCenter } from "./useBarCenter.ts";
import { useBattery, type Battery } from "./useBattery.ts";
import { useClock } from "./useClock.ts";
import { useDesktops } from "./useDesktops.ts";
import { useFocusedApp, type FocusedApp } from "./useFocusedApp.ts";

//
// Types.
//

type Case = "tasks" | "none" | "long" | "marks" | "charging" | "full" | "low" | "noBattery";
type Wallpaper = "dark" | "light";
type Extras = "shown" | "hidden";
type Center = "rest" | "capsOn" | "capsOff" | "volume" | "volumeMuted" | "volumeFull" | "volumeSilent" | "brightness" | "keyboardLight";

interface State {
  readonly label: string;
  readonly app: FocusedApp | undefined;
  readonly battery: Battery | undefined;
}

//
// Constants.
//

const GROUP = "Desktop/Menu bar";
const SCREEN: [number, number] = [1463, 915];

/** Thursday, January 15, 2026, 4:40 PM in UTC: the prototype's fixed clock. */
const NOW = Date.UTC(2026, 0, 15, 16, 40);

const TASKS: FocusedApp = { appId: "com.rougeos.Tasks", title: "Tasks" };
/** The one app installed here; any other id shows as itself. */
const INSTALLED = new Map([[TASKS.appId, "Tasks"]]);

// Each case's focused app and battery. Made up: no real window or machine.
const CASES: Readonly<Record<Case, State>> = {
  tasks: { label: "Tasks focused", app: TASKS, battery: { level: 82, state: "discharging" } },
  none: { label: "No focused app", app: undefined, battery: { level: 82, state: "discharging" } },
  long: {
    label: "A long app name",
    app: { appId: "org.example.ReallyQuiteLongApplicationNameThatKeepsGoingOnAndOnForTheSakeOfIt", title: "Untitled" },
    battery: { level: 64, state: "discharging" },
  },
  marks: {
    label: "An app id of stacked marks",
    // A window may set any app id: one letter under a pile of combining marks above and below,
    // which the name's box must clip (T431's review).
    app: { appId: "Z" + "\u0300\u0301\u0302\u0303\u0304\u0306\u0307\u0308\u030a\u030b\u0316\u0317\u0318\u0319\u031c\u031d\u031e\u031f".repeat(6), title: "" },
    battery: { level: 64, state: "discharging" },
  },
  charging: { label: "Charging", app: TASKS, battery: { level: 46, state: "charging" } },
  full: { label: "Full, on power", app: TASKS, battery: { level: 100, state: "full" } },
  low: { label: "Low battery", app: TASKS, battery: { level: 8, state: "discharging" } },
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

/** The fakes that make a case: the clock fixed in UTC, the app and the battery as the case says,
 *  and the middle of the bar at rest or showing a change. */
const fakesOf = (state: State, center: Center, desktops: number, inSight: number): readonly Fake[] => [
  fake(useDesktops, () => ({ row: { all: Array.from({ length: desktops }, (_, i) => i + 1), inSight }, go: () => undefined })),
  fake(useFocusedApp, () => ({ app: state.app })),
  fake(useAppName, (appId) => ({ name: appId && (INSTALLED.get(appId) ?? appId) })),
  fake(useClock, () => ({ now: NOW, offset: 0 })),
  fake(useBattery, () => ({ battery: state.battery })),
  fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
  fake(useHasNewNotices, () => false),
  fake(useBarCenter, () => (center === "rest" ? { change: undefined, isOverlayShown: false } : { change: CENTER_CHANGES[center], isOverlayShown: true })),
];

//
// Props.
//

interface ScreenProps {
  readonly state: State;
  readonly wallpaper: Wallpaper;
  /** The screen's height, in points: the whole screen, or a strip of its top. */
  readonly height: number;
  /** Puts Wi-Fi and sound beside the battery, to judge the scale (the canvas's only). */
  readonly hasExtras: boolean;
  /** What the middle of the bar holds. */
  readonly center: Center;
  /** How many desktops there are, one if not said, and the one shown, from 1. */
  readonly desktops?: number;
  readonly inSight?: number;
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
  const { state, wallpaper, height, hasExtras, center, desktops = 1, inSight = 1 } = props;
  const extras = hasExtras ? (
    <>
      <Icon icon={wifi} label="Wi-Fi" />
      <Icon icon={volume2} isFilled label="Sound" />
    </>
  ) : undefined;

  return (
    <ScreenBox role="none" style={{ h: height }}>
      <Fakes fakes={fakesOf(state, center, desktops, inSight)}>
        <TopBar status={extras} />
        <Area role="none" $wallpaper={wallpaper} />
        <BarCenter />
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
  });
  return (
    <Page>
      <Screen
        state={CASES[k.state]}
        wallpaper={k.wallpaper}
        height={SCREEN[1]}
        hasExtras={k.extras === "shown"}
        center={k.center}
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
          <Label>Wi-Fi and sound</Label>
          <SegmentedControl
            label="Wi-Fi and sound"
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
      </Controls>
      <Note>
        The early menu bar: the system menu's mark and the focused app's name at its start, the battery and the clock at its end, on the black band of the Desktop prototype. Wi-Fi and sound are here only to judge the icons' scale: the bar has no such items yet. The system menu opens nothing yet, and the app's menus come later, in the room left for them. The corners under the bar are drawn here as the compositor will draw them on the laptop. The middle shows the overlay of a system change, as settled in the Desktop prototype: Caps Lock, which the compositor's feed tells the bar, and the volume, read from the sound output and set by the volume keys, and the brightness of the display and of the keyboard's light, as the power service answers their keys; it grows out of the bar at a change (a change from the canvas's switch shows it at rest).
      </Note>
    </Page>
  );
}, { group: GROUP, size: [SCREEN[0] + 48, SCREEN[1] + 180], padding: 24, background: "sunken" });

export const States = entry("Menu bar: every case", () => (
  <Page>
    {EVERY_CASE.flatMap((c) => [
      <Label key={`${c}-label`}>{CASES[c].label}</Label>,
      <Screen key={`${c}-dark`} state={CASES[c]} wallpaper="dark" height={64} hasExtras={false} center="rest" />,
      <Screen key={`${c}-light`} state={CASES[c]} wallpaper="light" height={64} hasExtras={false} center="rest" />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, EVERY_CASE.length * (18 + 2 * 64 + 3 * 12) + 48], padding: 24, background: "sunken" });

/** One desktop, which shows nothing; then the first, a middle one and the last of several. */
const ROWS: readonly (readonly [desktops: number, inSight: number])[] = [[1, 1], [2, 1], [3, 2], [8, 8]];

export const SeveralDesktops = entry("Menu bar: several desktops", () => (
  <Page>
    {ROWS.flatMap(([desktops, inSight]) => [
      <Label key={`${desktops}-label`}>{`Desktop ${inSight} of ${desktops}`}</Label>,
      <Screen key={`${desktops}-screen`} state={CASES.tasks} wallpaper="dark" height={64} hasExtras={false} center="rest" desktops={desktops} inSight={inSight} />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, ROWS.length * (18 + 64 + 2 * 12) + 48], padding: 24, background: "sunken" });

export const CapsLock = entry("Menu bar: Caps Lock overlay", () => (
  <Page>
    {(["capsOn", "capsOff"] as const).flatMap((center) => [
      <Label key={`${center}-label`}>{CENTER_LABELS[center]}</Label>,
      <Screen key={`${center}-dark`} state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} />,
      <Screen key={`${center}-light`} state={CASES.tasks} wallpaper="light" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 2 * (18 + 2 * BAR_SURFACE_HEIGHT + 3 * 12) + 48], padding: 24, background: "sunken" });

/** The volume's states, each over the dark and the light wallpaper. */
const VOLUME_ORDER = ["volume", "volumeMuted", "volumeFull", "volumeSilent"] as const;

export const Volume = entry("Menu bar: volume overlay", () => (
  <Page>
    {VOLUME_ORDER.flatMap((center) => [
      <Label key={`${center}-label`}>{CENTER_LABELS[center]}</Label>,
      <Screen key={`${center}-dark`} state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} />,
      <Screen key={`${center}-light`} state={CASES.tasks} wallpaper="light" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, VOLUME_ORDER.length * (18 + 2 * BAR_SURFACE_HEIGHT + 3 * 12) + 48], padding: 24, background: "sunken" });

export const Lights = entry("Menu bar: brightness and keyboard light overlays", () => (
  <Page>
    {(["brightness", "keyboardLight"] as const).flatMap((center) => [
      <Label key={`${center}-label`}>{CENTER_LABELS[center]}</Label>,
      <Screen key={`${center}-dark`} state={CASES.tasks} wallpaper="dark" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} />,
      <Screen key={`${center}-light`} state={CASES.tasks} wallpaper="light" height={BAR_SURFACE_HEIGHT} hasExtras={false} center={center} />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, 2 * (18 + 2 * BAR_SURFACE_HEIGHT + 3 * 12) + 48], padding: 24, background: "sunken" });

export const BatteryLevels = entry("Menu bar: battery levels", () => (
  <Page>
    <Levels>
      {LEVELS.flatMap((level) => [false, true].map((isCharging) => (
        <Cell key={`${level}-${isCharging}`}>
          <Fakes fakes={[fake(useBattery, () => ({ battery: { level, state: isCharging ? "charging" : "discharging" } }))]}>
            <BatteryStatus />
          </Fakes>
          <CellLabel>{`${level}%${isCharging ? " +" : ""}`}</CellLabel>
        </Cell>
      )))}
    </Levels>
  </Page>
), { group: GROUP, size: [10 * 64 + 9 * 8 + 48, 48 + 48], padding: 24, background: "sunken" });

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
