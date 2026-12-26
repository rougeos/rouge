// The Control Center: the quick controls at the top of the column on black (T203, stage two).
// The owner, 2026-12-21: "let's design better quick controls for action center. Let's maybe take
// some inspiration from Android for that."; and on T193 (option 2, a Control Center): "Some icons
// that need quick access are directly in the menu bar, but they'll also get larger controls in
// the control center". So it holds tiles for Bluetooth, night light, Do Not Disturb and
// accessibility, the brightness, and larger controls for what the bar also shows: the network, the
// sound with its output device, the battery. kit/design/notifications.md, section 14.
//
// Tiles toggle a setting in one press (quickTile.tsx); the brightness and the volume are bars the
// column's width (levelBar.tsx), the output device a button beside the volume. A tile with more to
// it (Wi-Fi, Bluetooth, accessibility, the battery, the output) opens its menu under its chevron,
// the same menu as its status item in the bar (the owner, 2026-12-21: "For the Wifi/Bluetooth/etc
// menus, we'll just use the same dropdowns/popovers that we'll use for the status icons. This way
// we don't introduce different UI."): the setting turned on or off, the list to choose from with
// a check on what is chosen, and the page in Settings (kit/design/status-items.md has each menu).
// The tiles are wide, in two columns, each with its name and its state line: layout A of the three
// put to the owner (T193).
//
// The keyboard: the tiles are one stop of Tab and the arrows move among them (a focus group);
// Space toggles a tile, and its chevron, the next stop of the arrows, opens its menu, which works
// as every menu does (the arrows, Return, Escape back to the chevron). The bars are sliders: the
// arrows move them by 5%. Turning Wi-Fi or Bluetooth on passes through a busy state ("Turning On…")
// for a moment, as the real thing will. Every value is made up; nothing reaches the system.
import { useEffect, useMemo, useRef, useState, type FC, type RefObject } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HostNode } from "@rouge-kit/react";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import {
  accessibility as accessibilityIcon, appWindow, batteryLevel, batteryMedium, bluetooth as bluetoothIcon, circleDot, clock, coffee, contrast, eye, gauge,
  headphones, keyboard, leaf, monitor, moon, mouse, plane, speaker, sunDim, sunset, volume2, wifi as wifiIcon, wifiHigh, wifiLow,
} from "@rouge-kit/icons";
import { Column, Icon, Menu, Pressable, Row, type MenuEntry } from "@rouge-kit/components";
import { LevelBar } from "./levelBar.tsx";
import { QuickTile, type QuickTileState } from "./quickTile.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

/** A setting's menu, opened by a tile's chevron or the output button. */
export type QuickDetailKind = "wifi" | "bluetooth" | "accessibility" | "battery" | "output" | "awake";

type QuickTileId = "wifi" | "bluetooth" | "focus" | "night" | "accessibility" | "dark" | "airplane" | "recording" | "awake" | "battery" | "keptOn";

/** An app that asks for the screen to stay on while its window is seen (T868, D241). */
export interface AwakeApp {
  readonly id: string;
  readonly name: string;
  /** The person has stopped it: it still asks, and the screen may turn off all the same. */
  readonly isStopped: boolean;
}

/** Where those apps are shown (T868's design round, it goes with the owner's answer): on the Keep
 *  Awake tile, or on a tile of their own that is there only while an app asks. */
export type AwakeLook = "shared" | "own";

interface Tile {
  readonly label: string;
  readonly status: string;
  readonly icon: IconData;
  /** The menu bar's own glyph, filled, in place of `icon` (Wi-Fi and the battery). */
  readonly filledIcon?: FilledIcon;
  readonly state: QuickTileState;
  readonly detail?: QuickDetailKind;
  readonly onToggle: () => void;
}

interface Choice {
  readonly id: string;
  readonly label: string;
  readonly note: string;
  readonly icon: IconData;
  readonly isLocked?: boolean;
}

interface Detail {
  readonly title: string;
  /** The setting turned on or off, the menu's first item; none where there is nothing to turn off. */
  readonly isOn: boolean | undefined;
  readonly choices: readonly Choice[];
  readonly chosen: readonly string[];
  readonly settings: string;
  readonly onSwitch: (isOn: boolean) => void;
  readonly onChoose: (id: string) => void;
}

//
// Constants.
//

const S = strings.quick;

/** The person's own choice in Keep Awake's menu, beside the apps. */
const HOUR = "hour";

/** How long turning a radio on stays busy in this prototype (ms). */
const BUSY = 1200;

/** The tiles, a row at a time. */
const TILES: readonly (readonly QuickTileId[])[] = [
  ["wifi", "bluetooth"],
  ["focus", "night"],
  ["accessibility", "battery"],
  ["dark", "airplane"],
  ["recording", "awake"],
];

