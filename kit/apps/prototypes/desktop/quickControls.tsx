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
// Three layouts were put to the owner; A, `pairs`, is chosen (T193):
//
// - `pairs` (proposed): two columns of wide tiles, each with its name and its state line.
// - `round`: Wi-Fi and Bluetooth as wide tiles over two rows of round toggles with their names.
// - `sizes`: tiles of two sizes on a grid of four: wide ones for what has a state line or a
//   detail, squares with the icon alone for the rest.
//
// The keyboard: the tiles are one stop of Tab and the arrows move among them (a focus group);
// Space toggles a tile, and its chevron, the next stop of the arrows, opens its menu, which works
// as every menu does (the arrows, Return, Escape back to the chevron). The bars are sliders: the arrows move them by 5%. Turning Wi-Fi or Bluetooth
// on passes through a busy state ("Turning On…") for a moment, as the real thing will. Every value
// is made up; nothing reaches the system.
import { useEffect, useMemo, useRef, useState, type FC, type RefObject } from "react";
import { tiwi } from "@rouge-kit/style";
import type { HostNode } from "@rouge-kit/react";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import {
  accessibility as accessibilityIcon, batteryMedium, bluetooth as bluetoothIcon, circleDot, coffee, contrast, eye, gauge,
  headphones, keyboard, leaf, monitor, moon, mouse, plane, speaker, sunDim, sunset, volume2, wifi as wifiIcon, wifiHigh, wifiLow,
} from "@rouge-kit/icons";
import { Column, Icon, Menu, Pressable, Row, type MenuEntry } from "@rouge-kit/components";
import { LevelBar, type LevelBarLook } from "./levelBar.tsx";
import { QuickTile, type QuickTileShape, type QuickTileState } from "./quickTile.tsx";
import { strings } from "./strings.ts";
import { batteryGlyph, WIFI_FAN } from "./barGlyphs.ts";

//
// Types.
//

export type QuickControlsLayout = "pairs" | "round" | "sizes";

/** A setting's menu, opened by a tile's chevron or the output button. */
export type QuickDetailKind = "wifi" | "bluetooth" | "accessibility" | "battery" | "output";

export type QuickTileId = "wifi" | "bluetooth" | "focus" | "night" | "accessibility" | "dark" | "airplane" | "recording" | "awake" | "battery";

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

/** How long turning a radio on stays busy in this prototype (ms). */
const BUSY = 1200;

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
  readonly layout: QuickControlsLayout;
  /** How the brightness and volume bars look (levelBar.tsx). */
  readonly sliderLook: LevelBarLook;
  readonly isDoNotDisturb: boolean;
  /** Still pictures: a menu open from the start. */
  readonly initialMenu?: QuickDetailKind;
  /** Still pictures: tiles drawn in a given state (unavailable, busy) whatever their setting. */
  readonly forcedStates?: Partial<Record<QuickTileId, QuickTileState>>;
  /** The first tile, where the focus goes when the column opens on its controls (the Control
   *  Center's item). */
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

  ${{
    spread: `
      justify-between
      gap-0
      pt-1
    `,
  }}
`;

// A wide tile on the grid of four (`sizes`): two slots and the gap between them (the gap as its
// own width, the slots' share as twice a slot's, so it lines up with two squares below it).
const Span = tiwi(Row)`
  w-2
  grow-2
  min-w-0
