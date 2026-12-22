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
// sound, and a thicker icon for Wifi (with only 3 bands).") sound is the set's filled twin; the
// battery's outline can be made heavier (the icon context's stroke, which the outline marks follow
// too). Then (owner, 2026-12-22: "Wifi icon looks ridiculous. Take inspiration from macOS wifi
// icon, and adapt to our icon library.") Wi-Fi is a glyph of our own in that shape: a wedge and two
// bands on one centre, all on the same angle, as filled shapes with the set's round ends, on its
// 24 unit grid with its margins.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { aperture, asterisk, circleDot, flower, hexagon, volume2, wifi, type FilledIcon } from "@rouge-kit/icons";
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
type Stroke = "1.75" | "2.25" | "2.5";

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

// Wi-Fi as a fan: on the 24 unit grid, a centre at 12,19 and a half angle of 45 degrees either
// side of straight up; a wedge out to 4.8, then two bands 2.8 thick with gaps of 1.8, the outer
// reaching 14 (so from 5 to 19 high, 12 in the middle, and 1.7 to 22.3 wide with its round ends).
// The wedge's corners are rounded at 0.9; each band ends in a half circle, as a stroke's round cap.
const FAN = { cx: 12, cy: 19, half: Math.PI / 4, wedge: 4.8, band: 2.8, gap: 1.8, round: 0.9 };

const at = (cx: number, cy: number, r: number, angle: number) =>
  `${(cx + r * Math.sin(angle)).toFixed(3)} ${(cy - r * Math.cos(angle)).toFixed(3)}`;

/** One band: an arc of `mid` radius and `band` thickness over the fan's angle, round at its ends. */
const bandPath = (mid: number): string => {
  const { cx, cy, half, band } = FAN;
  const h = band / 2;
  const outer = mid + h;
  const inner = mid - h;
  return `M${at(cx, cy, outer, -half)}A${outer} ${outer} 0 0 1 ${at(cx, cy, outer, half)}`
    + `A${h} ${h} 0 0 1 ${at(cx, cy, inner, half)}A${inner} ${inner} 0 0 0 ${at(cx, cy, inner, -half)}`
    + `A${h} ${h} 0 0 1 ${at(cx, cy, outer, -half)}Z`;
};

/** The wedge: a sector of the fan's angle, its three corners rounded. A smaller sector, moved up
 *  so that its sides are `round` inside the wedge's, grown by `round` all round. */
const wedgePath = (): string => {
  const { cx, cy, half, wedge, round } = FAN;
  const ay = cy - round / Math.sin(half);
  const s = wedge - round - round / Math.sin(half);
  const n = (x: number, y: number) => `${(x).toFixed(3)} ${(y).toFixed(3)}`;
  const [sin, cos] = [Math.sin(half), Math.cos(half)];
  const left = { x: cx - s * sin, y: ay - s * cos };
  const right = { x: cx + s * sin, y: ay - s * cos };
  return `M${n(cx - round * cos, ay + round * sin)}`
    + `L${n(left.x - round * cos, left.y + round * sin)}`
    + `A${round} ${round} 0 0 1 ${n(left.x - round * sin, left.y - round * cos)}`
    + `A${s + round} ${s + round} 0 0 1 ${n(right.x + round * sin, right.y - round * cos)}`
    + `A${round} ${round} 0 0 1 ${n(right.x + round * cos, right.y + round * sin)}`
    + `L${n(cx + round * cos, ay + round * sin)}`
    + `A${round} ${round} 0 0 1 ${n(cx - round * cos, ay + round * sin)}Z`;
};

const WIFI_FAN: FilledIcon = {
  name: "wifi-fan",
  o: wifi.o,
  f: wedgePath()
    + bandPath(FAN.wedge + FAN.gap + FAN.band / 2)
    + bandPath(FAN.wedge + 2 * FAN.gap + 1.5 * FAN.band),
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
  const { state, wallpaper, height, mark, iconSize, hasExtras, outlineStroke = 1.75 } = props;
  const extras = hasExtras ? (
    <>
      <Icon icon={WIFI_FAN} isFilled label="Wi-Fi" />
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
    batteryStroke: knob<Stroke>("1.75", ["1.75", "2.25", "2.5"]),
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
