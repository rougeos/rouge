// The system overlays and the now-playing indicator as one system in the middle of the black bar
// (T194), for the owner: "Yes for volume and brightness; show me the other four in that form
// first; Also: we will need to build this as a unified system with the now playing, as they are
// mutually exclusive." The first entry is the top of two screens, live: the black bar at 1440 pt
// and a 14-inch laptop's at 1512 pt with its notch, windows under the bar for scale, buttons for
// what plays and for every change, switches for the choice put to the owner and for reduced motion. The second
// holds the motions' key moments side by side; the third, every overlay at rest, the changes in
// place and the panel with a change in it. The values, the tracks and the devices are made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { BarCenter } from "./barCenter.tsx";
import { NowPlayingTextChangeContext } from "./nowPlayingTitle.tsx";
import { useBarCenter, type BarCenterHolds } from "./useBarCenter.ts";
import { NOW_PLAYING_TRACKS, type NowPlayingState, type NowPlayingTrack } from "./nowPlaying.ts";
import type { NowPlayingHold } from "./nowPlayingGrowth.tsx";
import {
  BAR_DEVICES,
  BAR_HOLD_DELAY_MS,
  BAR_HOLD_REPEAT_MS,
  BAR_HOLD_STEPS,
  BAR_SEQUENCE_MS,
  BAR_STEPS,
  type BarWhilePanel,
  type SystemChange,
  type SystemReport,
} from "./bar-center.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

