// The Control Center on the canvas (T1732): the column's own content over fakes of its
// controllers, on the column's black (392 pt wide, the dark treatment), as it sits beside the
// cropped desktop. The design and its values: design/notifications.md, section 15; the whole
// screen it sits on: "Prototypes/Desktop". Every value is made up.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { useBattery, type KnownBattery } from "@rouge-kit/shell-db/battery";
import { useDoNotDisturb, useNoticeList } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { AccessibilityTile } from "./accessibilityTile.tsx";
import { pressedAids, type Aids } from "./aids.ts";
import { ControlColumn } from "./controlColumn.tsx";
import { KeepAwakeTile } from "./keepAwakeTile.tsx";
import { useAccessibility } from "./useAccessibility.ts";
import { useDarkMode } from "./useDarkMode.ts";
import { useDisplayBrightness } from "./useDisplayBrightness.ts";
import { useKeepAwake, type KeepAwakeApp } from "./useKeepAwake.ts";
import { useVolume } from "./useVolume.ts";
import { useWifi } from "./useWifi.ts";
import { bluetoothFixture, fixtureHeadphones, NO_BLUETOOTH } from "./bluetoothFixture.ts";
import { useBluetooth } from "./useBluetooth.ts";
import { fixtureOutput, soundFixture } from "./soundFixture.ts";
import { useSound } from "./useSound.ts";

//
// Types.
//

/** What the machine has: a part that is undefined has no service, and is not there. */
interface Machine {
  readonly caption: string;
  readonly isDark: boolean | undefined;
  readonly aids: Aids | undefined;
  readonly battery: KnownBattery | undefined;
  readonly brightness: number | undefined;
  readonly volume: number | undefined;
  /** The network joined: undefined with no network service or no Wi-Fi. */
  readonly network: string | undefined;
  /** The apps that ask for the screen to stay on. */
  readonly awake: readonly KeepAwakeApp[];
}

//
// Constants.
//

const GROUP = "Desktop/Control Center";

const BATTERY: KnownBattery = { percentage: 82, state: "discharging", timeToEmpty: 3 * 3600, timeToFull: undefined };

const OFF: Aids = { isContrastHigh: false, isMotionReduced: false };

const app = (name: string, isStopped = false): KeepAwakeApp => ({ id: `org.example.${name}`, name, icon: undefined, isStopped });

const LAPTOP: Machine = { caption: "A laptop", isDark: true, aids: OFF, battery: BATTERY, brightness: 0.75, volume: 0.56, awake: [], network: "Home" };

const CASES: readonly Machine[] = [
  LAPTOP,
  {
    ...LAPTOP, caption: "Charging, contrast and motion on, light", isDark: false,
    aids: { isContrastHigh: true, isMotionReduced: true }, battery: { ...BATTERY, state: "charging", timeToEmpty: undefined, timeToFull: 40 * 60 },
    awake: [app("Cinema")],
  },
  {
    ...LAPTOP, caption: "Charged, the volume muted", aids: { isContrastHigh: false, isMotionReduced: true },
    battery: { ...BATTERY, percentage: 100, state: "full", timeToEmpty: undefined }, volume: 0, awake: [app("Cinema"), app("Slides")],
  },
  { ...LAPTOP, caption: "A desktop computer: no battery, no built-in screen", battery: undefined, brightness: undefined, network: undefined },
  { caption: "No settings to read, no sound server", isDark: undefined, aids: undefined, battery: { ...BATTERY, timeToEmpty: undefined }, brightness: 0.4, volume: undefined, awake: [app("Cinema", true)], network: undefined },
];

//
// Style.
//

const Layout = tiwi(Row)`
  flex-wrap
  items-start
  gap-4
`;

const Pane = tiwi(Column)`
  gap-2
`;

const Black = tiwi.view`
  w-[392px]
  h-[364px]
  bg-black
  rounded-xl
`;

const LowBlack = tiwi.view`
  w-[392px]
  h-[160px]
  bg-black
  rounded-xl
  overflow-hidden
`;

