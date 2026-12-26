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
// it (Wi-Fi, Bluetooth, accessibility, the battery, the output) opens its detail in place of the
// tiles, in the column: the setting's switch, a list to choose from, the page in Settings, and a
// way back. Three layouts are put to the owner:
//
// - `pairs` (proposed): two columns of wide tiles, each with its name and its state line.
// - `round`: Wi-Fi and Bluetooth as wide tiles over two rows of round toggles with their names.
// - `sizes`: tiles of two sizes on a grid of four: wide ones for what has a state line or a
//   detail, squares with the icon alone for the rest.
//
// The keyboard: the tiles are one stop of Tab and the arrows move among them (a focus group);
// Space toggles a tile, and its chevron, the next stop of the arrows, opens its detail. In a
// detail the focus starts on its way back; Escape or the way back returns to the tiles, the focus
// on what opened it. The bars are sliders: the arrows move them by 5%. Turning Wi-Fi or Bluetooth
// on passes through a busy state ("Turning On…") for a moment, as the real thing will. Every value
// is made up; nothing reaches the system.
import { useEffect, useRef, useState, type FC, type RefObject } from "react";
import { tiwi } from "@rouge-kit/style";
import { native, type HostNode } from "@rouge-kit/react";
import type { Icon as IconData } from "@rouge-kit/icons";
import {
  accessibility as accessibilityIcon, appWindow, batteryMedium, bluetooth as bluetoothIcon, check, chevronLeft, circleDot, clock, coffee, contrast, eye, gauge,
  headphones, keyboard, leaf, lock, monitor, moon, mouse, plane, speaker, sunDim, sunset, volume2, wifi as wifiIcon, wifiHigh, wifiLow,
} from "@rouge-kit/icons";
import { Button, Column, Icon, Pressable, Row, Switch } from "@rouge-kit/components";
import { LevelBar } from "./levelBar.tsx";
import { QuickTile, type QuickTileShape, type QuickTileState } from "./quickTile.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

export type QuickControlsLayout = "pairs" | "round" | "sizes";

/** A detail, opened in the column in place of the tiles. */
export type QuickDetailKind = "wifi" | "bluetooth" | "accessibility" | "battery" | "output" | "awake";

export type QuickTileId = "wifi" | "bluetooth" | "focus" | "night" | "accessibility" | "dark" | "airplane" | "recording" | "awake" | "battery" | "keptOn";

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
  /** The setting's switch in the header; none where there is nothing to turn off. */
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

/** The person's own choice in Keep Awake's detail, beside the apps. */
const HOUR = "hour";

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
  readonly isDoNotDisturb: boolean;
  /** Still pictures: a detail open from the start. */
  readonly initialDetail?: QuickDetailKind;
  /** Still pictures: tiles drawn in a given state (unavailable, busy) whatever their setting. */
  readonly forcedStates?: Partial<Record<QuickTileId, QuickTileState>>;
  /** The apps that ask for the screen to stay on; none when not given. */
  readonly initialAwakeApps?: readonly AwakeApp[];
  readonly awakeLook?: AwakeLook;
  /** The first tile, where the focus goes when the column opens on its controls (the Control
   *  Center's item). */
  readonly tilesRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onDoNotDisturb: (isOn: boolean) => void;
}

interface QuickControlsDetailProps {
  readonly detail: Detail;
  readonly backRef: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onBack: () => void;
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

const DetailBox = tiwi(Column)`
  gap-1
`;

const DetailHeader = tiwi(Row)`
  items-center
  gap-1
  h-9
  pe-1
`;

const Back = tiwi(Pressable)`
  flex
  items-center
  justify-center
  size-8
  rounded-lg
  corner-continuous
  active:bg-fill-2

  focus-visible:ring-2
  ring-focus-ring
`;

const DetailTitle = tiwi.text`
  grow
  text-sm
  font-semibold
`;

const Choices = tiwi(Column)`
  gap-0.5
`;

const ChoiceRow = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  gap-2.5
  h-10
  px-2
  rounded-xl
  corner-continuous
  active:bg-fill-2

