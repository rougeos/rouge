// The system change overlay that comes out of the black menu bar like a liquid (T226), put to the
// owner beside T194's candidates. The first entry is the whole desktop with the black bar (T133)
// at 1440 by 900: buttons make the changes, the knobs set the motion, and a "hold at" slider
// freezes any moment of it. The second sets fixed moments of the motion side by side, coming out
// and going back, then the pill at rest with each content and without motion. The values are
// made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { sun, volume1, volume2, volumeX } from "@rouge-kit/icons";
import { Button, Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { LiquidOverlay } from "./liquidOverlay.tsx";
import { LIQUID_MOTION, type LiquidMotion } from "./liquid-motion.ts";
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

/** Which way a held moment is taken from. */
type HoldDirection = "off" | "out" | "back";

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

const SCREEN_W = 1440;

const HOLD_OPTIONS: { value: HoldDirection; label: string }[] = [
  { value: "off", label: "Moving" },
  { value: "out", label: "Hold: coming out" },
  { value: "back", label: "Hold: going back" },
];

const MOTION_OPTIONS: { value: "on" | "off"; label: string }[] = [
  { value: "on", label: "Motion" },
  { value: "off", label: "No motion" },
];

/** The moments of the stills, as shares of each motion. */
const MOMENTS = [0, 0.15, 0.3, 0.45, 0.6, 0.8, 1];

const CELL_W = 264;

const NOTES = [
  "For the owner (T226): the volume and brightness overlay as a black pill that comes out of the black menu bar, on the desktop whose bar is black and whose desktop is a rounded area under it (T133). The pill and the bar are one material, the bar's own black: at first they are one shape, the pill a bulge of the bar; as it comes down a neck forms at the middle, thins faster as it gets thin, and breaks; the pill springs back to its place, 8 pt under the bar, with a small overshoot, and the bar's edge and the pill's top settle where the neck pulled them. It goes back the other way: the content fades, the pill rises, joins the bar at the middle and is drawn in, and the bar's edge swells a little where it went in.",
  "Drawn by our own GPU code (the framework's liquid scene): the outline is a distance field, the bar's edge and a stadium joined by a smooth minimum that is wide only at the middle; the motion is worked out from the time alone, so the interface does nothing per frame and any moment can be held (the slider). The icon and the level are ordinary elements: they appear at the pill's place when the neck breaks, with a 100 ms fade, and fade before it goes back, so they never stretch with it.",
  "A named exception to \"no entrance motion by default\": the owner asked for it. With reduced motion, or without a GPU, the pill is simply there (No motion). Timing as T194: it stays 1.5 s after the last change, and at least 1 s once at rest; a change while it is out updates it in place. It never takes the focus or a press, and is announced as a status (\"Volume, 56%\").",
  "Press the buttons to change the volume or the brightness, or mute. The knobs: the duration of coming out, the stretch (how far the neck carries the pill past its place before it breaks), the neck's width, the pill's size and its distance under the bar. Hold freezes the motion at a share of coming out or going back.",
];

//
// Props.
//

interface StillProps {
  readonly at: number;
  readonly isReturning: boolean;
  readonly change: Change;
  readonly hasMotion: boolean;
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
  w-[392px]
  gap-3
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Controls = tiwi(Column)`
  gap-1.5
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  w-20
  shrink-0
  text-xs
  text-secondary
`;

const KnobColumns = tiwi(Row)`
  gap-6
`;

const KnobColumn = tiwi(Column)`
  gap-1.5
`;

const SliderBox = tiwi.view`
  w-40
`;

const Value = tiwi.text`
  w-14
  text-xs
  text-tertiary
`;

const Screen = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
  overflow-hidden
`;

const StillsLayout = tiwi(Column)`
  gap-3
`;

const StillsNote = tiwi.text`
  w-[1904px]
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
  w-[264px]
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

//
// Component.
//

const percent = (c: Change) => S.percent(c.step / STEPS);
const iconOf = (c: Change): IconData => (c.kind === "brightness" ? sun : c.isMuted || c.step === 0 ? volumeX : c.step <= 6 ? volume1 : volume2);
const said = (c: Change) => (c.kind === "brightness" ? S.brightness(percent(c)) : c.isMuted ? S.volumeMuted : S.volume(percent(c)));

const Still: FC<StillProps> = props => {
  const { at, isReturning, change, hasMotion } = props;

  return (
    <StillBox role="none">
      <Cell role="none">
        <Wallpaper role="none" style={{ abs: [-(SCREEN_W - CELL_W) / 2, DESKTOP_BAR.h], w: SCREEN_W, h: 872 }} />
        <LiquidOverlay
          announcement={said(change)}
          icon={iconOf(change)}
          level={change.step / STEPS}
          isMuted={change.isMuted}
          isShown
          motion={LIQUID_MOTION}
          hasMotion={hasMotion}
          hold={{ at, isReturning }}
          screenWidth={CELL_W}
        />
      </Cell>
      <CellCaption>{`${Math.round(at * 100)}%`}</CellCaption>
    </StillBox>
  );
};

const Compare: FC = () => {
  const k = useKnobs({
    duration: knob<number>(LIQUID_MOTION.duration),
    stretch: knob<number>(LIQUID_MOTION.stretch),
    neck: knob<number>(LIQUID_MOTION.neck),
    width: knob<number>(LIQUID_MOTION.width),
    height: knob<number>(LIQUID_MOTION.height),
    gap: knob<number>(LIQUID_MOTION.gap),
    motion: knob<"on" | "off">("on", ["on", "off"]),
    hold: knob<HoldDirection>("off", ["off", "out", "back"]),
    at: knob<number>(0.3),
  });
  const motion: LiquidMotion = { ...LIQUID_MOTION, duration: k.duration, backDuration: LIQUID_MOTION.backDuration * k.duration / LIQUID_MOTION.duration, stretch: k.stretch, neck: k.neck, width: k.width, height: k.height, gap: k.gap };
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
    const until = Math.max(now + STAY_S * 1000, shownAt.current + (motion.duration + REST_S) * 1000);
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
  const slider = (name: string, key: string, value: number, min: number, max: number, step: number, unit: string) => (
    <Control>
      <ControlLabel>{name}</ControlLabel>
      <SliderBox role="none">
        <Slider label={name} value={value} min={min} max={max} step={step} size="small" testID={`liquid-${key}`} onChange={v => setKnobs({ [key]: v })} />
      </SliderBox>
      <Value>{`${value}${unit}`}</Value>
    </Control>
  );
  const isHeld = k.hold !== "off";

  return (
    <Layout>
      <Main>
        <Controls>
          <Control>
            <ControlLabel>Change</ControlLabel>
            <Button size="small" testID="liquid-volume-down" onPress={() => changeVolume(-1)}>Volume Down</Button>
            <Button size="small" testID="liquid-volume-up" onPress={() => changeVolume(1)}>Volume Up</Button>
            <Button size="small" testID="liquid-mute" onPress={toggleMute}>Mute</Button>
            <Button size="small" testID="liquid-brightness-down" onPress={() => changeBrightness(-1)}>Brightness Down</Button>
            <Button size="small" testID="liquid-brightness-up" onPress={() => changeBrightness(1)}>Brightness Up</Button>
            <SegmentedControl label="Motion" options={MOTION_OPTIONS} value={k.motion} size="small" testID="liquid-motion" onChange={v => setKnobs({ motion: v })} />
          </Control>
          <KnobColumns role="none">
            <KnobColumn role="none">
              {slider("Duration", "duration", k.duration, 0.3, 1.6, 0.02, " s")}
              {slider("Stretch", "stretch", k.stretch, 0, 24, 1, " pt")}
              {slider("Neck", "neck", k.neck, 0, 24, 1, " pt")}
            </KnobColumn>
            <KnobColumn role="none">
              {slider("Width", "width", k.width, 160, 320, 4, " pt")}
              {slider("Height", "height", k.height, 32, 60, 2, " pt")}
              {slider("Under bar", "gap", k.gap, 2, 24, 1, " pt")}
            </KnobColumn>
            <KnobColumn role="none">
              <Control>
                <ControlLabel>Hold</ControlLabel>
                <SegmentedControl label="Hold" options={HOLD_OPTIONS} value={k.hold} size="small" testID="liquid-hold" onChange={v => setKnobs({ hold: v })} />
              </Control>
              {slider("Hold at", "at", k.at, 0, 1, 0.01, "")}
            </KnobColumn>
          </KnobColumns>
        </Controls>
        <Screen>
          <ScreenMask corner="r16" w={SCREEN_W} h={900}>
            <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", DESKTOP_BAR)} testID="liquid-desktop" />
          </ScreenMask>
          <LiquidOverlay
            announcement={said(change)}
            icon={iconOf(change)}
            level={change.step / STEPS}
            isMuted={change.isMuted}
            isShown={isShown || isHeld}
            motion={motion}
            hasMotion={k.motion === "on"}
            hold={isHeld ? { at: k.at, isReturning: k.hold === "back" } : isSnapshot() ? { at: 1, isReturning: false } : undefined}
            screenWidth={SCREEN_W}
            testID="liquid-overlay"
          />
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
      <StillsNote>Fixed moments of the motion, as shares of its duration (coming out 0.72 s, the neck breaking at 45%; going back 0.5 s), on a slice of the desktop at the middle of the black bar's lower edge. Then the pill at rest with each content, and without motion (reduced motion, no GPU): the same pill, simply there.</StillsNote>
      <Caption>Coming out</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning={false} change={volume} hasMotion />)}
      </Strip>
      <Caption>Going back</Caption>
      <Strip>
        {MOMENTS.map(at => <Still key={at} at={at} isReturning change={volume} hasMotion />)}
      </Strip>
      <Caption>At rest: volume, muted, brightness; then each without motion</Caption>
      <Strip>
        <Still at={1} isReturning={false} change={volume} hasMotion />
        <Still at={1} isReturning={false} change={{ kind: "volume", step: 9, isMuted: true }} hasMotion />
        <Still at={1} isReturning={false} change={{ kind: "brightness", step: 12, isMuted: false }} hasMotion />
        <Still at={1} isReturning={false} change={volume} hasMotion={false} />
        <Still at={1} isReturning={false} change={{ kind: "volume", step: 9, isMuted: true }} hasMotion={false} />
        <Still at={1} isReturning={false} change={{ kind: "brightness", step: 12, isMuted: false }} hasMotion={false} />
      </Strip>
    </StillsLayout>
  );
};

export const LiquidOverlayCompare = entry("Desktop: overlay from the black bar (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1080], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const LiquidOverlayStills = entry("Desktop: overlay from the black bar, the motion in stills (compare)", () => <Stills />,
  { group: GROUP, size: [1952, 560], padding: 24, background: "sunken" });
