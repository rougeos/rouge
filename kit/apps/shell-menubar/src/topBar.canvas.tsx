// The menu bar on the canvas (T430): the bar's own components over fakes of its three controllers,
// on a screen of the laptop's size (1463 by 915 points: 2560 by 1600 pixels at 1.75). Under the
// bar, the wallpaper in a rounded area on black, as the Desktop prototype's black bar has it
// (T133): on the laptop that area's corners are the compositor's (T431) and the wallpaper the
// background's; here they are drawn by the entry, at 16 pt, to show the bar as it will sit.
//
// For the owner's round on the icons (2026-12-22): the system menu's mark can be switched among a
// few of the icon set's, the status icons' size among 16, 18 and 20 pt, and Wi-Fi and sound can be
// put beside the battery to judge the scale. Those two are the canvas's only: the bar on the
// screen has no network or sound item yet. Then (owner, 2026-12-22: "Let's try a filled icon for
// sound, and a thicker icon for Wifi (with only 3 bands).") sound is the set's filled twin, and
// Wi-Fi has three bands, either the set's dot and two arcs or its three arcs without the dot, at a
// heavier stroke than the set's 1.75; the battery's outline can follow it (the icon context's
// stroke, which the outline marks follow too).
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { aperture, asterisk, circleDot, flower, hexagon, volume2, wifi, wifiHigh, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, IconContext, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BatteryStatus } from "./batteryStatus.tsx";
import type { SystemMark } from "./systemMenu.tsx";
import { TopBar } from "./topBar.tsx";
import { useBattery, type Battery } from "./useBattery.ts";
import { useClock } from "./useClock.ts";
import { useFocusedApp, type FocusedApp } from "./useFocusedApp.ts";

//
// Types.
//

type Case = "tasks" | "none" | "long" | "marks" | "charging" | "full" | "low" | "noBattery";
type Wallpaper = "dark" | "light";
type Mark = "hexagon" | "circleDot" | "aperture" | "flower" | "asterisk";
type IconSize = "16" | "18" | "20";
type Extras = "shown" | "hidden";
type WifiForm = "dot" | "arcs";
type WifiStroke = "1.75" | "2.25" | "2.5";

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

const TASKS: FocusedApp = { appId: "io.rouge.Tasks", title: "Tasks" };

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

const MARKS: Readonly<Record<Mark, { readonly label: string; readonly mark: SystemMark }>> = {
  hexagon: { label: "Hexagon", mark: { icon: hexagon, isFilled: true } },
  circleDot: { label: "Circle dot", mark: { icon: circleDot, isFilled: false } },
  aperture: { label: "Aperture", mark: { icon: aperture, isFilled: false } },
  flower: { label: "Flower", mark: { icon: flower, isFilled: false } },
  asterisk: { label: "Asterisk", mark: { icon: asterisk, isFilled: false } },
};

/** Wi-Fi in three bands: the set's dot and two arcs, or its three arcs without the dot. */
const WIFI: Readonly<Record<WifiForm, IconData>> = {
  dot: wifiHigh,
  arcs: { name: "wifi-arcs", o: wifi.o.replace("M12 20h0.01 ", "") },
};

const MARK_ORDER: readonly Mark[] = ["hexagon", "circleDot", "aperture", "flower", "asterisk"];

/** The battery's levels shown side by side, each charging and not. */
const LEVELS: readonly number[] = [0, 5, 20, 50, 100];
const SIZES: readonly number[] = [16, 18, 20];

const CASE_ORDER: readonly Case[] = ["tasks", "none", "long", "charging", "full", "low", "noBattery"];

/** Every case: the laptop's entry's, and the ones only a review needs to see. */
const EVERY_CASE: readonly Case[] = ["tasks", "none", "long", "marks", "charging", "full", "low", "noBattery"];

/** The fakes that make a case: the clock fixed in UTC, the app and the battery as the case says. */
const fakesOf = (state: State): readonly Fake[] => [
  fake(useFocusedApp, () => ({ app: state.app })),
  fake(useClock, () => ({ now: NOW, offset: 0 })),
  fake(useBattery, () => ({ battery: state.battery })),
];

//
// Props.
//

