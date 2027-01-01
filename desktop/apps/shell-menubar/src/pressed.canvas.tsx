// The bar with every item it can have, each held in its pressed look with no pointer (T2745), so that
// the shapes can be seen beside each other: on the MacBook Air's screen at 1.75 (1463 points wide) and
// at 1280 points. "Today" is the bar as it was before, drawn again here with its old spaces, since the
// bar's own components have the new ones. Every value is made up.
import type { FC } from "react";
import { entry, runNow } from "@rouge-kit/canvas";
import { Icon, Preview, type ForcedState } from "@rouge-kit/components";
import { batteryLevel, bellOff, bluetooth, gamepad2, mic, volume2, wifi, type Icon as IconData } from "@rouge-kit/icons";
import { decodedImage, fake, Fakes, type DecodedImage, type Fake } from "@rouge-kit/react";
import { bluetoothFixture, fixtureHeadphones } from "@rouge-kit/shell-controls/bluetoothFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { useDesktopEdge } from "@rouge-kit/shell-controls/edge";
import { useSettingsRow } from "@rouge-kit/shell-controls/useSettingsRow";
import { soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { readAppMenuRows } from "@rouge-kit/system";
import { BarCenter } from "./barCenter.tsx";
import { PLAIN_BAR } from "./barShape.ts";
import { pictureOnBlack } from "./pictureOnBlack.ts";
import { TopBar } from "./topBar.tsx";
import { useAppMenus } from "./useAppMenus.ts";
import { useAppName } from "./useAppName.ts";
import { useAppNameMenu } from "./useAppNameMenu.ts";
import { useAppStatusIcons, type AppStatusIcon } from "./useAppStatusIcons.ts";
import { useBarCenter } from "./useBarCenter.ts";
import { useClock } from "./useClock.ts";
import { useDesktops } from "./useDesktops.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useGameMode } from "./useGameMode.ts";
import { useNowPlaying } from "./useNowPlaying.ts";
import { useNowPlayingLevels } from "./useNowPlayingLevels.ts";
import { useOpenPlayer } from "./useOpenPlayer.ts";
import { useRecording } from "./useRecording.ts";
import { useTyping } from "./useTyping.ts";

//
// Constants.
//

const SIDE = 48;
const NOW = runNow(Date.UTC(2026, 0, 14, 22, 40)).getTime();
const MENUS = ["File", "Edit", "View"];
const HELD: readonly ForcedState[] = ["press", "open"];

/** A disc, as an app's status icon. */
function disc([red, green, blue]: readonly [number, number, number]): DecodedImage | undefined {
  const rgba = new Uint8Array(SIDE * SIDE * 4);
  for (let y = 0; y < SIDE; y++) {
    for (let x = 0; x < SIDE; x++) {
      rgba.set([red, green, blue, Math.hypot(x - 23.5, y - 23.5) < 21 ? 255 : 0], (y * SIDE + x) * 4);
    }
  }
  const made = decodedImage(pictureOnBlack({ width: SIDE, height: SIDE, rgba }));
  return made.kind === "decoded" ? made.image : undefined;
}

const apps = (count: number): AppStatusIcon[] => Array.from({ length: count }, (_, i) =>
  ({ id: i + 1, appId: `org.example.App${i}`, name: `App ${i + 1}`, appIcon: undefined, picture: disc(i % 2 ? [60, 190, 110] : [42, 130, 246]), title: undefined, wantsAttention: false }));

/** Every item of the bar, by its key. */
const KEYS = [
  "menu-bar-system", "menu-bar-app-menu-name", "menu-bar-app-menu-1", "menu-bar-app-menu-2", "menu-bar-app-menu-3",
  "bar-now-playing-item", "menu-bar-recording", "menu-bar-app-rest", ...Array.from({ length: 11 }, (_, i) => `menu-bar-app-${i + 1}`),
  "menu-bar-game", "menu-bar-typing", "menu-bar-bluetooth", "menu-bar-wifi", "menu-bar-sound", "menu-bar-battery", "menu-bar-clock",
];
const EVERY_ONE: Readonly<Record<string, readonly ForcedState[]>> = Object.fromEntries(KEYS.map((key) => [key, HELD]));

const fakesOf = (appCount: number, isPlaying: boolean): readonly Fake[] => {
  const icons = apps(appCount);
  return [
    fake(useDesktops, () => ({ row: { all: [1, 2, 3], inSight: 1 }, go: () => undefined })),
    fake(useFocusedApp, () => ({ app: { appId: "com.rougeos.Tasks", title: "Tasks" } })),
    fake(useAppMenus, () => ({
      id: "canvas",
      titles: readAppMenuRows(MENUS.map((title, i) => ({ id: i + 1, title, isMenu: true }))),
      open: undefined,
      onOpenChange: () => undefined,
      choose: () => undefined,
    })),
    fake(useAppName, () => ({ name: "Tasks" })),
    fake(useAppNameMenu, () => ({ window: 1, isFullScreen: false, canQuit: true, onHide: () => undefined, onHideOthers: () => undefined, onShowAll: () => undefined, onQuit: () => undefined, onLeaveFullScreen: () => undefined })),
    fake(useClock, () => ({ now: NOW, offset: 0 })),
    fake(useDesktopEdge, () => ({
      isAvailable: true, isWanted: false, isIn: false, row: undefined, toggle: () => undefined, close: () => undefined,
      hear: () => undefined, openFrom: () => undefined, goIn: () => undefined, leave: () => undefined, keyboardLeft: () => undefined,
    })),
    fake(useBattery, () => ({ battery: { percentage: 82, state: "discharging", timeToEmpty: undefined, timeToFull: undefined } })),
    fake(useWifi, () => ({
      shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" }, isOn: true, cable: undefined, isHeldOff: false, rows: [], isBusy: false,
      failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined,
    })),
    fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones])),
    fake(useSound, () => soundFixture()),
    fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined })),
    fake(useTyping, () => ({ typing: { methods: [{ layout: "us", name: "English (US)" }, { typing: "korean" }], on: 0, plain: undefined }, choose: () => undefined })),
    fake(useGameMode, () => ({ game: { name: "Chess", icon: undefined, isOn: true, isStopped: false }, toggle: () => undefined })),
    fake(useRecording, () => ({ state: "recording", recorders: [], spoken: undefined })),
    fake(useAppStatusIcons, () => ({ icons })),
    fake(useDoNotDisturb, () => ({ isOn: true, set: () => undefined })),
    fake(useHasNewNotices, () => false),
    fake(useBarCenter, () => ({ change: undefined, isOverlayShown: false, isPanelBlocked: false, replacement: undefined })),
    fake(useNowPlaying, () => ({
      nowPlaying: isPlaying ? {
        player: 0, picture: undefined, title: "Harbor Lights", artist: "Ensemble Nord", source: "Music", appId: "org.example.Music", isPlaying: true, canPlay: true, canPause: true, canGoNext: true,
        canGoPrevious: true, canSeek: true, track: 0, length: 200, position: { seconds: 72, at: 0, rate: 0 },
      } : undefined,
      onPlayPause: () => undefined, onNext: () => undefined, onPrevious: () => undefined, onSeek: () => undefined,
    })),
    fake(useNowPlayingLevels, () => [0.35, 0.8, 0.55, 0.25]),
    fake(useOpenPlayer, () => ({ appName: "Music", onOpen: () => undefined })),
  ];
};

