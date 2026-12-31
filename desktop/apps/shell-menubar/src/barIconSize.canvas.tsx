// The design round on the size of the menu bar's icons (T2979): the bar as shipped over four larger
// sizes, the same made-up content in each, on a dark and on a light wallpaper (topBar.canvas.tsx's).
// Preview only, and removed once the size is chosen.
import type { FC } from "react";
import { entry, runNow } from "@rouge-kit/canvas";
import { IconContext, Preview } from "@rouge-kit/components";
import { decodedImage, fake, Fakes, type DecodedImage, type Fake } from "@rouge-kit/react";
import { bluetoothFixture, fixtureHeadphones } from "@rouge-kit/shell-controls/bluetoothFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { useDesktopEdge } from "@rouge-kit/shell-controls/edge";
import { soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { readAppMenuRows } from "@rouge-kit/system";
import { BarCenter } from "./barCenter.tsx";
import { BarIconTrialContext } from "./barIconTrial.ts";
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
import { useNowPlaying } from "./useNowPlaying.ts";
import { useNowPlayingLevels } from "./useNowPlayingLevels.ts";
import { useOpenPlayer } from "./useOpenPlayer.ts";
import { useRecording } from "./useRecording.ts";

//
// Constants.
//

const WIDTH = 1200;
const PICTURE_SIDE = 48;
const NOW = runNow(Date.UTC(2026, 0, 15, 16, 40)).getTime();
const MENUS = ["File", "Edit", "View"];

/** A status icon as an app sends one: a disc, or bars like a signal's. */
function drawn(shape: "disc" | "bars", [red, green, blue]: readonly [number, number, number]): DecodedImage | undefined {
  const rgba = new Uint8Array(PICTURE_SIDE * PICTURE_SIDE * 4);
  for (let y = 0; y < PICTURE_SIDE; y++) {
    for (let x = 0; x < PICTURE_SIDE; x++) {
      const isIn = shape === "disc"
        ? Math.hypot(x - 23.5, y - 23.5) < 21
        : x % 12 < 8 && PICTURE_SIDE - y < 10 + Math.floor(x / 12) * 11;
      rgba.set([red, green, blue, isIn ? 255 : 0], (y * PICTURE_SIDE + x) * 4);
    }
  }
  const made = decodedImage(pictureOnBlack({ width: PICTURE_SIDE, height: PICTURE_SIDE, rgba }));
  return made.kind === "decoded" ? made.image : undefined;
}

const APP_ICONS: readonly AppStatusIcon[] = [
  { id: 1, appId: "org.example.Chat", name: "Harbor Chat", appIcon: undefined, picture: drawn("disc", [42, 130, 246]), title: undefined, wantsAttention: false },
  { id: 2, appId: "org.example.Signal", name: "Signal Meter", appIcon: undefined, picture: drawn("bars", [250, 250, 250]), title: undefined, wantsAttention: false },
];

/** The sizes compared. Today's has no number, so it is the shipped bar. The stroke (in units of the
 *  icon's 24 unit grid) keeps a line about as heavy as today's, 1.75 at 16 pt: 1.17 pt. */
const CHOICES: readonly { readonly caption: string; readonly side: number | undefined; readonly stroke: number }[] = [
  { caption: "Today: 16 pt", side: undefined, stroke: 1.75 },
  { caption: "17 pt", side: 17, stroke: 1.65 },
  { caption: "18 pt", side: 18, stroke: 1.6 },
  { caption: "19 pt", side: 19, stroke: 1.5 },
  { caption: "20 pt", side: 20, stroke: 1.45 },
];

const WALLPAPERS = ["dark", "light"] as const;

const FAKES: readonly Fake[] = [
  fake(useDesktops, () => ({ row: { all: [1], inSight: 1 }, go: () => undefined })),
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
  // The clock is a button that opens the Control Center.
  fake(useDesktopEdge, () => ({
    isAvailable: true, isWanted: false, isIn: false, row: undefined, toggle: () => undefined, close: () => undefined,
    hear: () => undefined, openFrom: () => undefined, goIn: () => undefined, leave: () => undefined, keyboardLeft: () => undefined,
  })),
  fake(useBattery, () => ({ battery: { percentage: 82, state: "discharging", timeToEmpty: undefined, timeToFull: undefined } })),
  fake(useWifi, () => ({
    shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" }, isOn: true, rows: [], isBusy: false,
    failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined,
  })),
  fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones])),
  fake(useSound, () => soundFixture()),
  fake(useRecording, () => ({ state: "recording", recorders: [], spoken: undefined })),
  fake(useAppStatusIcons, () => ({ icons: APP_ICONS })),
  fake(useDoNotDisturb, () => ({ isOn: true, set: () => undefined })),
  fake(useHasNewNotices, () => false),
  fake(useBarCenter, () => ({ change: undefined, isOverlayShown: false, isPanelBlocked: false, replacement: undefined })),
  fake(useNowPlaying, () => ({
    nowPlaying: {
      player: 0, picture: undefined, title: "Harbor Lights", artist: "Ensemble Nord", source: "Music", appId: "org.example.Music", isPlaying: true, canPlay: true, canPause: true, canGoNext: true,
      canGoPrevious: true, canSeek: true, track: 0, length: 200, position: { seconds: 72, at: 0, rate: 0 },
    },
    onPlayPause: () => undefined, onNext: () => undefined, onPrevious: () => undefined, onSeek: () => undefined,
  })),
  fake(useNowPlayingLevels, () => [0.35, 0.8, 0.55, 0.25]),
  fake(useOpenPlayer, () => ({ appName: "Music", onOpen: () => undefined })),
];

//
// Props.
//

interface BarProps {
  readonly side: number | undefined;
  readonly stroke: number;
  readonly wallpaper: (typeof WALLPAPERS)[number];
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-1
`;

const Label = tiwi.text`
  mt-2
  text-xs
  font-semibold
  text-primary
`;

const ScreenBox = tiwi.view`
  relative
  flex
  flex-col
  h-[52px]
  overflow-hidden
  bg-black
`;

const Area = tiwi.view`
  shrink-0
  h-[40px]
  rounded-[16px]
  corner-continuous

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

//
// Component.
//

const Bar: FC<BarProps> = props => {
  const { side, stroke, wallpaper } = props;

  return (
    <IconContext.Provider value={{ size: side ?? 16, stroke }}>
      <BarIconTrialContext.Provider value={side}>
        <ScreenBox role="none" style={{ w: WIDTH }}>
          <TopBar shape={PLAIN_BAR} />
          <Area role="none" $wallpaper={wallpaper} />
          <BarCenter shape={PLAIN_BAR} />
        </ScreenBox>
      </BarIconTrialContext.Provider>
    </IconContext.Provider>
  );
};

const Sizes: FC = () => (
  <Fakes fakes={FAKES}>
    <Preview>
      <Page>
        {WALLPAPERS.map(wallpaper => CHOICES.map(({ caption, side, stroke }) => (
          <Page key={`${wallpaper} ${caption}`}>
            <Label>{`${caption}, ${wallpaper} wallpaper`}</Label>
            <Bar side={side} stroke={stroke} wallpaper={wallpaper} />
          </Page>
        )))}
      </Page>
    </Preview>
  </Fakes>
);

//
// Entries.
//

export const BarIconSize = entry("Menu bar: icon size", () => <Sizes />, {
  group: "Desktop/Menu bar",
  size: [1248, 880],
  padding: 24,
});