const NETWORKS: readonly Choice[] = [
  { id: "Home", label: "Home", note: "", icon: wifiHigh, isLocked: true },
  { id: "Studio 5G", label: "Studio 5G", note: "", icon: wifiHigh, isLocked: true },
  { id: "Café on Main", label: "Café on Main", note: "Open", icon: wifiLow },
  { id: "Neighbors", label: "Neighbors", note: "", icon: wifiLow, isLocked: true },
];

const DEVICES: readonly Choice[] = [
  { id: "headphones", label: "Ana's Headphones", note: "Connected, 80%", icon: headphones },
  { id: "keyboard", label: "Keyboard", note: "Connected", icon: keyboard },
  { id: "trackpad", label: "Trackpad", note: "Not Connected", icon: mouse },
];

const AIDS: readonly Choice[] = [
  { id: "zoom", label: "Zoom", note: "", icon: eye },
  { id: "contrast", label: "Increase Contrast", note: "", icon: contrast },
  { id: "motion", label: "Reduce Motion", note: "", icon: circleDot },
  { id: "reader", label: "Screen Reader", note: "", icon: speaker },
];

const POWER: readonly Choice[] = [
  { id: "automatic", label: "Automatic", note: "", icon: gauge },
  { id: "low", label: "Low Power", note: "Longer on battery, apps slower", icon: leaf },
];

const OUTPUTS: readonly Choice[] = [
  { id: "speakers", label: "Built-in Speakers", note: "", icon: speaker },
  { id: "display", label: "Studio Display", note: "", icon: monitor },
  { id: "headphones", label: "Ana's Headphones", note: "Bluetooth", icon: headphones },
];

//
// Props.
//

interface QuickControlsProps {
  readonly isDoNotDisturb: boolean;
  /** Still pictures: a menu open from the start. */
  readonly initialMenu?: QuickDetailKind;
  /** The apps that ask for the screen to stay on; none when not given. */
  readonly initialAwakeApps?: readonly AwakeApp[];
  readonly awakeLook?: AwakeLook;
  /** The first tile, where the focus goes when the column opens. */
  readonly tilesRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onDoNotDisturb: (isOn: boolean) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-2
`;

const Tiles = tiwi(Column)`
  gap-2
`;

const TileRow = tiwi(Row)`
  gap-2
`;

const Bars = tiwi(Column)`
  gap-2
  pt-1
`;

const SoundRow = tiwi(Row)`
  items-center
  gap-2
`;

// The volume's bar, taking what the output button leaves of the row.
const VolumeBox = tiwi.view`
  w-0
  grow
`;

const OutputButton = tiwi(Pressable)`
  flex
  items-center
  justify-center
  shrink-0
  size-9
  rounded-full
  bg-fill-2
  text-primary
  active:bg-fill-3

