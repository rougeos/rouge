// The bars beside what plays, three ways on the same music (T2911): as they were before it, the
// proposal, and a calmer one. Each is the real component in the real bar, and large beside it. The
// numbers are what the helper's own code wrote for sound made for this (levels_fixture.rs); no
// sound is played.
import { useEffect, useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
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
import { BarCenter } from "./barCenter.tsx";
import { PLAIN_BAR } from "./barShape.ts";
import { NowPlayingLevels } from "./nowPlayingLevels.tsx";
import { CALM, CALMER, LENGTH, PARTS, TODAY, type Lines } from "./nowPlayingLevels.fixture.ts";
import { TopBar } from "./topBar.tsx";
import { useAppMenus } from "./useAppMenus.ts";
import { useAppName } from "./useAppName.ts";
import { useAppNameMenu } from "./useAppNameMenu.ts";
import { useAppStatusIcons } from "./useAppStatusIcons.ts";
import { useBarCenter } from "./useBarCenter.ts";
import { useClock } from "./useClock.ts";
import { useDesktops } from "./useDesktops.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useGameMode } from "./useGameMode.ts";
import { useNowPlaying } from "./useNowPlaying.ts";
import { useLevelsGlide, useNowPlayingLevels, GLIDE, type LevelsGlide } from "./useNowPlayingLevels.ts";
import { useRecording } from "./useRecording.ts";
import { useTyping } from "./useTyping.ts";

//
// Constants.
//

const NOW = Date.UTC(2026, 0, 14, 22, 40);
const SILENT = [0, 0, 0, 0];

interface Way {
  readonly label: string;
  readonly lines: Lines;
  readonly glide: LevelsGlide | undefined;
}

const WAYS: readonly Way[] = [
  { label: "A. Today: 25 readings a second, each a step", lines: TODAY, glide: undefined },
  { label: "B. Recommended: 12 to 15 readings, gliding, a calmer range", lines: CALM, glide: GLIDE },
  { label: "C. Calmer still: a wider range and a slower glide", lines: CALMER, glide: { rise: 70, fall: 200 } },
];

/** Where in the music it is, in milliseconds: one clock, so that all hear the same. */
const place = () => performance.now() % LENGTH;

/** The last line at `at`, and how long until the next. */
function read(lines: Lines, at: number): { bands: readonly number[]; wait: number } {
  const next = lines.findIndex(line => line[0] > at);
  return {
    bands: lines[(next < 0 ? lines.length : next) - 1]?.[1] ?? SILENT,
    wait: (next < 0 ? LENGTH : (lines[next]?.[0] ?? LENGTH)) - at,
  };
}

function useRecorded(lines: Lines, isPlaying: boolean): readonly number[] {
  const [bands, setBands] = useState(() => read(lines, place()).bands);
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout>;
    const tell = () => {
      const now = read(lines, place());
      setBands(now.bands);
      timer = setTimeout(tell, Math.max(4, now.wait));
    };
    tell();
    return () => clearTimeout(timer);
  }, [lines]);
  return isPlaying ? bands : SILENT;
}

const fakesOf = (way: Way, isPlaying: boolean): readonly Fake[] => [
  fake(useNowPlayingLevels, () => useRecorded(way.lines, isPlaying)),
  fake(useLevelsGlide, () => way.glide),
  fake(useNowPlaying, () => ({
    nowPlaying: {
      title: "Harbor Lights", artist: "Ensemble Nord", source: "Music", isPlaying, canPlay: true, canPause: true, canGoNext: true,
      canGoPrevious: true, canSeek: true, track: 0, length: 200, position: { seconds: 72, at: 0, rate: 0 },
    },
    onPlayPause: () => undefined, onNext: () => undefined, onPrevious: () => undefined, onSeek: () => undefined,
  })),
  fake(useDesktops, () => ({ row: { all: [1], inSight: 1 }, go: () => undefined })),
  fake(useFocusedApp, () => ({ app: { appId: "com.rougeos.Tasks", title: "Tasks" } })),
  fake(useAppMenus, () => ({ id: "canvas", titles: [], open: undefined, onOpenChange: () => undefined, choose: () => undefined })),
  fake(useAppName, () => ({ name: "Tasks" })),
  fake(useAppNameMenu, () => ({ window: 1, isFullScreen: false, canQuit: true, onHide: () => undefined, onHideOthers: () => undefined, onShowAll: () => undefined, onQuit: () => undefined, onLeaveFullScreen: () => undefined })),
  fake(useClock, () => ({ now: NOW, offset: 0 })),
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
  fake(useSettingsRow, () => ({ isOffered: true, open: () => undefined })),
  fake(useTyping, () => ({ typing: undefined, choose: () => undefined })),
  fake(useGameMode, () => ({ game: undefined, toggle: () => undefined })),
  fake(useRecording, () => ({ state: "quiet", recorders: [], spoken: undefined })),
  fake(useAppStatusIcons, () => ({ icons: [] })),
  fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
  fake(useHasNewNotices, () => false),
  fake(useBarCenter, () => ({ change: undefined, isOverlayShown: false, isPanelBlocked: false, replacement: undefined })),
];

//
// Props.
//

interface WayRowProps {
  readonly way: Way;
  readonly isPlaying: boolean;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-4
`;

const Title = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
`;

const Large = tiwi.view`
  flex
  items-center
  justify-center
  w-[180px]
  h-[120px]
  rounded-lg
  bg-black
`;

const Scaled = tiwi.view`
  scale-[7]
`;

const ScreenBox = tiwi.view`
  relative
  w-[900px]
  h-[36px]
  overflow-hidden
  bg-[#3d4a5c]
`;

//
// Component.
//

const WayRow: FC<WayRowProps> = props => {
  const { way, isPlaying } = props;
  return (
    <Fakes fakes={fakesOf(way, isPlaying)}>
      <Title>{way.label}</Title>
      <Line role="none">
        <Large role="none">
          <Scaled role="none">
            <NowPlayingLevels isPlaying={isPlaying} isSeen />
          </Scaled>
        </Large>
        <ScreenBox role="none">
          <TopBar shape={PLAIN_BAR} />
          <BarCenter shape={PLAIN_BAR} />
        </ScreenBox>
      </Line>
    </Fakes>
  );
};

const Part: FC = () => {
  const [at, setAt] = useState(place);
  useEffect(() => {
    const timer = setInterval(() => setAt(place()), 500);
    return () => clearInterval(timer);
  }, []);
  const name = [...PARTS].reverse().find(part => part[0] <= at)?.[1] ?? "";

  return <Title>{`The music now: ${name}`}</Title>;
};

//
// Entries.
//

export const LiveLevels = entry("Menu bar: live levels (T2911)", () => {
  const k = useKnobs({ music: knob<string>("playing", ["playing", "paused"]) });

  return (
    <Page>
      <Part />
      {WAYS.map(way => <WayRow key={way.label} way={way} isPlaying={k.music === "playing"} />)}
    </Page>
  );
}, { group: "Desktop/Menu bar", size: [1140, 520], padding: 24, background: "sunken" });
