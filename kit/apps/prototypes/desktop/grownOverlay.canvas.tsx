// The system change overlay grown out of the black bar with the now-playing motion (T344), put to
// the owner beside the liquid pill (T226). The first entry shows the top of two screens, the
// desktop with the black bar at 1440 pt and a 14-inch laptop's at 1512 pt with its notch: buttons
// make the changes, switches set the motion and which overlay is drawn. The second sets fixed
// moments of the motion side by side, coming out and going back, in the bar and around the notch,
// then the pill at rest with each content. The values are made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { sun, volume1, volume2, volumeX } from "@rouge-kit/icons";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { GrownOverlay } from "./grownOverlay.tsx";
import { LiquidOverlay } from "./liquidOverlay.tsx";
import { LIQUID_MOTION } from "./liquid-motion.ts";
import { NOW_PLAYING_GROW, NOW_PLAYING_SPRING_BOUNCES, NOW_PLAYING_SPRING_DURATIONS, type NowPlayingGrow } from "./nowPlaying.ts";
import type { NowPlayingBox } from "./nowPlayingGrowth.tsx";
import { strings } from "./strings.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Kind = "volume" | "brightness";

/** What the overlay shows: a level on the keys' 16 steps. */
interface Change {
  readonly kind: Kind;
  readonly step: number;
  readonly isMuted: boolean;
}

/** Which overlay is drawn: the now-playing motion's, or the liquid pill. */
type Style = "grown" | "liquid";

/** Where the pill starts: itself at half its size, a circle around its icon, or its own width at
 *  the bar's height (around the notch, the notch's own box). */
type Start = "half" | "icon" | "width";

//
// Constants.
//

const S = strings.overlay;
const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;
const STEPS = 16;

/** How long the overlay stays after the last change (T194's 1.5 s), and the least time it rests
 *  at its place once out. */
const STAY_S = 1.5;
const REST_S = 1;

/** The bar's height (and the notch's), the two screens, the notch's width, how much is shown. */
const BAR = 28;
const BAR_W = 1440;
const NOTCH_SCREEN_W = 1512;
const NOTCH_W = 200;
const SHOWN_H = 300;

/** The pill at rest: the liquid pill's size, 8 pt under the bar. */
const PILL = { w: LIQUID_MOTION.width, h: LIQUID_MOTION.height, gap: LIQUID_MOTION.gap };

const STYLES: { value: Style; label: string }[] = [
  { value: "grown", label: "Now-playing motion" },
  { value: "liquid", label: "Liquid pill (T226)" },
];

const STARTS: { value: Start; label: string }[] = [
  { value: "half", label: "From half its size" },
  { value: "icon", label: "From the icon" },
  { value: "width", label: "From its width" },
];

const OUTLINES: { value: string; label: string }[] = [
  { value: "on", label: "Notch outlined" },
  { value: "off", label: "As it is seen" },
];

const DURATIONS = NOW_PLAYING_SPRING_DURATIONS.map(d => ({ value: String(d), label: `${d / 1000} s` }));
const BOUNCES = NOW_PLAYING_SPRING_BOUNCES.map(b => ({ value: String(b), label: b === 0 ? "No bounce" : `Bounce ${b}` }));

/** The moments of the stills, as shares of the spring's time. */
const MOMENTS = [0, 0.1, 0.2, 0.3, 0.45, 0.6, 1];

const CELL_W = 256;