/** One still: what plays, what the middle holds, and the moment held. */
interface StillCase {
  readonly caption: string;
  readonly playback: NowPlayingState;
  /** The change in the pill (shown), or none. */
  readonly change: SystemChange | undefined;
  /** The change in the panel's lower row, the panel out at rest. */
  readonly panelChange: SystemChange | undefined;
  readonly hold: NowPlayingHold;
  readonly crossFrom: { readonly change: SystemChange; readonly at: number } | undefined;
  readonly isNotch: boolean;
  /** The panel out (held at the moment), the pill not. */
  readonly isPanelOut: boolean;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;
const TITLE = "Desktop: overlays and now playing as one (try)";

/** The two screens, the notch's width, how much of each is shown: down to below the second
 *  window's title bar, so that no control is cut by the screen's edge. */
const BAR_W = 1440;
const NOTCH_SCREEN_W = 1512;
const NOTCH_W = 200;
const SHOWN_H = 300;

const CELL_W = 300;
const PANEL_CELL_W = 360;
const ELAPSED = 72;
const [SALT] = NOW_PLAYING_TRACKS;

const PLAYBACKS: { value: NowPlayingState; label: string }[] = [
  { value: "playing", label: "Playing" },
  { value: "paused", label: "Paused" },
  { value: "none", label: "Nothing" },
];

const WHILE_PANELS: { value: BarWhilePanel; label: string }[] = [
  { value: "inPanel", label: "In the panel" },
  { value: "waits", label: "Waits for the panel" },
];

const MOTIONS = [
  { value: "full", label: "Full motion" },
  { value: "reduced", label: "Reduced motion" },
];

const PANEL_HOLDS = [
  { value: "pointer", label: "With the pointer" },
  { value: "held", label: "Held out" },
];

const OUTLINES = [
  { value: "on", label: "Notch outlined" },
  { value: "off", label: "As it is seen" },
];

/** What each state of the middle is called in the readout under each screen. */
const HOLDS: Record<BarCenterHolds, string> = {
  rest: "nothing",
  panel: "the indicator's panel",
  overlay: "the overlay",
};

const VOLUME: SystemChange = { kind: "volume", level: 9 / BAR_STEPS, isMuted: false };
const BRIGHTNESS: SystemChange = { kind: "brightness", level: 12 / BAR_STEPS };
const CAPS_ON: SystemChange = { kind: "capsLock", isOn: true };
const MIC_OFF: SystemChange = { kind: "microphone", isMuted: true };

/** The moments of the stills, as shares of the spring's time (0.3 s). */
const MOMENTS = [0, 0.1, 0.2, 0.3, 0.45, 1];

/** The moments of the panel coming out, in the bar and around the notch side by side. */
const PANEL_MOMENTS = [0.1, 0.3, 1];

/** The notes, in three columns under the screens. */
const NOTES = [
  [
    "For the owner (T194), after your note of 15:24: the indicator stays in the bar whatever happens, and every overlay grows from half its size, as you accepted. What is one system is the space under the bar: it holds the indicator's panel or the overlay's pill, never both.",
    "The rules. A system change: the pill comes out, stays 1.5 s after the last change (2 s for words) and at least 1 s at rest, then goes back. Another change while it shows changes it in place (a new level moves; another kind cross-fades, the standard CrossFade, held). Never two pills.",
    "Play, stop or a new track change nothing under the bar. Around the notch, a new track's title waits for the pill to go back, then shows its 3 s; a change while the title shows sends the title back up.",
  ],
  [
    "A change with the panel out (the pointer over the item, or Panel: Held out), recommended: it shows in the panel's lower row in place of the position, cross-faded, as long as it would have stayed in the pill; the panel stays under the pointer, and closing it ends the change. The alternative (the switch): the change waits, then shows in the pill once the panel has gone back.",
    "The pointer over the item while the pill shows: the pill goes back at once and the panel comes out once it has gone (0.3 s), since the pointer's act wins over a passing status.",
    "Previous and Next, after your note of 15:29: the title and the artist each have their own cross-blur-fade, and the whole item now takes the new width on the cross-fade's spring (0.35 s, bounce 0.15), staying centered: the text's place, the artwork and the level slide instead of jumping. In the panel too.",
    "Around the notch, the panel now comes out and goes back with the same code and the same curve as in the bar (the 0.3 s spring and its fades); the two sides beside the notch move as the item does.",
  ],
  [
    "The four new overlays, one family with volume and brightness: the same pill, the icon in the same place, then a level or a few words. Keyboard light: a level. Microphone: Microphone Off or On. Caps Lock: On or Off (On's arrow filled, Off's drawn as an outline). The icons are filled, as you asked at 15:39. Output: the device's name and its kind's icon, no level.",
    "Reduced motion: nothing grows; the pill appears at its place, its content fading in over 0.1 s, and fades out over 0.2 s, with no blur.",
    "Kept as accepted: the 0.3 s spring with a bounce of 0.15, the start from half the pill's size, its size, place and ends, 1.5 s, 1 s at rest. New, mine: 2 s for words, the panel's lower row, the pointer sending the pill back, the reduced form, the entry's key repeat (0.4 s, then every 0.1 s) and the 0.4 s of Volume, then Brightness.",
  ],
];

//
// Props.
//

interface StillProps {
  readonly still: StillCase;
  readonly width: number;
  readonly height: number;
}

interface ScreenProps {
  readonly caption: string;
  readonly screenWidth: number;
  readonly notchWidth: number | undefined;
  readonly playback: NowPlayingState;
  readonly track: NowPlayingTrack;
  readonly elapsed: number;
  readonly report: SystemReport | undefined;
  readonly whilePanel: BarWhilePanel;
  readonly isReduced: boolean;
  readonly isPanelHeld: boolean;
  readonly hasOutline: boolean;
  readonly testID: string;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

const Main = tiwi(Column)`
  gap-3
`;

const Notes = tiwi(Row)`
  items-start
  gap-6
`;

const NoteColumn = tiwi(Column)`
  w-[600px]
  gap-2
`;

const Note = tiwi.text`
  w-[600px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  w-16
  text-xs
  text-secondary
`;

const ScreenBox = tiwi(Column)`
  gap-1.5
`;

const ScreenFrame = tiwi.view`
  relative
  overflow-hidden
`;

const ScreenCaption = tiwi.text`
  text-xs
  text-secondary
`;

const StillsLayout = tiwi(Column)`
  gap-2.5
`;

const StillsNote = tiwi.text`
  w-[1840px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Strip = tiwi(Row)`
  gap-2
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const StillBox = tiwi(Column)`
  gap-1
`;

const CellCaption = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
`;

// A slice of the desktop at the middle of its top: the black bar and, under it, the top of the
// rounded area and its wallpaper (the desktop's own gradient, as it falls there).
const Cell = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Wallpaper = tiwi.view`
  absolute
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

//
// Component.
//

const noop = () => {};

const Still: FC<StillProps> = props => {
  const { still, width, height } = props;
  const isOverlayShown = still.change !== undefined;
  const fakes = [
    fake(useBarCenter, () => ({
      holds: isOverlayShown ? ("overlay" as const) : still.isPanelOut ? ("panel" as const) : ("rest" as const),
      change: still.change,
      isOverlayShown,
      isPanelBlocked: isOverlayShown,
      panelChange: still.panelChange,
      heldChange: undefined,
    })),
  ];

  return (
    <StillBox role="group" aria-label={still.caption}>
      <Cell role="none" style={{ w: width, h: height }}>
        <Wallpaper role="none" style={{ abs: [-(BAR_W - width) / 2, DESKTOP_BAR.h], w: BAR_W, h: 872 }} />
        <Fakes fakes={fakes}>
          <BarCenter
            playback={still.playback}
            track={SALT}
            elapsed={ELAPSED}
            report={undefined}
            screenWidth={width}
            barHeight={DESKTOP_BAR.h}
            notchWidth={still.isNotch ? NOTCH_W : undefined}
            hasOutline={still.isNotch}
            whilePanel="inPanel"
            isReduced={false}
            isPanelHeld={false}
            isAnimated={false}
            still={{ hold: still.hold, crossFrom: still.crossFrom }}
            testID="center-still"
            onHoldsChange={noop}
            onPrevious={noop}
            onPlayPause={noop}
            onNext={noop}
          />
        </Fakes>
      </Cell>
      <CellCaption style={{ w: width }}>{still.caption}</CellCaption>
    </StillBox>
  );
};

const Screen: FC<ScreenProps> = props => {
  const { caption, screenWidth, notchWidth, playback, track, elapsed, report, whilePanel, isReduced, isPanelHeld, hasOutline, testID, onPrevious, onPlayPause, onNext } = props;
  const [readout, setReadout] = useState("nothing");
  const onHoldsChange = (holds: BarCenterHolds, change: SystemChange | undefined) =>
    setReadout(holds === "overlay" && change ? `${HOLDS[holds]} (${change.kind})` : HOLDS[holds]);

  return (
    <ScreenBox role="none">
      <ScreenCaption>{`${caption}. The middle holds: ${readout}`}</ScreenCaption>
      <ScreenFrame role="none" style={{ w: screenWidth, h: SHOWN_H }}>
        <ScreenMask corner="r16" w={screenWidth} h={notchWidth === undefined ? 900 : 982} shownHeight={SHOWN_H}>
          <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: screenWidth })} hasDock={false} testID={`${testID}-desktop`} />
        </ScreenMask>
        <BarCenter
          playback={playback}
          track={track}
          elapsed={elapsed}
          report={report}
          screenWidth={screenWidth}
          barHeight={DESKTOP_BAR.h}
          notchWidth={notchWidth}
          hasOutline={hasOutline}
          whilePanel={whilePanel}
          isReduced={isReduced}
          isPanelHeld={isPanelHeld}
          isAnimated={!isSnapshot()}
          still={isSnapshot() ? { hold: { at: 1, isReturning: false }, crossFrom: undefined } : undefined}
          testID={testID}
          onHoldsChange={onHoldsChange}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      </ScreenFrame>
    </ScreenBox>
  );
};

