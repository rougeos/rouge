// DESIGN ROUND (T2915): the light edge of the black pills that come out of the bar, over dark and
// light grounds. The pills and the panel are the bar's own components, over made-up data; what changes
// between the options is their edge alone (PillRoundContext). Goes once the owner has chosen.
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { useEffect, useState, type FC, type ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs, runNow } from "@rouge-kit/canvas";
import { Button, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, Image, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { PillRoundContext, type PillRound } from "./barEdge.tsx";
import { NowPlayingExpanded } from "./nowPlayingExpanded.tsx";
import { NowPlayingNewSong } from "./nowPlayingNewSong.tsx";
import { NowPlayingPanel } from "./nowPlayingPanel.tsx";
import { NowPlayingPosition } from "./nowPlayingPosition.tsx";
import { OverlayContent } from "./overlayContent.tsx";
import { OverlayPill } from "./overlayPill.tsx";
import { OVERLAY_PILL, type SystemChange } from "./overlay.ts";
import { NOW_PLAYING_PANEL, type NowPlaying } from "./nowPlaying.ts";
import { useClock } from "./useClock.ts";
import { useNowPlayingLevels } from "./useNowPlayingLevels.ts";

//
// Types.
//

type Ground = "black" | "gray" | "photo" | "mid" | "light";
type Option = PillRound["rim"];
type Speed = "normal" | "slow";
type Step = "rest" | "panel" | "volume";

//
// Constants.
//

const GROUP = "Desktop/Menu bar/Pill edge";
const GROUNDS: Readonly<Record<Ground, string>> = { black: "Black", gray: "Dark grey", photo: "Dark picture", mid: "Mid tone", light: "Light" };
const GROUND_ORDER: readonly Ground[] = ["black", "gray", "photo", "mid", "light"];
const OPTION_LABELS: Readonly<Record<Option, string>> = {
  hairline: "A · hairline, white 20% (menus' edge) · recommended",
  point: "B · 1 point, white 20%",
  faint: "C · 1 point, white 10%",
  none: "Today · no edge",
};
const OPTIONS: readonly Option[] = ["hairline", "point", "faint", "none"];
const OPTION_SHORT = [{ value: "hairline" as const, label: "A" }, { value: "point" as const, label: "B" }, { value: "faint" as const, label: "C" }, { value: "none" as const, label: "Today" }];
const SPEEDS = [{ value: "normal" as const, label: "Normal Speed" }, { value: "slow" as const, label: "6× Slower" }];
const SLOW = 6;

const BAR = 28;
const CELL = 352;
const PANEL_H = BAR + NOW_PLAYING_PANEL.gap + NOW_PLAYING_PANEL.h + 14;
const PILL_H = BAR + OVERLAY_PILL.gap + OVERLAY_PILL.h + 14;

const PLAYING: NowPlaying = {
  title: "Northern Lines",
  artist: "Ensemble Nord",
  source: "Music",
  isPlaying: true,
  canPlay: true,
  canPause: true,
  canGoNext: true,
  canGoPrevious: true,
  canSeek: true,
  track: 0,
  length: 214,
  position: { seconds: 72, at: 0, rate: 0 },
};
const VOLUME: SystemChange = { kind: "volume", level: 9 / 16, isMuted: false };
const CHANGES: readonly SystemChange[] = [
  VOLUME,
  { kind: "brightness", level: 0.75 },
  { kind: "capsLock", isOn: true },
];
const FAKES: readonly Fake[] = [
  fake(useNowPlayingLevels, () => [0.35, 0.8, 0.55, 0.25]),
  fake(useClock, () => ({ now: runNow(Date.UTC(2026, 0, 15, 16, 40)).getTime(), offset: 0 })),
];

/** The dark picture, made for this entry: found from the folder the canvas runs in. */
const PHOTO = (() => {
  const rel = "desktop/apps/shell-menubar/src/pillBorderPhoto.png";
  for (let d = process.cwd(); ; d = dirname(d)) {
    if (existsSync(join(d, rel)) || dirname(d) === d) {
      return join(d, rel);
    }
  }
})();

const NOTHING = () => undefined;

//
// Props.
//

interface SceneProps {
  readonly ground: Ground;
  readonly width: number;
  readonly height: number;
  readonly barHeight: number;
  readonly children: ReactNode;
}

interface PanelProps {
  readonly width: number;
  readonly isShown: boolean;
  readonly change: SystemChange | undefined;
}

interface PillProps {
  readonly width: number;
  readonly change: SystemChange;
  readonly isShown: boolean;
  readonly barHeight: number;
}

interface MotionProps {
  readonly ground: Ground;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Line = tiwi.view`
  flex
  flex-row
  items-start
  gap-3
`;

const Heading = tiwi.text`
  w-[352px]
  text-xs
  text-secondary
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Box = tiwi.view`
  relative
  overflow-hidden

  ${{
    ground: {
      black: `bg-[#000000]`,
      gray: `bg-[#1c1c1e]`,
      photo: `bg-[#101420]`,
      mid: `bg-[#6f7785]`,
      light: `bg-[#ececef]`,
    },
  }}
`;

const Picture = tiwi(Image)`
  absolute
  top-0
  start-0
`;

const Bar = tiwi.view`
  absolute
  top-0
  inset-x-0
  bg-black
`;

const Housing = tiwi.view`
  absolute
  top-0
  bg-black
  rounded-b-[10px]
  corner-continuous
`;

//
// Component.
//

// A strip of the screen's middle: the ground, and the black bar across its top.
const Scene: FC<SceneProps> = props => {
  const { ground, width, height, barHeight, children } = props;
  return (
    <Box role="none" $ground={ground} style={{ w: width, h: height }}>
      {ground === "photo" ? <Picture source={{ path: PHOTO }} fit="fill" label="A night ridge" style={{ w: width, h: height }} /> : null}
      <Bar role="none" style={{ h: barHeight }} />
      {children}
    </Box>
  );
};

const Panel: FC<PanelProps> = props => {
  const { width, isShown, change } = props;
  const x = Math.round((width - NOW_PLAYING_PANEL.w) / 2);
  const pill = Math.round((width - OVERLAY_PILL.w) / 2);
  return (
    <NowPlayingExpanded
      from={{ x: width / 2 - 70, y: 3, w: 140, h: 22 }}
      to={{ x, y: BAR + NOW_PLAYING_PANEL.gap, w: NOW_PLAYING_PANEL.w, h: NOW_PLAYING_PANEL.h }}
      overlayRest={{ x: pill, y: BAR + OVERLAY_PILL.gap, w: OVERLAY_PILL.w, h: OVERLAY_PILL.h }}
      overlayStart={{ x: pill + OVERLAY_PILL.w / 4, y: 3, w: OVERLAY_PILL.w / 2, h: OVERLAY_PILL.h / 2 }}
      isShown={isShown}
      overlay={change && <OverlayContent change={change} testID="pill-edge-panel-change" />}
      testID="pill-edge-panel"
      onHoverChange={NOTHING}
    >
      <NowPlayingPanel nowPlaying={PLAYING} footer={<NowPlayingPosition nowPlaying={PLAYING} testID="pill-edge-position" onSeek={NOTHING} onHoldChange={NOTHING} />} testID="pill-edge-now-playing" onPrevious={NOTHING} onPlayPause={NOTHING} onNext={NOTHING} />
    </NowPlayingExpanded>
  );
};

const Pill: FC<PillProps> = props => {
  const { width, change, isShown, barHeight } = props;
  const { w, h, gap } = OVERLAY_PILL;
  const x = Math.round((width - w) / 2);
  return <OverlayPill change={change} isShown={isShown} from={{ x: x + w / 4, y: (barHeight - h / 2) / 2, w: w / 2, h: h / 2 }} to={{ x, y: barHeight + gap, w, h }} edgeTop={barHeight} testID="pill-edge-pill" />;
};

// The panel turning into the volume pill and back, and the whole way out of the bar and in again.
const Motion: FC<MotionProps> = props => {
  const { ground } = props;
  const k = useKnobs({ option: knob<Option>("hairline", OPTIONS), speed: knob<Speed>("normal", ["normal", "slow"]) });
  const [step, setStep] = useState<Step>("rest");
  const [isLooping, setLooping] = useState(true);
  const slow = k.speed === "slow" ? SLOW : 1;

  useEffect(() => {
    if (!isLooping) {
      return undefined;
    }
    const next: Step = step === "rest" ? "panel" : step === "panel" ? "volume" : "rest";
    const later = setTimeout(() => setStep(next), 1100 * (slow > 1 ? 3 : 1));
    return () => clearTimeout(later);
  }, [step, isLooping, slow]);

  return (
    <Page role="none">
      <Line role="none">
        <SegmentedControl label="Edge" options={OPTION_SHORT} value={k.option} size="small" testID="pill-edge-option" onChange={v => setKnobs({ option: v })} />
        <SegmentedControl label="Speed" options={SPEEDS} value={k.speed} size="small" testID="pill-edge-speed" onChange={v => setKnobs({ speed: v })} />
        <Button size="small" onPress={() => setLooping(!isLooping)} testID="pill-edge-loop">{isLooping ? "Stop Looping" : "Loop"}</Button>
      </Line>
      <Line role="none">
        <Button size="small" onPress={() => { setLooping(false); setStep("panel"); }} testID="pill-edge-show-panel">Now Playing</Button>
        <Button size="small" onPress={() => { setLooping(false); setStep("volume"); }} testID="pill-edge-show-volume">Volume</Button>
        <Button size="small" onPress={() => { setLooping(false); setStep("rest"); }} testID="pill-edge-hide">Back into the Bar</Button>
      </Line>
      <PillRoundContext.Provider value={{ rim: k.option, slow }}>
        <Line role="none">
          <Scene ground={ground} width={CELL} height={PANEL_H} barHeight={BAR}>
            <Panel width={CELL} isShown={step === "panel"} change={step === "volume" ? VOLUME : undefined} />
          </Scene>
          <Scene ground={ground} width={CELL} height={PANEL_H} barHeight={BAR}>
            <Pill width={CELL} change={VOLUME} isShown={step !== "rest"} barHeight={BAR} />
          </Scene>
        </Line>
      </PillRoundContext.Provider>
    </Page>
  );
};

// Around a camera housing: the new song's shape hangs from the bar, and the pill comes out from behind.
const Housed: FC = () => {
  const k = useKnobs({ option: knob<Option>("hairline", OPTIONS), speed: knob<Speed>("normal", ["normal", "slow"]) });
  const [isShown, setShown] = useState(true);
  const slow = k.speed === "slow" ? SLOW : 1;
  const bar = 34;
  const width = 440;
  return (
    <Page role="none">
      <Line role="none">
        <SegmentedControl label="Edge" options={OPTION_SHORT} value={k.option} size="small" testID="pill-edge-option" onChange={v => setKnobs({ option: v })} />
        <SegmentedControl label="Speed" options={SPEEDS} value={k.speed} size="small" testID="pill-edge-speed" onChange={v => setKnobs({ speed: v })} />
        <Button size="small" onPress={() => setShown(!isShown)} testID="pill-edge-toggle">{isShown ? "Hide" : "Show"}</Button>
      </Line>
      <PillRoundContext.Provider value={{ rim: k.option, slow }}>
        {GROUND_ORDER.map(ground => (
          <Line role="none" key={ground}>
            <Scene ground={ground} width={width} height={bar + 40} barHeight={bar}>
              <NowPlayingNewSong nowPlaying={PLAYING} isShown={isShown} barHeight={bar} housing={180} testID="pill-edge-new-song" />
              <Housing role="none" style={{ abs: [(width - 180) / 2, 0], w: 180, h: bar }} />
            </Scene>
            <Scene ground={ground} width={width} height={bar + 66} barHeight={bar}>
              <Pill width={width} change={VOLUME} isShown={isShown} barHeight={bar} />
              <Housing role="none" style={{ abs: [(width - 180) / 2, 0], w: 180, h: bar }} />
            </Scene>
          </Line>
        ))}
      </PillRoundContext.Provider>
    </Page>
  );
};

//
// Entries.
//

export const SideBySide = entry("Pill edge: the options side by side", () => (
  <Fakes fakes={FAKES}>
    <Page>
      <Line role="none">
        {OPTIONS.map(option => <Heading key={option}>{OPTION_LABELS[option]}</Heading>)}
      </Line>
      {GROUND_ORDER.map(ground => (
        <Page role="none" key={ground}>
          <Label>{GROUNDS[ground]}</Label>
          <Line role="none">
            {OPTIONS.map(rim => (
              <PillRoundContext.Provider key={rim} value={{ rim, slow: 1 }}>
                <Scene ground={ground} width={CELL} height={PANEL_H} barHeight={BAR}>
                  <Panel width={CELL} isShown change={undefined} />
                </Scene>
              </PillRoundContext.Provider>
            ))}
          </Line>
          <Line role="none">
            {OPTIONS.map(rim => (
              <PillRoundContext.Provider key={rim} value={{ rim, slow: 1 }}>
                <Scene ground={ground} width={CELL} height={PILL_H} barHeight={BAR}>
                  <Pill width={CELL} change={VOLUME} isShown barHeight={BAR} />
                </Scene>
              </PillRoundContext.Provider>
            ))}
          </Line>
        </Page>
      ))}
    </Page>
  </Fakes>
), { group: GROUP, size: [4 * CELL + 3 * 12 + 48, 5 * (PANEL_H + PILL_H + 16 + 3 * 12) + 90], padding: 24, background: "sunken" });

export const EveryPill = entry("Pill edge: every pill", () => {
  const k = useKnobs({ option: knob<Option>("hairline", OPTIONS) });
  return (
    <Fakes fakes={FAKES}>
      <Page>
        <SegmentedControl label="Edge" options={OPTION_SHORT} value={k.option} size="small" testID="pill-edge-option" onChange={v => setKnobs({ option: v })} />
        <PillRoundContext.Provider value={{ rim: k.option, slow: 1 }}>
          {GROUND_ORDER.map(ground => (
            <Line role="none" key={ground}>
              {CHANGES.map(change => (
                <Scene key={change.kind} ground={ground} width={264} height={PILL_H} barHeight={BAR}>
                  <Pill width={264} change={change} isShown barHeight={BAR} />
                </Scene>
              ))}
              <Scene ground={ground} width={CELL} height={PANEL_H} barHeight={BAR}>
                <Panel width={CELL} isShown change={undefined} />
              </Scene>
            </Line>
          ))}
        </PillRoundContext.Provider>
      </Page>
    </Fakes>
  );
}, { group: GROUP, size: [3 * 264 + CELL + 3 * 12 + 48, 5 * (PANEL_H + 12) + 90], padding: 24, background: "sunken" });

export const InMotion = entry("Pill edge: in motion", () => {
  const k = useKnobs({ ground: knob<Ground>("photo", GROUND_ORDER) });
  return (
    <Fakes fakes={FAKES}>
      <Page>
        <SegmentedControl label="Ground" options={GROUND_ORDER.map(g => ({ value: g, label: GROUNDS[g] }))} value={k.ground} size="small" testID="pill-edge-ground" onChange={v => setKnobs({ ground: v })} />
        <Motion ground={k.ground} />
      </Page>
    </Fakes>
  );
}, { group: GROUP, size: [2 * CELL + 12 + 48, PANEL_H + 160], padding: 24, background: "sunken" });

export const AroundTheHousing = entry("Pill edge: around a camera housing", () => (
  <Fakes fakes={FAKES}>
    <Housed />
  </Fakes>
), { group: GROUP, size: [2 * 440 + 12 + 48, 5 * (34 + 66 + 12) + 90], padding: 24, background: "sunken" });