const Caption = tiwi.text`
  w-[392px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

/** The controllers of a machine whose settings are changed by the column itself. */
const fakesOf = (machine: Machine): readonly Fake[] => [
  fake(useDoNotDisturb, () => {
    const [isOn, set] = useState(false);
    return { isOn, set };
  }),
  fake(useNoticeList, () => ({ groups: [], cleared: [], open: () => undefined, clear: () => undefined, remove: () => undefined, openSettings: undefined })),
  fake(useWifi, () => ({
    shown: machine.network === undefined ? { kind: "absent" } : { kind: "joined", name: machine.network, bars: 3, internet: "usual" },
    isOn: machine.network !== undefined, rows: [], isBusy: false, failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined,
  })),
  // The computers that have Wi-Fi have Bluetooth.
  fake(useBluetooth, () => (machine.network === undefined ? NO_BLUETOOTH : bluetoothFixture([fixtureHeadphones]))),
  fake(useSound, () => soundFixture(machine.volume === undefined ? { state: "absent" } : {
    level: machine.volume, output: { ...fixtureOutput, isMuted: machine.volume === 0 },
  })),
  fake(useDarkMode, () => {
    const [isDark, setDark] = useState(machine.isDark);
    return { isDark, setDark };
  }),
  fake(useAccessibility, () => {
    const [aids, setAids] = useState(machine.aids);
    return {
      aids,
      toggle: () => setAids(aids && pressedAids(aids)),
      setContrastHigh: (isContrastHigh) => setAids(was => was && { ...was, isContrastHigh }),
      setMotionReduced: (isMotionReduced) => setAids(was => was && { ...was, isMotionReduced }),
    };
  }),
  fake(useBattery, () => ({ battery: machine.battery })),
  fake(useDisplayBrightness, () => {
    const [level, setLevel] = useState(machine.brightness);
    return { level, setLevel };
  }),
  fake(useVolume, () => {
    const [level, setLevel] = useState(machine.volume);
    return { level, setLevel };
  }),
  fake(useKeepAwake, () => {
    const [apps, setApps] = useState(machine.awake);
    const [until, setUntil] = useState<number | undefined>(undefined);
    const setStopped = (id: string, isStopped: boolean) => setApps(was => was.map(a => (a.id === id ? { ...a, isStopped } : a)));
    const setHour = (isOn: boolean) => setUntil(isOn ? Date.now() + 3600_000 : undefined);
    const toggle = () => {
      const isOn = until !== undefined || apps.some(a => !a.isStopped);
      setApps(was => was.map(a => ({ ...a, isStopped: isOn })));
      setUntil(isOn || apps.length > 0 ? undefined : Date.now() + 3600_000);
    };
    return { apps, until, toggle, setStopped, setHour };
  }),
];

const Machines: FC = () => (
  <Layout>
    {CASES.map((machine, i) => (
      <Pane key={machine.caption}>
        <Fakes fakes={fakesOf(machine)}>
          <Black appearance="dark">
            <ControlColumn isTakingFocus={false} testID={`control-center-${i}`} onClose={() => undefined} />
          </Black>
        </Fakes>
        <Caption>{machine.caption}</Caption>
      </Pane>
    ))}
  </Layout>
);

const AwakeMenu: FC = () => (
  <Preview>
    <Fakes fakes={fakesOf({ ...LAPTOP, awake: [app("Cinema"), app("Slides", true)] })}>
      <Black appearance="dark">
        <KeepAwakeTile toggleRef={() => undefined} isMenuInitiallyOpen testID="control-center-awake" />
      </Black>
    </Fakes>
  </Preview>
);

// Shown open in a preview: neither modal nor the system's own menu, so the canvas keeps its controls.
const Menus: FC = () => (
  <Preview>
    <Fakes fakes={fakesOf({ ...LAPTOP, aids: { isContrastHigh: true, isMotionReduced: false } })}>
      <Black appearance="dark">
        <AccessibilityTile toggleRef={() => undefined} isMenuInitiallyOpen testID="control-center-menu" />
      </Black>
    </Fakes>
  </Preview>
);

// A screen too low for the column: it scrolls, and fades at the edge it has more past.
const Low: FC = () => (
  <Fakes fakes={fakesOf(LAPTOP)}>
    <LowBlack appearance="dark">
      <ControlColumn isTakingFocus={false} testID="control-center-low" onClose={() => undefined} />
    </LowBlack>
  </Fakes>
);

const OPTIONS = { group: GROUP, padding: 24, background: "sunken" as const };

export const ControlCenterCases = entry("Cases", () => <Machines />, { ...OPTIONS, size: [1256, 852] });

export const ControlCenterMenu = entry("Accessibility's menu", () => <Menus />, { ...OPTIONS, size: [440, 360] });

export const ControlCenterAwakeMenu = entry("Keep Awake's menu", () => <AwakeMenu />, { ...OPTIONS, size: [440, 360] });

export const ControlCenterLow = entry("On a low screen", () => <Low />, { ...OPTIONS, size: [440, 208] });