  focus-visible:ring-2
  ring-focus-ring
`;

const ChoiceIcon = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-7
  rounded-full

  ${{
    look: {
      chosen: `
        bg-accent
        text-accent-ink
      `,
      plain: `
        bg-fill-2
        text-primary
      `,
    },
  }}
`;

const ChoiceTexts = tiwi(Column)`
  grow
  shrink
  min-w-0
`;

const ChoiceName = tiwi.text`
  text-xs
  truncate
`;

const ChoiceNote = tiwi.text`
  text-[11px]
  leading-[14px]
  text-secondary
  truncate
`;

const Mark = tiwi(Row)`
  items-center
  shrink-0
  gap-1.5
  text-secondary
`;

const DetailFooter = tiwi(Row)`
  pt-1
  ps-1
`;

//
// Component.
//

/** A detail in place of the tiles: a way back with its title, the setting's switch, the choices,
 *  and the setting's page in Settings. */
const QuickControlsDetail: FC<QuickControlsDetailProps> = props => {
  const { detail, backRef, testID, onBack } = props;
  const { title, isOn, choices, chosen, settings, onSwitch, onChoose } = detail;

  return (
    <DetailBox role="group" aria-label={title} keys={["Escape"]} onKeyDown={() => onBack()} testID={testID}>
      <DetailHeader role="none">
        <Back ref={backRef} label={S.back(title)} testID={`${testID}-back`} onPress={onBack}>
          <Icon icon={chevronLeft} size={16} stroke={2} />
        </Back>
        <DetailTitle role="heading">{title}</DetailTitle>
        {isOn === undefined ? null : <Switch label={title} isChecked={isOn} size="small" testID={`${testID}-switch`} onChange={onSwitch} />}
      </DetailHeader>
      {isOn === false ? null : (
        <Choices role="list" aria-label={title}>
          {choices.map(c => {
            const isChosen = chosen.includes(c.id);
            return (
              <ChoiceRow key={c.id} label={c.note ? `${c.label}, ${c.note}` : c.label} isPressed={isChosen} testID={`${testID}-${c.id}`} onPress={() => onChoose(c.id)}>
                <ChoiceIcon role="none" $look={isChosen ? "chosen" : "plain"}><Icon icon={c.icon} size={14} stroke={2} /></ChoiceIcon>
                <ChoiceTexts role="none">
                  <ChoiceName>{c.label}</ChoiceName>
                  {c.note ? <ChoiceNote>{c.note}</ChoiceNote> : null}
                </ChoiceTexts>
                <Mark role="none">
                  {c.isLocked ? <Icon icon={lock} size={12} stroke={2} /> : null}
                  {isChosen ? <Icon icon={check} size={14} stroke={2.25} /> : null}
                </Mark>
              </ChoiceRow>
            );
          })}
        </Choices>
      )}
      <DetailFooter role="none">
        <Button size="small" variant="light" testID={`${testID}-settings`}>{settings}</Button>
      </DetailFooter>
    </DetailBox>
  );
};

export const QuickControls: FC<QuickControlsProps> = props => {
  const { layout, isDoNotDisturb, initialDetail, forcedStates, initialAwakeApps = [], awakeLook = "shared", tilesRef, testID, onDoNotDisturb } = props;
  const [wifi, setWifi] = useState<"on" | "off" | "busy">("on");
  const [network, setNetwork] = useState("Home");
  const [bluetooth, setBluetooth] = useState<"on" | "off" | "busy">("on");
  const [devices, setDevices] = useState<string[]>(["headphones", "keyboard"]);
  const [aids, setAids] = useState<string[]>([]);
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
  const [detail, setDetail] = useState<QuickDetailKind | undefined>(initialDetail);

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

  // The focus: into a detail when it opens (its way back), and back to what opened it (a tile's
  // chevron, the output button) when it closes.
  const backRef = useRef<HostNode | null>(null);
  const openers: Record<QuickDetailKind, RefObject<HostNode | null>> = {
    wifi: useRef<HostNode | null>(null),
    bluetooth: useRef<HostNode | null>(null),
    accessibility: useRef<HostNode | null>(null),
    battery: useRef<HostNode | null>(null),
    output: useRef<HostNode | null>(null),
    awake: useRef<HostNode | null>(null),
  };
  const [focusTo, setFocusTo] = useState<"back" | QuickDetailKind | undefined>(undefined);
  useEffect(() => {
    const target = focusTo === "back" ? backRef.current : focusTo ? openers[focusTo].current : null;
    if (target) {
      native.focus(target);
      setFocusTo(undefined);
    }
  }, [focusTo, detail]);
  const open = (d: QuickDetailKind) => { setDetail(d); setFocusTo("back"); };
  const back = () => { setFocusTo(detail); setDetail(undefined); };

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
  const tiles: Record<QuickTileId, Tile> = {
    wifi: { label: S.wifi, status: wifiStatus, icon: wifiIcon, state: wifiState, detail: "wifi", onToggle: () => turn(setWifi, wifi === "off") },
    bluetooth: { label: S.bluetooth, status: btStatus, icon: bluetoothIcon, state: btState, detail: "bluetooth", onToggle: () => turn(setBluetooth, bluetooth === "off") },
    focus: { label: S.doNotDisturb, status: onOff(isDoNotDisturb), icon: moon, state: isDoNotDisturb ? "on" : "off", onToggle: () => onDoNotDisturb(!isDoNotDisturb) },
    night: { label: S.nightLight, status: onOff(isNightLight, S.untilMorning), icon: sunset, state: isNightLight ? "on" : "off", onToggle: () => setIsNightLight(!isNightLight) },
    accessibility: {
      label: S.accessibility, status: aids.length ? AIDS.filter(a => aids.includes(a.id)).map(a => a.label).join(", ") : S.off, icon: accessibilityIcon,
      state: aids.length ? "on" : "off", detail: "accessibility", onToggle: () => open("accessibility"),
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
      label: S.lowPower, status: S.battery, icon: power === "low" ? leaf : batteryMedium, state: power === "low" ? "on" : "off", detail: "battery",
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
        shape={shape}
        state={forcedStates?.[id] ?? t.state}
        toggleRef={id === "wifi" ? tilesRef : undefined}
        detailLabel={t.detail ? S.detailOf(t.label) : undefined}
        detailRef={t.detail ? openers[t.detail] : undefined}
        testID={`${testID}-${id}`}
        onToggle={t.onToggle}
        onDetail={t.detail ? () => open(t.detail!) : undefined}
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
        ...awakeApps.map(a => ({ id: a.id, label: a.name, note: a.isStopped ? S.stoppedUntilQuit : S.keepsScreenOn, icon: appWindow })),
      ],
      chosen: [...(isAwake ? [HOUR] : []), ...holding.map(a => a.id)],
      onSwitch: () => undefined,
      onChoose: id => (id === HOUR ? setIsAwake(!isAwake) : setAwakeApps(was => was.map(a => (a.id === id ? { ...a, isStopped: !a.isStopped } : a)))),
    },
  };
  const out = OUTPUTS.find(o => o.id === output)!;

  return (
    <Layout role="group" aria-label={S.controlCenter} testID={testID}>
      {detail ? (
        <QuickControlsDetail detail={details[detail]} backRef={backRef} testID={`${testID}-detail`} onBack={back} />
      ) : (
        <>
          <Tiles role="group" aria-label={S.tiles} focusGroup testID={`${testID}-tiles`}>
            {grid}
          </Tiles>
          <Bars role="none">
            <LevelBar label={S.brightness} icon={sunDim} value={brightness} testID={`${testID}-brightness`} onChange={setBrightness} />
            <SoundRow role="none">
              <VolumeBox role="none">
                <LevelBar label={S.volume} icon={volume2} value={volume} testID={`${testID}-volume`} onChange={setVolume} />
              </VolumeBox>
              <OutputButton ref={openers.output} label={S.outputOf(out.label)} popup="dialog" testID={`${testID}-output`} onPress={() => open("output")}>
                <Icon icon={out.icon} size={16} stroke={1.75} />
              </OutputButton>
            </SoundRow>
          </Bars>
          {!isShared && awakeApps.length > 0 ? wide(["keptOn"]) : null}
        </>
      )}
    </Layout>
  );
};