//
// Props.
//

interface ScreenProps {
  readonly width: number;
  readonly appCount: number;
  readonly isPlaying: boolean;
  readonly isHeld: boolean;
}

interface TodayProps {
  readonly width: number;
  readonly appCount: number;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
`;

const ScreenBox = tiwi.view`
  relative
  h-[44px]
  overflow-hidden
  bg-[#3d4a5c]
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

// Today's status: each item's shape reaches 8 pt into the space beside it, 12 pt apart.
const Old = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  h-7
  px-4
  gap-3
  bg-black
  text-white/90
`;

const OldShape = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-2
  -ms-2
  -me-2
  rounded-md
  corner-continuous
  bg-white/12
`;

const OldRecording = tiwi.view`
  flex
  flex-row
  items-center
  h-6
  px-1
  rounded-md
  corner-continuous
  bg-white/12
`;

const OldSign = tiwi.view`
  flex
  items-center
  justify-center
  w-6
  h-[18px]
  rounded-full
  bg-orange-500
`;

const OldTile = tiwi.view`
  size-[22px]
  flex
  items-center
  justify-center
  rounded-md
  corner-continuous
  bg-white/28
`;

const Disc = tiwi.view`
  size-3.5
  rounded-full
  bg-[#2a82f6]
`;

const Words = tiwi.text`
  min-w-[18px]
  text-center
  text-xs
  text-white/90
`;

//
// Component.
//

const Today: FC<TodayProps> = props => {
  const { width, appCount } = props;
  const glyphs: readonly (readonly [string, IconData])[] = [["game", gamepad2], ["bluetooth", bluetooth], ["wifi", wifi], ["sound", volume2]];
  return (
    <Old role="none" appearance="dark" style={{ w: width }}>
      <OldRecording role="none">
        <OldSign role="none"><Icon icon={mic} size={14} /></OldSign>
      </OldRecording>
      {appCount > 8 ? <OldShape role="none"><Words>{`+${appCount - 8}`}</Words></OldShape> : undefined}
      {Array.from({ length: Math.min(appCount, 8) }, (_, i) => <OldTile key={i} role="none"><Disc role="none" /></OldTile>)}
      <OldShape role="none"><Icon icon={glyphs[0]![1]} /></OldShape>
      <OldShape role="none"><Words>US</Words></OldShape>
      {glyphs.slice(1).map(([name, icon]) => <OldShape key={name} role="none"><Icon icon={icon} /></OldShape>)}
      <OldShape role="none"><Icon icon={batteryLevel(82, false)} isFilled /></OldShape>
      <Icon icon={bellOff} />
      <OldShape role="none"><Words>Wed Jan 14  10:40 PM</Words></OldShape>
    </Old>
  );
};

const Screen: FC<ScreenProps> = props => {
  const { width, appCount, isPlaying, isHeld } = props;
  return (
    <ScreenBox role="none" style={{ w: width }}>
      <Fakes fakes={fakesOf(appCount, isPlaying)}>
        <Preview forced={isHeld ? EVERY_ONE : {}}>
          <TopBar shape={PLAIN_BAR} />
          <BarCenter shape={PLAIN_BAR} />
        </Preview>
      </Fakes>
    </ScreenBox>
  );
};

//
// Entries.
//

/** The screens: what each shows is under its name. */
const SCREENS: readonly (readonly [label: string, width: number, appCount: number, isPlaying: boolean, isHeld: boolean])[] = [
  ["MacBook Air, 1463 points: every item held pressed, 8 apps and more, something playing", 1463, 11, true, true],
  ["1280 points: the same", 1280, 11, true, true],
  ["1280 points, at rest", 1280, 11, true, false],
  ["1280 points: two apps, nothing playing", 1280, 2, false, true],
];

export const PressedShapes = entry("Menu bar: pressed shapes (T2745)", () => (
  <Page>
    <Label>Today: the status, every item held pressed. The shapes of neighbors lie over each other.</Label>
    <Today width={1280} appCount={11} />
    <Today width={1280} appCount={2} />
    {SCREENS.map(([label, width, appCount, isPlaying, isHeld]) => (
      <Page key={label}>
        <Label>{label}</Label>
        <Screen width={width} appCount={appCount} isPlaying={isPlaying} isHeld={isHeld} />
      </Page>
    ))}
  </Page>
), { group: "Desktop/Menu bar", size: [1463 + 48, SCREENS.length * 70 + 110 + 48], padding: 24, background: "sunken" });