  focus-visible:ring-2
  ring-focus-ring
`;

//
// Component.
//

/** A setting's menu: turning it on or off, its choices with a check on what is chosen, and its
 *  page in Settings. The choices' second lines (a lock, "Connected") need a richer menu row
 *  than the kit has (kit/design/status-items.md, M3); they are left out until it exists. */
const menuOf = (d: Detail): MenuEntry[] => [
  ...(d.isOn === undefined ? [] : [{ value: "switch", label: d.isOn ? S.turnOff(d.title) : S.turnOn(d.title) }, { separator: true } as const]),
  ...(d.isOn === false ? [] : d.choices.map(c => ({ value: `choose:${c.id}`, label: c.label, icon: c.icon, isChecked: d.chosen.includes(c.id) }))),
  ...(d.isOn === false ? [] : [{ separator: true } as const]),
  { value: "settings", label: d.settings },
];

const pick = (d: Detail) => (value: string) => {
  if (value === "switch") {
    d.onSwitch(!d.isOn);
  } else if (value.startsWith("choose:")) {
    d.onChoose(value.slice("choose:".length));
  }
};

export const QuickControls: FC<QuickControlsProps> = props => {
  const { isDoNotDisturb, initialMenu, initialAwakeApps = [], awakeLook = "shared", tilesRef, testID, onDoNotDisturb } = props;
  const [wifi, setWifi] = useState<"on" | "off" | "busy">("on");
  const [network, setNetwork] = useState("Home");
  const [bluetooth, setBluetooth] = useState<"on" | "off" | "busy">("on");
  const [devices, setDevices] = useState<string[]>(["headphones", "keyboard"]);
  const [aids, setAids] = useState<string[]>([]);
  // The aids the accessibility tile turns back on (its press turns them all off, or back on).
  const [lastAids, setLastAids] = useState<string[]>(["zoom"]);
  const [power, setPower] = useState("automatic");
  const [isDark, setIsDark] = useState(true);
  const [isNightLight, setIsNightLight] = useState(false);
  const [isAirplane, setIsAirplane] = useState(false);
  const [isRecording, setIsRecording] = useState(false);
  const [isAwake, setIsAwake] = useState(false);
  const [awakeApps, setAwakeApps] = useState(initialAwakeApps);
  const [brightness, setBrightness] = useState(0.75);
  const [volume, setVolume] = useState(0.56);
  const [output, setOutput] = useState("speakers");

  // Turning a radio on: busy for a moment, then on.
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  useEffect(() => () => timers.current.forEach(clearTimeout), []);
  const turn = (set: (s: "on" | "off" | "busy") => void, isOn: boolean) => {
    if (!isOn) {
      set("off");
      return;
    }
    set("busy");
    timers.current.push(setTimeout(() => set("on"), BUSY));
  };

  const airplane = () => {
    const isOn = !isAirplane;
    setIsAirplane(isOn);
    if (isOn) {
      setWifi("off");
      setBluetooth("off");
    }
  };

  // The apps that keep the screen on. A press on their tile stops all of them; the next one allows
  // them again. On the shared tile it ends the person's own hour too.
  const isShared = awakeLook === "shared";
  const holding = awakeApps.filter(a => !a.isStopped);
  const names = holding.map(a => a.name);
  const isKeptOn = holding.length > 0;
  const stopAll = (isStopped: boolean) => setAwakeApps(was => was.map(a => ({ ...a, isStopped })));
  const toggleShared = () => {
    if (isKeptOn || isAwake) {
      stopAll(true);
      setIsAwake(false);
    } else if (awakeApps.length > 0) {
      stopAll(false);
    } else {
      setIsAwake(true);
    }
  };

  const onOff = (isOn: boolean, on: string = S.on) => (isOn ? on : S.off);
  const radio = (s: "on" | "off" | "busy", on: string): [QuickTileState, string] => (s === "busy" ? ["busy", S.turningOn] : [s, s === "on" ? on : S.off]);
  const [wifiState, wifiStatus] = radio(wifi, network);
  const [btState, btStatus] = radio(bluetooth, S.devices(devices.length));
  const toggle = (list: string[], id: string) => (list.includes(id) ? list.filter(x => x !== id) : [...list, id]);
  const details: Record<QuickDetailKind, Detail> = {
    wifi: {
      title: S.wifi, isOn: wifi !== "off", choices: NETWORKS, chosen: [network], settings: S.wifiSettings,
      onSwitch: isOn => turn(setWifi, isOn), onChoose: setNetwork,
    },
    bluetooth: {
      title: S.bluetooth, isOn: bluetooth !== "off", choices: DEVICES, chosen: devices, settings: S.bluetoothSettings,
      onSwitch: isOn => turn(setBluetooth, isOn), onChoose: id => setDevices(ds => toggle(ds, id)),
    },
    accessibility: {
      title: S.accessibility, isOn: undefined, choices: AIDS, chosen: aids, settings: S.accessibilitySettings,
      onSwitch: () => undefined, onChoose: id => setAids(as => toggle(as, id)),
    },
    battery: {
      title: S.batteryTitle, isOn: undefined, choices: POWER, chosen: [power], settings: S.batterySettings,
      onSwitch: () => undefined, onChoose: setPower,
    },
    output: {
      title: S.output, isOn: undefined, choices: OUTPUTS, chosen: [output], settings: S.soundSettings,
      onSwitch: () => undefined, onChoose: setOutput,
    },
    awake: {
      title: isShared ? S.keepAwake : S.keptOn, isOn: undefined, settings: S.displaySettings,
      choices: [
        ...(isShared ? [{ id: HOUR, label: S.forAnHour, note: "", icon: clock }] : []),
        ...awakeApps.map(a => ({ id: a.id, label: a.name, note: "", icon: appWindow })),
      ],
      chosen: [...(isAwake ? [HOUR] : []), ...holding.map(a => a.id)],
      onSwitch: () => undefined,
      onChoose: id => (id === HOUR ? setIsAwake(!isAwake) : setAwakeApps(was => was.map(a => (a.id === id ? { ...a, isStopped: !a.isStopped } : a)))),
    },
  };
  // The menus' entries, made again only when what they show changes (an open menu keeps its rows).
  const menus = useMemo(
    () => ({
      wifi: menuOf(details.wifi), bluetooth: menuOf(details.bluetooth), accessibility: menuOf(details.accessibility),
      battery: menuOf(details.battery), output: menuOf(details.output), awake: menuOf(details.awake),
    }),
    [wifi, network, bluetooth, devices, aids, power, output, awakeApps, isAwake, isShared],
  );
  const tiles: Record<QuickTileId, Tile> = {
    wifi: { label: S.wifi, status: wifiStatus, icon: wifiIcon, state: wifiState, detail: "wifi", onToggle: () => turn(setWifi, wifi === "off") },
    bluetooth: { label: S.bluetooth, status: btStatus, icon: bluetoothIcon, state: btState, detail: "bluetooth", onToggle: () => turn(setBluetooth, bluetooth === "off") },
    focus: { label: S.doNotDisturb, status: onOff(isDoNotDisturb), icon: moon, state: isDoNotDisturb ? "on" : "off", onToggle: () => onDoNotDisturb(!isDoNotDisturb) },
    night: { label: S.nightLight, status: onOff(isNightLight, S.untilMorning), icon: sunset, state: isNightLight ? "on" : "off", onToggle: () => setIsNightLight(!isNightLight) },
    accessibility: {
      label: S.accessibility, status: aids.length ? AIDS.filter(a => aids.includes(a.id)).map(a => a.label).join(", ") : S.off, icon: accessibilityIcon,
      state: aids.length ? "on" : "off", detail: "accessibility", onToggle: () => (aids.length ? (setLastAids(aids), setAids([])) : setAids(lastAids)),
    },
    dark: { label: S.dark, status: onOff(isDark), icon: contrast, state: isDark ? "on" : "off", onToggle: () => setIsDark(!isDark) },
    airplane: { label: S.airplane, status: onOff(isAirplane), icon: plane, state: isAirplane ? "on" : "off", onToggle: airplane },
    recording: { label: S.recording, status: onOff(isRecording, S.recordingNow), icon: circleDot, state: isRecording ? "on" : "off", onToggle: () => setIsRecording(!isRecording) },
    awake: isShared ? {
      label: S.keepAwake, status: isKeptOn ? S.awakeBy(names) : onOff(isAwake, S.forAnHour), icon: coffee, state: isKeptOn || isAwake ? "on" : "off",
      detail: awakeApps.length > 0 ? "awake" : undefined, onToggle: toggleShared,
    } : { label: S.keepAwake, status: onOff(isAwake, S.forAnHour), icon: coffee, state: isAwake ? "on" : "off", onToggle: () => setIsAwake(!isAwake) },
    keptOn: {
      label: S.keptOn, status: isKeptOn ? names.join(", ") : S.stopped(awakeApps.map(a => a.name)), icon: monitor, state: isKeptOn ? "on" : "off",
      detail: awakeApps.length > 1 ? "awake" : undefined, onToggle: () => stopAll(isKeptOn),
    },
    battery: {
      label: S.lowPower, status: S.battery, icon: power === "low" ? leaf : batteryMedium, filledIcon: power === "low" ? undefined : batteryLevel(82, false), state: power === "low" ? "on" : "off", detail: "battery",
      onToggle: () => setPower(power === "low" ? "automatic" : "low"),
    },
  };
  const tile = (id: QuickTileId) => {
    const t = tiles[id];
    return (
      <QuickTile
        key={id}
        label={t.label}
        status={t.status}
        icon={t.icon}
        filledIcon={t.filledIcon}
        state={t.state}
        toggleRef={id === "wifi" ? tilesRef : undefined}
        menuLabel={t.detail ? S.optionsOf(t.label) : undefined}
        menu={t.detail ? menus[t.detail] : undefined}
        isMenuInitiallyOpen={t.detail !== undefined && t.detail === initialMenu}
        testID={`${testID}-${id}`}
        onToggle={t.onToggle}
        onMenu={t.detail ? pick(details[t.detail]) : undefined}
      />
    );
  };
  const out = OUTPUTS.find(o => o.id === output)!;

  return (
    <Layout role="group" aria-label={S.controlCenter} testID={testID}>
      <Tiles role="group" aria-label={S.tiles} focusGroup testID={`${testID}-tiles`}>
        {TILES.map(row => <TileRow key={row.join("-")} role="none">{row.map(tile)}</TileRow>)}
      </Tiles>
      <Bars role="none">
        <LevelBar label={S.brightness} icon={sunDim} value={brightness} testID={`${testID}-brightness`} onChange={setBrightness} />
        <SoundRow role="none">
          <VolumeBox role="none">
            <LevelBar label={S.volume} icon={volume2} value={volume} testID={`${testID}-volume`} onChange={setVolume} />
          </VolumeBox>
          <Menu
            label={S.output}
            entries={menus.output}
            align="end"
            isInitiallyOpen={initialMenu === "output"}
            testID={`${testID}-output`}
            trigger={
              <OutputButton label={S.outputOf(out.label)}>
                <Icon icon={out.icon} size={16} stroke={1.75} />
              </OutputButton>
            }
            onAction={pick(details.output)}
          />
        </SoundRow>
      </Bars>
      {!isShared && awakeApps.length > 0 ? <TileRow role="none">{tile("keptOn")}</TileRow> : null}
    </Layout>
  );
};