const NOTES = [
  "For the owner (T344): the volume and brightness overlay with the now-playing motion instead of the liquid pill, as you asked when you settled the now-playing panel. The same black pill as the liquid one, 232 by 44 pt, 8 pt under the bar, holding the icon and the level.",
  "The motion is the panel's, as you settled it: a black pill starts inside the bar, where it is not seen (black on black), and grows to its place on a spring of 0.3 s with a bounce of 0.15. Its content is inside it all the way, clipped by it, and fades in with a blur over 0.2 s from 0.1 s, as the panel's content does at 50% overlap (here nothing fades out in the bar). Going back, the content fades out first and the pill shrinks back into the bar.",
  "Changed after your note of 12:20: it grows from half its size, 116 by 22 pt, in the middle of the bar or of the notch, its content at half its size too and growing with it, as the panel's does from the item. The switch keeps the two earlier starts: from the icon (a circle around it, the icon keeping its size, your note of 12:14) and from its width (the first version; around the notch, the notch's own box).",
  "From your note of 12:14: going from volume to brightness while the pill is out, the content changes with the library's CrossFade as it ships (a blur fade, 250 ms); a new level of the same kind updates in place.",
  "Kept from T194 and the liquid pill: it stays 1.5 s after the last change and at least 1 s once at rest. It never takes the focus or a press, nothing changes on hover, and it is announced as a status (\"Volume, 56%\").",
  "Press the buttons to change the volume or the brightness, or mute: both screens show it. The Overlay switch draws the liquid pill instead, unchanged, to compare; its own entries are as they were. The spring's time and bounce can be tried on the switches.",
];

//
// Props.
//

interface StillProps {
  readonly at: number;
  readonly isReturning: boolean;
  readonly change: Change;
  readonly isNotch: boolean;
  readonly start: Start;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Main = tiwi(Column)`
  gap-3
`;

const Notes = tiwi(Column)`
  w-[320px]
  gap-3
`;

const Note = tiwi.text`
  w-[320px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const ScreenCaption = tiwi.text`
  text-xs
  text-secondary
`;

const StillsLayout = tiwi(Column)`
  gap-3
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
`;

// A slice of the desktop at the middle of its top: the black bar and, under it, the top of the
// rounded area and its wallpaper (the desktop's own gradient, as it falls there).
const Cell = tiwi.view`
  relative
  w-[256px]
  h-[104px]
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

// Where the notch is (a prototype's aid: a real notch is not seen).
const Outline = tiwi.view`
  absolute
  rounded-b-[10px]
  corner-continuous
  border
  border-white/25
`;

//
// Component.
//

const percent = (c: Change) => S.percent(c.step / STEPS);
const iconOf = (c: Change): IconData => (c.kind === "brightness" ? sun : c.isMuted || c.step === 0 ? volumeX : c.step <= 6 ? volume1 : volume2);
const said = (c: Change) => (c.kind === "brightness" ? S.brightness(percent(c)) : c.isMuted ? S.volumeMuted : S.volume(percent(c)));

/** Where the pill rests on a screen this wide. */
const restBox = (screenWidth: number): NowPlayingBox => ({ x: (screenWidth - PILL.w) / 2, y: BAR + PILL.gap, w: PILL.w, h: PILL.h });

/** Where it starts: itself at half its size, in the middle of the bar; a circle around its icon;
 *  or, in the bar, its own width, and around the notch, the notch's own box. */
const startBox = (screenWidth: number, isNotch: boolean, start: Start): NowPlayingBox => {
  if (start === "half") return { x: (screenWidth - PILL.w / 2) / 2, y: (BAR - PILL.h / 2) / 2, w: PILL.w / 2, h: PILL.h / 2 };
  const w = start === "icon" ? BAR : isNotch ? NOTCH_W : PILL.w;
  return { x: (screenWidth - w) / 2, y: 0, w, h: BAR };
};

const Still: FC<StillProps> = props => {
  const { at, isReturning, change, isNotch, start } = props;

  return (
    <StillBox role="none">
      <Cell role="none">
        <Wallpaper role="none" style={{ abs: [-(BAR_W - CELL_W) / 2, DESKTOP_BAR.h], w: BAR_W, h: 872 }} />
        <GrownOverlay
          announcement={said(change)}
          icon={iconOf(change)}
          level={change.step / STEPS}
          isMuted={change.isMuted}
          contentKey={change.kind}
          isShown
          from={startBox(CELL_W, isNotch, start)}
          to={restBox(CELL_W)}
          isFromIcon={start === "icon"}
          grow={NOW_PLAYING_GROW}
          hold={{ at, isReturning }}
          testID="grown-still"
        />
        {isNotch ? <Outline role="none" style={{ abs: [(CELL_W - NOTCH_W) / 2, -1], w: NOTCH_W, h: BAR + 1 }} /> : null}
      </Cell>
      <CellCaption>{`${Math.round(at * NOW_PLAYING_GROW.duration)} ms`}</CellCaption>
    </StillBox>
  );
};

const Compare: FC = () => {
  const k = useKnobs({
    style: knob<Style>("grown", ["grown", "liquid"]),
    start: knob<Start>("half", ["half", "icon", "width"]),
    time: knob<string>(String(NOW_PLAYING_GROW.duration), NOW_PLAYING_SPRING_DURATIONS.map(String)),
    bounce: knob<string>(String(NOW_PLAYING_GROW.bounce), NOW_PLAYING_SPRING_BOUNCES.map(String)),
    outline: knob<string>("on", ["on", "off"]),
  });
  const grow: NowPlayingGrow = { ...NOW_PLAYING_GROW, duration: Number(k.time), bounce: Number(k.bounce) };
  const [change, setChange] = useState<Change>({ kind: "volume", step: 9, isMuted: false });
  const [volume, setVolume] = useState({ step: 9, isMuted: false });
  const [brightness, setBrightness] = useState(12);
  // A picture shows the pill at rest; live, it waits for a change.
  const [isShown, setShown] = useState(isSnapshot());
  const shownAt = useRef(0);
  const hide = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(hide.current), []);