`;

// An empty slot of the grid of four: no width of its own, a slot's share of the row.
const Slot = tiwi.view`
  w-0
  grow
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
  const { layout, sliderLook, isDoNotDisturb, initialMenu, forcedStates, tilesRef, testID, onDoNotDisturb } = props;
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
  };
  // The menus' entries, made again only when what they show changes (an open menu keeps its rows).
  const menus = useMemo(
    () => ({
      wifi: menuOf(details.wifi), bluetooth: menuOf(details.bluetooth), accessibility: menuOf(details.accessibility),
      battery: menuOf(details.battery), output: menuOf(details.output),
    }),
    [wifi, network, bluetooth, devices, aids, power, output],
  );
  const tiles: Record<QuickTileId, Tile> = {
    wifi: { label: S.wifi, status: wifiStatus, icon: wifiIcon, filledIcon: WIFI_FAN, state: wifiState, detail: "wifi", onToggle: () => turn(setWifi, wifi === "off") },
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
    awake: { label: S.keepAwake, status: onOff(isAwake, S.forAnHour), icon: coffee, state: isAwake ? "on" : "off", onToggle: () => setIsAwake(!isAwake) },
    battery: {
      label: S.lowPower, status: S.battery, icon: power === "low" ? leaf : batteryMedium, filledIcon: power === "low" ? undefined : batteryGlyph(82, false, 1.75), state: power === "low" ? "on" : "off", detail: "battery",
      onToggle: () => setPower(power === "low" ? "automatic" : "low"),
    },
  };
  const tile = (id: QuickTileId, shape: QuickTileShape) => {
    const t = tiles[id];
    return (
      <QuickTile
        key={id}
        label={t.label}
        status={t.status}
        icon={t.icon}
        filledIcon={t.filledIcon}
        shape={shape}
        state={forcedStates?.[id] ?? t.state}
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
  const wide = (ids: QuickTileId[]) => <TileRow key={ids.join("-")} role="none">{ids.map(id => tile(id, "wide"))}</TileRow>;
  const round = (ids: QuickTileId[]) => <TileRow key={ids.join("-")} role="none" $spread>{ids.map(id => tile(id, "round"))}</TileRow>;

  const grid = layout === "pairs" ? (
    <>
      {wide(["wifi", "bluetooth"])}
      {wide(["focus", "night"])}
      {wide(["accessibility", "battery"])}
      {wide(["dark", "airplane"])}
      {wide(["recording", "awake"])}
    </>
  ) : layout === "round" ? (
    <>
      {wide(["wifi", "bluetooth"])}
      {wide(["battery", "accessibility"])}
      {round(["focus", "night", "dark"])}
      {round(["airplane", "recording", "awake"])}
    </>
  ) : (
    <>
      {wide(["wifi", "bluetooth"])}
      <TileRow role="none">
        <Span role="none">{tile("battery", "wide")}</Span>
        {tile("focus", "square")}
        {tile("night", "square")}
      </TileRow>
      <TileRow role="none">
        <Span role="none">{tile("accessibility", "wide")}</Span>
        {tile("dark", "square")}
        {tile("airplane", "square")}
      </TileRow>
      <TileRow role="none">
        {tile("recording", "square")}
        {tile("awake", "square")}
        <Slot role="none" />
        <Slot role="none" />
      </TileRow>
    </>
  );

  const out = OUTPUTS.find(o => o.id === output)!;

  return (
    <Layout role="group" aria-label={S.controlCenter} testID={testID}>
      <Tiles role="group" aria-label={S.tiles} focusGroup testID={`${testID}-tiles`}>
        {grid}
      </Tiles>
      <Bars role="none">
        <LevelBar label={S.brightness} icon={sunDim} value={brightness} look={sliderLook} testID={`${testID}-brightness`} onChange={setBrightness} />
        <SoundRow role="none">
          <VolumeBox role="none">
            <LevelBar label={S.volume} icon={volume2} value={volume} look={sliderLook} testID={`${testID}-volume`} onChange={setVolume} />
          </VolumeBox>
          <Menu
            label={S.output}
            entries={menus.output}
            align="end"
            isInitiallyOpen={initialMenu === "output"}
            testID={`${testID}-output-menu`}
            trigger={
              <OutputButton label={S.outputOf(out.label)} testID={`${testID}-output`}>
                <Icon icon={out.icon} size={16} stroke={1.75} />
              </OutputButton>
            }
            onAction={pick(details.output)}
          />
        </SoundRow>
      </Bars>
    </Layout>
  );
};