interface ScreenProps {
  readonly state: State;
  readonly wallpaper: Wallpaper;
  /** The screen's height, in points: the whole screen, or a strip of its top. */
  readonly height: number;
  readonly mark: Mark;
  /** The status icons' size, in points. */
  readonly iconSize: number;
  /** Puts Wi-Fi and sound beside the battery, to judge the scale (the canvas's only). */
  readonly hasExtras: boolean;
  readonly wifiForm?: WifiForm;
  /** The Wi-Fi's stroke, in units of the icon's 24 unit grid. */
  readonly wifiStroke?: number;
  /** The icon context's stroke: the battery's outline, and an outline mark's. */
  readonly outlineStroke?: number;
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
  text-tertiary
  whitespace-normal
  w-[1463px]
`;

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { state, wallpaper, height, mark, iconSize, hasExtras, wifiForm = "arcs", wifiStroke = 2.25, outlineStroke = 1.75 } = props;
  const extras = hasExtras ? (
    <>
      <Icon icon={WIFI[wifiForm]} stroke={wifiStroke} label="Wi-Fi" />
      <Icon icon={volume2} isFilled label="Sound" />
    </>
  ) : undefined;

  return (
    <ScreenBox role="none" style={{ h: height }}>
      <Fakes fakes={fakesOf(state)}>
        <IconContext.Provider value={{ size: iconSize, stroke: outlineStroke }}>
          <TopBar mark={MARKS[mark].mark} status={extras} />
        </IconContext.Provider>
      </Fakes>
      <Area role="none" $wallpaper={wallpaper} />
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
    mark: knob<Mark>("hexagon", MARK_ORDER),
    iconSize: knob<IconSize>("16", ["16", "18", "20"]),
    extras: knob<Extras>("shown", ["shown", "hidden"]),
    wifiForm: knob<WifiForm>("arcs", ["arcs", "dot"]),
    wifiStroke: knob<WifiStroke>("2.25", ["1.75", "2.25", "2.5"]),
    batteryStroke: knob<WifiStroke>("1.75", ["1.75", "2.25", "2.5"]),
  });
  return (
    <Page>
      <Screen
        state={CASES[k.state]}
        wallpaper={k.wallpaper}
        height={SCREEN[1]}
        mark={k.mark}
        iconSize={Number(k.iconSize)}
        hasExtras={k.extras === "shown"}
        wifiForm={k.wifiForm}
        wifiStroke={Number(k.wifiStroke)}
        outlineStroke={Number(k.batteryStroke)}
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
          <Label>System menu</Label>
          <SegmentedControl
            label="System menu"
            options={MARK_ORDER.map((m) => ({ value: m, label: MARKS[m].label }))}
            value={k.mark}
            size="small"
            testID="menu-bar-mark"
            onChange={(v) => setKnobs({ mark: v })}
          />
        </Control>
        <Control>
          <Label>Icon size</Label>
          <SegmentedControl
            label="Icon size"
            options={[{ value: "16", label: "16 pt" }, { value: "18", label: "18 pt" }, { value: "20", label: "20 pt" }]}
            value={k.iconSize}
            size="small"
            testID="menu-bar-icon-size"
            onChange={(v) => setKnobs({ iconSize: v })}
          />
        </Control>
        <Control>
          <Label>Wi-Fi and sound</Label>
          <SegmentedControl
            label="Wi-Fi and sound"
            options={[{ value: "shown", label: "Shown" }, { value: "hidden", label: "Hidden" }]}
            value={k.extras}
            size="small"
            testID="menu-bar-extras"
            onChange={(v) => setKnobs({ extras: v })}
          />
        </Control>
      </Controls>
      <Controls>
        <Control>
          <Label>Wi-Fi</Label>
          <SegmentedControl
            label="Wi-Fi"
            options={[{ value: "arcs", label: "Three arcs" }, { value: "dot", label: "Dot and two arcs" }]}
            value={k.wifiForm}
            size="small"
            testID="menu-bar-wifi-form"
            onChange={(v) => setKnobs({ wifiForm: v })}
          />
        </Control>
        <Control>
          <Label>Wi-Fi stroke</Label>
          <SegmentedControl
            label="Wi-Fi stroke"
            options={[{ value: "1.75", label: "1.75 (the set's)" }, { value: "2.25", label: "2.25" }, { value: "2.5", label: "2.5" }]}
            value={k.wifiStroke}
            size="small"
            testID="menu-bar-wifi-stroke"
            onChange={(v) => setKnobs({ wifiStroke: v })}
          />
        </Control>
        <Control>
          <Label>Battery outline</Label>
          <SegmentedControl
            label="Battery outline"
            options={[{ value: "1.75", label: "1.75 (the set's)" }, { value: "2.25", label: "2.25" }, { value: "2.5", label: "2.5" }]}
            value={k.batteryStroke}
            size="small"
            testID="menu-bar-battery-stroke"
            onChange={(v) => setKnobs({ batteryStroke: v })}
          />
        </Control>
      </Controls>
      <Note>
        The early menu bar: the system menu's mark and the focused app's name at its start, the battery and the clock at its end, on the black band of the Desktop prototype. Wi-Fi and sound are here only to judge the icons' scale: the bar has no such items yet. The system menu opens nothing yet, and the app's menus come later, in the room left for them. The corners under the bar are drawn here as the compositor will draw them on the laptop.
      </Note>
    </Page>
  );
}, { group: GROUP, size: [SCREEN[0] + 48, SCREEN[1] + 220], padding: 24, background: "sunken" });

export const States = entry("Menu bar: every case", () => (
  <Page>
    {EVERY_CASE.flatMap((c) => [
      <Label key={`${c}-label`}>{CASES[c].label}</Label>,
      <Screen key={`${c}-dark`} state={CASES[c]} wallpaper="dark" height={64} mark="hexagon" iconSize={16} hasExtras={false} />,
      <Screen key={`${c}-light`} state={CASES[c]} wallpaper="light" height={64} mark="hexagon" iconSize={16} hasExtras={false} />,
    ])}
  </Page>
), { group: GROUP, size: [SCREEN[0] + 48, EVERY_CASE.length * (18 + 2 * 64 + 3 * 12) + 48], padding: 24, background: "sunken" });

export const BatteryLevels = entry("Menu bar: battery levels", () => (
  <Page>
    {SIZES.flatMap((size) => [
      <Label key={`${size}-label`}>{`${size} pt`}</Label>,
      <Levels key={`${size}-levels`}>
        {LEVELS.flatMap((level) => [false, true].map((isCharging) => (
          <Cell key={`${level}-${isCharging}`}>
            <Fakes fakes={[fake(useBattery, () => ({ battery: { level, state: isCharging ? "charging" : "discharging" } }))]}>
              <IconContext.Provider value={{ size, stroke: 1.75 }}>
                <BatteryStatus />
              </IconContext.Provider>
            </Fakes>
            <CellLabel>{`${level}%${isCharging ? " +" : ""}`}</CellLabel>
          </Cell>
        )))}
      </Levels>,
    ])}
  </Page>
), { group: GROUP, size: [10 * 64 + 9 * 8 + 48, SIZES.length * (18 + 48 + 24) + 48], padding: 24, background: "sunken" });