const Live: FC = () => {
  const k = useKnobs({
    playback: knob<NowPlayingState>("playing", ["playing", "paused", "none"]),
    whilePanel: knob<BarWhilePanel>("inPanel", ["inPanel", "waits"]),
    motion: knob<string>("full", ["full", "reduced"]),
    panel: knob<string>("pointer", ["pointer", "held"]),
    outline: knob<string>("on", ["on", "off"]),
  });
  const [index, setIndex] = useState(0);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const track = NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  // What the keys have set, kept between presses; each press is a report. A picture starts with
  // the volume shown.
  const levels = useRef({ volume: 9, isMuted: false, brightness: 12, keyboard: 6, isMicMuted: false, isCapsOn: false, device: 0 });
  const serial = useRef(0);
  const [report, setReport] = useState<SystemReport | undefined>(isSnapshot() ? { serial: 0, change: VOLUME } : undefined);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  useEffect(() => () => timers.current.forEach(clearTimeout), []);
  const isLive = !isSnapshot();
  useEffect(() => {
    if (!isLive || k.playback !== "playing") {
      return undefined;
    }
    const t = setInterval(() => setElapsed(e => (e + 1) % track.length), 1000);
    return () => clearInterval(t);
  }, [isLive, k.playback, track.length]);

  const send = (change: SystemChange) => {
    serial.current += 1;
    setReport({ serial: serial.current, change });
  };
  const clampStep = (n: number) => Math.min(BAR_STEPS, Math.max(0, n));
  const volumeBy = (by: number) => {
    const l = levels.current;
    l.volume = clampStep(l.volume + by);
    l.isMuted = false;
    send({ kind: "volume", level: l.volume / BAR_STEPS, isMuted: false });
  };
  const brightnessBy = (by: number) => {
    const l = levels.current;
    l.brightness = clampStep(l.brightness + by);
    send({ kind: "brightness", level: l.brightness / BAR_STEPS });
  };
  const keyboardBy = (by: number) => {
    const l = levels.current;
    l.keyboard = clampStep(l.keyboard + by);
    send({ kind: "keyboard", level: l.keyboard / BAR_STEPS });
  };
  const later = (ms: number, run: () => void) => {
    timers.current.push(setTimeout(run, ms));
  };
  // A held key: a step at once, another after the delay, then one each repeat.
  const holdVolumeUp = () =>
    Array.from({ length: BAR_HOLD_STEPS }, (_, i) => (i === 0 ? 0 : BAR_HOLD_DELAY_MS + (i - 1) * BAR_HOLD_REPEAT_MS)).forEach(ms => later(ms, () => volumeBy(1)));
  const step = (by: number) => {
    setIndex(i => (i + by + NOW_PLAYING_TRACKS.length) % NOW_PLAYING_TRACKS.length);
    setElapsed(0);
  };
  const playPause = () => setKnobs({ playback: k.playback === "playing" ? "paused" : "playing" });

  return (
    <Layout>
      <Main>
        <Controls>
          <ControlLabel>Playing</ControlLabel>
          <SegmentedControl label="Playing" options={PLAYBACKS} value={k.playback} size="small" testID="center-playback" onChange={v => setKnobs({ playback: v })} />
          <Button size="small" testID="center-previous" onPress={() => step(-1)}>Previous</Button>
          <Button size="small" testID="center-play" onPress={playPause}>Play or Pause</Button>
          <Button size="small" testID="center-next" onPress={() => step(1)}>Next</Button>
          <SegmentedControl label="Panel" options={PANEL_HOLDS} value={k.panel} size="small" testID="center-panel" onChange={v => setKnobs({ panel: v })} />
        </Controls>
        <Controls>
          <ControlLabel>Sound</ControlLabel>
          <Button size="small" testID="center-volume-down" onPress={() => volumeBy(-1)}>Volume Down</Button>
          <Button size="small" testID="center-volume-up" onPress={() => volumeBy(1)}>Volume Up</Button>
          <Button size="small" testID="center-volume-hold" onPress={holdVolumeUp}>Hold Volume Up</Button>
          <Button size="small" testID="center-mute" onPress={() => {
            const l = levels.current;
            l.isMuted = !l.isMuted;
            send({ kind: "volume", level: l.volume / BAR_STEPS, isMuted: l.isMuted });
          }}>Mute</Button>
          <Button size="small" testID="center-microphone" onPress={() => {
            const l = levels.current;
            l.isMicMuted = !l.isMicMuted;
            send({ kind: "microphone", isMuted: l.isMicMuted });
          }}>Microphone</Button>
          <Button size="small" testID="center-output" onPress={() => {
            const l = levels.current;
            l.device = (l.device + 1) % BAR_DEVICES.length;
            send({ kind: "output", device: BAR_DEVICES[l.device] });
          }}>Output</Button>
        </Controls>
        <Controls>
          <ControlLabel>Light, keys</ControlLabel>
          <Button size="small" testID="center-brightness-down" onPress={() => brightnessBy(-1)}>Brightness Down</Button>
          <Button size="small" testID="center-brightness-up" onPress={() => brightnessBy(1)}>Brightness Up</Button>
          <Button size="small" testID="center-keyboard-down" onPress={() => keyboardBy(-1)}>Keyboard Light Down</Button>
          <Button size="small" testID="center-keyboard-up" onPress={() => keyboardBy(1)}>Keyboard Light Up</Button>
          <Button size="small" testID="center-caps" onPress={() => {
            const l = levels.current;
            l.isCapsOn = !l.isCapsOn;
            send({ kind: "capsLock", isOn: l.isCapsOn });
          }}>Caps Lock</Button>
          <Button size="small" testID="center-sequence" onPress={() => {
            volumeBy(1);
            later(BAR_SEQUENCE_MS, () => brightnessBy(1));
          }}>Volume, then Brightness</Button>
        </Controls>
        <Controls>
          <ControlLabel>Design</ControlLabel>
          <SegmentedControl label="While the panel is out" options={WHILE_PANELS} value={k.whilePanel} size="small" testID="center-while-panel" onChange={v => setKnobs({ whilePanel: v })} />
          <SegmentedControl label="Motion" options={MOTIONS} value={k.motion} size="small" testID="center-motion" onChange={v => setKnobs({ motion: v })} />
          <SegmentedControl label="Notch" options={OUTLINES} value={k.outline} size="small" testID="center-outline" onChange={v => setKnobs({ outline: v })} />
        </Controls>
        {/* The title and the artist each cross-fade on their own (the owner, 2026-12-22T15:22Z). */}
        <NowPlayingTextChangeContext.Provider value="separate">
          <Screen caption="The black bar, 1440 pt" screenWidth={BAR_W} notchWidth={undefined} playback={k.playback} track={track} elapsed={Math.min(elapsed, track.length)} report={report} whilePanel={k.whilePanel} isReduced={k.motion === "reduced"} isPanelHeld={k.panel === "held"} hasOutline={k.outline === "on"} testID="center-bar" onPrevious={() => step(-1)} onPlayPause={playPause} onNext={() => step(1)} />
          <Screen caption="A 14-inch laptop's screen with its notch, 1512 pt" screenWidth={NOTCH_SCREEN_W} notchWidth={NOTCH_W} playback={k.playback} track={track} elapsed={Math.min(elapsed, track.length)} report={report} whilePanel={k.whilePanel} isReduced={k.motion === "reduced"} isPanelHeld={k.panel === "held"} hasOutline={k.outline === "on"} testID="center-notch" onPrevious={() => step(-1)} onPlayPause={playPause} onNext={() => step(1)} />
        </NowPlayingTextChangeContext.Provider>
      </Main>
      <Notes role="none">
        {NOTES.map(column => (
          <NoteColumn key={column[0]} role="none">
            {column.map(n => <Note key={n}>{n}</Note>)}
          </NoteColumn>
        ))}
      </Notes>
    </Layout>
  );
};