  const show = (c: Change) => {
    setChange(c);
    const now = Date.now();
    if (!isShown) {
      shownAt.current = now;
      setShown(true);
    }
    clearTimeout(hide.current);
    const until = Math.max(now + STAY_S * 1000, shownAt.current + (grow.duration / 1000 + REST_S) * 1000);
    hide.current = setTimeout(() => setShown(false), until - now);
  };
  const changeVolume = (by: number) => {
    const step = Math.min(STEPS, Math.max(0, volume.step + by));
    setVolume({ step, isMuted: false });
    show({ kind: "volume", step, isMuted: false });
  };
  const toggleMute = () => {
    const v = { step: volume.step, isMuted: !volume.isMuted };
    setVolume(v);
    show({ kind: "volume", ...v });
  };
  const changeBrightness = (by: number) => {
    const step = Math.min(STEPS, Math.max(0, brightness + by));
    setBrightness(step);
    show({ kind: "brightness", step, isMuted: false });
  };
  const overlay = (screenWidth: number, isNotch: boolean, testID: string) =>
    k.style === "liquid" ? (
      <LiquidOverlay
        announcement={said(change)}
        icon={iconOf(change)}
        level={change.step / STEPS}
        isMuted={change.isMuted}
        isShown={isShown}
        motion={LIQUID_MOTION}
        hasMotion
        hold={isSnapshot() ? { at: 1, isReturning: false } : undefined}
        screenWidth={screenWidth}
        testID={testID}
      />
    ) : (
      <GrownOverlay
        announcement={said(change)}
        icon={iconOf(change)}
        level={change.step / STEPS}
        isMuted={change.isMuted}
        contentKey={change.kind}
        isShown={isShown}
        from={startBox(screenWidth, isNotch, k.start)}
        to={restBox(screenWidth)}
        isFromIcon={k.start === "icon"}
        grow={grow}
        hold={isSnapshot() ? { at: 1, isReturning: false } : undefined}
        testID={testID}
      />
    );