/** A row of moments of one motion. */
const moments = (caption: (ms: number) => string, base: Omit<StillCase, "caption" | "hold">, isReturning: boolean): StillCase[] =>
  MOMENTS.map(at => ({ ...base, caption: caption(Math.round(at * 300)), hold: { at, isReturning } }));

const Stills: FC = () => {
  const out = { playback: "playing" as const, change: VOLUME, panelChange: undefined, crossFrom: undefined, isNotch: false, isPanelOut: false };
  const panelOut = { ...out, change: undefined, isPanelOut: true };
  const rows: { title: string; cells: StillCase[]; height?: number }[] = [
    { title: "Nothing playing, Volume Up: the pill grows from half its size, as you accepted (T344)", cells: moments(ms => `${ms} ms`, { ...out, playback: "none" }, false) },
    { title: "Playing, Volume Up: the same pill, from half its size; the indicator stays in the bar", cells: moments(ms => `${ms} ms`, out, false) },
    { title: "Its time over, the pill goes back into the bar; the indicator never moved", cells: moments(ms => `${ms} ms back`, out, true) },
    { title: "Around the notch, playing, Volume Up: the pill grows from the notch's middle; the artwork and the level stay beside it", cells: moments(ms => `${ms} ms`, { ...out, isNotch: true }, false) },
    {
      title: "The pointer comes over the item while the pill shows: the pill goes back at once (first three), then the panel comes out (last three)",
      cells: [
        { ...out, caption: "The pill out, the pointer arrives", hold: { at: 1, isReturning: false } },
        { ...out, caption: "90 ms: the pill going back", hold: { at: 0.3, isReturning: true } },
        { ...out, caption: "300 ms: gone", hold: { at: 1, isReturning: true } },
        { ...panelOut, caption: "Then the panel: 60 ms", hold: { at: 0.2, isReturning: false } },
        { ...panelOut, caption: "135 ms", hold: { at: 0.45, isReturning: false } },
        { ...panelOut, caption: "At rest", hold: { at: 1, isReturning: false } },
      ],
      height: 136,
    },
    {
      title: "The panel coming out, in the bar (first three) and around the notch (last three): the same code and the same 0.3 s spring, the two sides beside the notch moving as the item does",
      cells: [
        ...PANEL_MOMENTS.map(at => ({ ...panelOut, caption: `In the bar, ${Math.round(at * 300)} ms`, hold: { at, isReturning: false } })),
        ...PANEL_MOMENTS.map(at => ({ ...panelOut, isNotch: true, caption: `Around the notch, ${Math.round(at * 300)} ms`, hold: { at, isReturning: false } })),
      ],
      height: 136,
    },
  ];

  return (
    <StillsLayout>
      <StillsNote>Key moments, in milliseconds of the 0.3 s spring (it settles a little after), on a slice of the desktop at the middle of the bar. The indicator stays in the bar throughout; what excludes each other is what comes out under it, the pill or the panel. The notch is outlined to show where it is.</StillsNote>
      {rows.map(r => (
        <Column key={r.title} role="none" className="gap-1">
          <Caption>{r.title}</Caption>
          <Strip role="none">
            {r.cells.map(c => <Still key={c.caption} still={c} width={CELL_W} height={r.height ?? 104} />)}
          </Strip>
        </Column>
      ))}
    </StillsLayout>
  );
};

const Every: FC = () => {
  const rest: NowPlayingHold = { at: 1, isReturning: false };
  const pill = (caption: string, change: SystemChange): StillCase => ({ caption, playback: "none", change, panelChange: undefined, hold: rest, crossFrom: undefined, isNotch: false, isPanelOut: false });
  const levels = [
    pill("Volume, 56%", VOLUME),
    pill("Volume, muted (the level kept, faint)", { kind: "volume", level: 9 / BAR_STEPS, isMuted: true }),
    pill("Brightness, 75%", BRIGHTNESS),
    pill("Keyboard light, 38%", { kind: "keyboard", level: 6 / BAR_STEPS }),
  ];
  const states = [
    pill("Microphone Off", MIC_OFF),
    pill("Microphone On", { kind: "microphone", isMuted: false }),
    pill("Caps Lock On", CAPS_ON),
    pill("Caps Lock Off", { kind: "capsLock", isOn: false }),
  ];
  const outputs = BAR_DEVICES.map(d => pill(`Output: ${d.name}`, { kind: "output", device: d }));
  const crossing = [
    pill("Volume, at rest", VOLUME),
    { ...pill("Brightness Up: a third into the cross-fade", BRIGHTNESS), crossFrom: { change: VOLUME, at: 0.33 } },
    { ...pill("two thirds", BRIGHTNESS), crossFrom: { change: VOLUME, at: 0.66 } },
    pill("Brightness, at rest: the pill kept its shape", BRIGHTNESS),
    { ...pill("Caps Lock: halfway from a level to words", CAPS_ON), crossFrom: { change: BRIGHTNESS, at: 0.5 } },
    pill("Caps Lock On, at rest", CAPS_ON),
  ];
  const panel = (caption: string, panelChange: SystemChange | undefined): StillCase => ({ caption, playback: "playing", change: undefined, panelChange, hold: rest, crossFrom: undefined, isNotch: false, isPanelOut: true });
  const panels = [
    panel("The panel out: the position under its head", undefined),
    panel("Volume Up with the panel out: the level in place of the position", VOLUME),
    panel("Microphone, with the panel out", MIC_OFF),
    panel("Output, with the panel out", { kind: "output", device: BAR_DEVICES[3] }),
  ];

  return (
    <StillsLayout>
      <StillsNote>Every overlay at rest, one family: the same pill (232 by 44 pt, 8 pt under the bar), the icon in the same place, then a level or a few words. Then a change while the pill shows (it changes in place with the standard CrossFade, held moments drawn here since a cross-fade cannot be held), and the panel with a change in its lower row.</StillsNote>
      <Caption>Levels: volume, muted, brightness, the keyboard's light (they stay 1.5 s after the last change)</Caption>
      <Strip role="none">{levels.map(c => <Still key={c.caption} still={c} width={CELL_W} height={92} />)}</Strip>
      <Caption>States: the microphone, caps lock (words stay 2 s)</Caption>
      <Strip role="none">{states.map(c => <Still key={c.caption} still={c} width={CELL_W} height={92} />)}</Strip>
      <Caption>Where sound now goes: the device's name and its kind's icon, no level (2 s)</Caption>
      <Strip role="none">{outputs.map(c => <Still key={c.caption} still={c} width={CELL_W} height={92} />)}</Strip>
      <Caption>A change while the pill shows: in place, never a second pill</Caption>
      <Strip role="none">{crossing.map(c => <Still key={c.caption} still={c} width={CELL_W} height={92} />)}</Strip>
      <Caption>A change while the panel is out, recommended: in the panel's lower row, cross-faded, for as long as it would have stayed in the pill</Caption>
      <Strip role="none">{panels.map(c => <Still key={c.caption} still={c} width={PANEL_CELL_W} height={136} />)}</Strip>
    </StillsLayout>
  );
};

// It plays by itself (the level moves and the time counts), so the first-frame check leaves it out.
export const BarCenterLive = entry(TITLE, () => <Live />,
  { group: GROUP, size: [1904, 1080], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });

export const BarCenterStills = entry("Desktop: overlays and now playing as one, in stills (try)", () => <Stills />,
  { group: GROUP, size: [1904, 1060], padding: 24, background: "sunken" });

export const BarCenterEvery = entry("Desktop: overlays and now playing as one, every overlay (try)", () => <Every />,
  { group: GROUP, size: [1904, 900], padding: 24, background: "sunken" });