  return (
    <Layout>
      <Main>
        <Controls>
          <ControlLabel>Change</ControlLabel>
          <Button size="small" testID="grown-volume-down" onPress={() => changeVolume(-1)}>Volume Down</Button>
          <Button size="small" testID="grown-volume-up" onPress={() => changeVolume(1)}>Volume Up</Button>
          <Button size="small" testID="grown-mute" onPress={toggleMute}>Mute</Button>
          <Button size="small" testID="grown-brightness-down" onPress={() => changeBrightness(-1)}>Brightness Down</Button>
          <Button size="small" testID="grown-brightness-up" onPress={() => changeBrightness(1)}>Brightness Up</Button>
        </Controls>
        <Controls>
          <ControlLabel>Overlay</ControlLabel>
          <SegmentedControl label="Overlay" options={STYLES} value={k.style} size="small" testID="grown-style" onChange={v => setKnobs({ style: v })} />
          <SegmentedControl label="Start in the bar" options={STARTS} value={k.start} size="small" testID="grown-start" onChange={v => setKnobs({ start: v })} />
          <SegmentedControl label="Notch" options={OUTLINES} value={k.outline} size="small" testID="grown-outline" onChange={v => setKnobs({ outline: v })} />
        </Controls>
        <Controls>
          <ControlLabel>Spring</ControlLabel>
          <SegmentedControl label="Spring's time" options={DURATIONS} value={k.time} size="small" testID="grown-time" onChange={v => setKnobs({ time: v })} />
          <SegmentedControl label="Spring's bounce" options={BOUNCES} value={k.bounce} size="small" testID="grown-bounce" onChange={v => setKnobs({ bounce: v })} />
        </Controls>
        <ScreenCaption>The black bar, 1440 pt</ScreenCaption>
        <Screen role="none" style={{ w: BAR_W, h: SHOWN_H }}>
          <ScreenMask corner="r16" w={BAR_W} h={900} shownHeight={SHOWN_H}>
            <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: BAR_W })} hasDock={false} testID="grown-desktop" />
          </ScreenMask>
          {overlay(BAR_W, false, "grown-bar")}
        </Screen>
        <ScreenCaption>A 14-inch laptop's screen with its notch, 1512 pt</ScreenCaption>
        <Screen role="none" style={{ w: NOTCH_SCREEN_W, h: SHOWN_H }}>
          <ScreenMask corner="r16" w={NOTCH_SCREEN_W} h={982} shownHeight={SHOWN_H}>
            <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: NOTCH_SCREEN_W })} hasDock={false} testID="grown-notch-desktop" />
          </ScreenMask>
          {overlay(NOTCH_SCREEN_W, true, "grown-notch")}
          {k.outline === "on" ? <Outline role="none" style={{ abs: [(NOTCH_SCREEN_W - NOTCH_W) / 2, -1], w: NOTCH_W, h: BAR + 1 }} /> : null}
        </Screen>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const Stills: FC = () => {
  const volume: Change = { kind: "volume", step: 9, isMuted: false };

  return (
    <StillsLayout>
      <StillsNote>Fixed moments of the now-playing motion for the overlay, in milliseconds of its 0.3 s spring (it settles a little after), on a slice of the desktop at the middle of the black bar's lower edge. It grows from half its size, 116 by 22 pt in the middle of the bar or of the notch, its content growing with it. The content fades in from 0.1 s; going back it fades first. Then the second version, from the icon, and the pill at rest with each content.</StillsNote>
      <Caption>In the bar, coming out</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning={false} change={volume} isNotch={false} start="half" />)}
      </Strip>
      <Caption>In the bar, going back</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning change={volume} isNotch={false} start="half" />)}
      </Strip>
      <Caption>Around the notch, coming out</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning={false} change={volume} isNotch start="half" />)}
      </Strip>
      <Caption>Around the notch, going back</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning change={volume} isNotch start="half" />)}
      </Strip>
      <Caption>The second version, from the icon, in the bar, coming out</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning={false} change={volume} isNotch={false} start="icon" />)}
      </Strip>
      <Caption>At rest: volume, muted, brightness</Caption>
      <Strip>
        <Still at={1} isReturning={false} change={volume} isNotch={false} start="half" />
        <Still at={1} isReturning={false} change={{ kind: "volume", step: 9, isMuted: true }} isNotch={false} start="half" />
        <Still at={1} isReturning={false} change={{ kind: "brightness", step: 12, isMuted: false }} isNotch={false} start="half" />
      </Strip>
    </StillsLayout>
  );
};

export const GrownOverlayCompare = entry("Desktop: overlay with the now-playing motion (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 860], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const GrownOverlayStills = entry("Desktop: overlay with the now-playing motion, in stills (compare)", () => <Stills />,
  { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken" });
