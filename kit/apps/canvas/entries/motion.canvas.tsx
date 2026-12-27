// The motion tokens (kit/design/tokens.md, "Motion"). Each entry plays by itself: a timer in the
// entry changes its state every couple of seconds, and the classes decide what moves, as in an
// app. Replay (or Space) starts the cycle again from rest; Pause holds it.
import { useCallback, useEffect, useState, type FC, type ReactNode } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { addKeyListener, instantly } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

type Cycle = ReturnType<typeof useCycle>;

//
// Props.
//

interface ControlsProps {
  readonly cycle: Cycle;
  readonly note?: string;
}

interface TrackProps {
  readonly label: string;
  readonly note: string;
  readonly children: ReactNode;
}

//
// Style.
//

const ControlBar = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  mb-2
`;

const ControlButton = tiwi.view`
  flex
  items-center
  justify-center
  h-[26px]
  px-3
  rounded-lg
  bg-fill-2
  active:bg-fill-4
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

const Hint = tiwi.text`
  text-xs
  text-secondary
`;

const TrackRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
  h-10
`;

const TrackNames = tiwi.view`
  flex
  flex-col
  w-44
`;

const Rail = tiwi.view`
  flex
  flex-row
  items-center
  w-80
  h-6
  px-1
  rounded-full
  bg-fill-1
`;

const Dot = tiwi.view`
  size-4
  rounded-full
  bg-accent
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-2
`;

// Each spacer's classes are written out here so the compiler sees every one. The dot is pushed
// by a spacer whose width changes, which the renderer animates as layout.
const TimedSpacer = tiwi.view`
  h-4
  transition

  ${{
    width: {
      full: "w-[296px]",
      none: "w-0",
    },
    timing: {
      ms100: `
        duration-100
        ease-in-out
      `,
      ms140: `
        duration-140
        ease-out
      `,
      ms150: `
        duration-150
        ease-out
      `,
      ms250: `
        duration-250
        ease-overshoot
      `,
      ms300: `
        duration-300
        ease-morph
      `,
    },
  }}
`;

const ExitBar = tiwi.view`
  h-4
  w-[312px]
  rounded-full
  bg-accent
  transition
  duration-120
  ease-in
  exit-fade
`;

const Footnote = tiwi.text`
  text-xs
  text-secondary
  mt-2
`;

const SpringSpacer = tiwi.view`
  h-4

  ${{
    width: {
      full: "w-[296px]",
      none: "w-0",
    },
    spring: {
      snappy: "spring-snappy",
      bouncy: "spring-bouncy",
    },
  }}
`;

const PopupArea = tiwi.view`
  flex
  flex-col
  items-start
  h-40
  w-72
`;

const MenuButton = tiwi.view`
  flex
  items-center
  h-7
  px-3
  rounded-lg
  bg-fill-2
`;

const Menu = tiwi.view`
  flex
  flex-col
  w-48
  mt-1
  p-1
  rounded-lg
  bg-surface-1
  shadow-floating
  enter-scale
  exit-fade
`;

const MenuItem = tiwi.view`
  flex
  items-center
  h-7
  px-2
  rounded-md
`;

const PanelRow = tiwi.view`
  flex
  flex-row
  items-start
  gap-6
`;

const Panel = tiwi.view`
  rounded-xl
  bg-fill-2
  spring-snappy

  ${{
    size: {
      large: `
        w-56
        h-32
      `,
      small: `
        w-28
        h-20
      `,
    },
  }}
`;

const LoopRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-10
`;

const LoopItem = tiwi.view`
  flex
  flex-col
  items-center
  gap-2
`;

const Spinner = tiwi.view`
  size-6
  rounded-full
  border-2
  border-line-2
  animate-spin
`;

const SpinnerDot = tiwi.view`
  size-2
  rounded-full
  bg-accent
`;

const Pulse = tiwi.view`
  h-6
  w-16
  rounded-md
  bg-fill-3
  loop-pulse
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

/**
 * A state that flips every `ms` while playing: the entry's motion runs from an ordinary state
 * change made by a timer. `replay` lands back at rest at once, then plays again.
 */
function useCycle(ms: number) {
  // A snapshot holds still, in the "on" state, so it shows the popup, the inserted row and the
  // moved dots.
  const [on, setOn] = useState(isSnapshot());
  const [playing, setPlaying] = useState(!isSnapshot());
  const [run, setRun] = useState(0);
  useEffect(() => {
    if (!playing) return;
    const first = setTimeout(() => setOn(true), 300);
    const t = setInterval(() => setOn((v) => !v), ms);
    return () => { clearTimeout(first); clearInterval(t); };
  }, [playing, ms, run]);
  const replay = useCallback(() => {
    instantly(() => setOn(false));
    setPlaying(true);
    setRun((n) => n + 1);
  }, []);
  useEffect(() => addKeyListener((k) => { if (k.key === " ") replay(); }), [replay]);
  return { on, playing, replay, pause: () => setPlaying((p) => !p) };
}

const Controls: FC<ControlsProps> = props => {
  const { cycle, note } = props;
  return (
    <ControlBar>
      <ControlButton testID="motion-replay" role="button" aria-label="Replay" onPress={cycle.replay}>
        <Label>Replay</Label>
      </ControlButton>
      <ControlButton testID="motion-pause" role="button" aria-label={cycle.playing ? "Pause" : "Play"} onPress={cycle.pause}>
        <Label>{cycle.playing ? "Pause" : "Play"}</Label>
      </ControlButton>
      {note && <Hint>{note}</Hint>}
    </ControlBar>
  );
};

const Track: FC<TrackProps> = props => {
  const { label, note, children } = props;
  return (
    <TrackRow>
      <TrackNames>
        <Label>{label}</Label>
        <Hint>{note}</Hint>
      </TrackNames>
      <Rail>{children}</Rail>
    </TrackRow>
  );
};

//
// Entries.
//

export const Durations = entry("Durations and curves", () => {
  const cycle = useCycle(1600);
  const width = cycle.on ? "full" : "none";
  return (
    <Stack>
      <Controls cycle={cycle} />
      <Track label="hover · 100 ms" note="ease">
        <TimedSpacer $width={width} $timing="ms100" /><Dot />
      </Track>
      {/* The design's exit curve is ease-in: no spring draws it, so it times exits alone (an exit
          is drawn on the exact curve). The bar is there while on, and fades out on that curve. */}
      <Track label="exit · 120 ms" note="ease-in, fading out">
        {cycle.on && <ExitBar />}
      </Track>
      <Track label="scrim · 140 ms" note="ease-out">
        <TimedSpacer $width={width} $timing="ms140" /><Dot />
      </Track>
      <Track label="enter · 150 ms" note="ease-out">
        <TimedSpacer $width={width} $timing="ms150" /><Dot />
      </Track>
      <Track label="toggle · 250 ms" note="overshoot, the switch's">
        <TimedSpacer $width={width} $timing="ms250" /><Dot />
      </Track>
      <Track label="morph · 300 ms" note="ease-morph">
        <TimedSpacer $width={width} $timing="ms300" /><Dot />
      </Track>
      <Footnote>Changes move on a spring of the curve's duration, except an overshooting curve, which plays exactly; entrances and exits play the exact curve.</Footnote>
    </Stack>
  );
}, { group: "Foundations/Motion", size: [640, 400], center: true });

export const Springs = entry("Springs", () => {
  const cycle = useCycle(1800);
  const w = cycle.on ? 296 : 0;
  const width = cycle.on ? "full" : "none";
  return (
    <Stack>
      <Controls cycle={cycle} />
      <Track label="spring-expand" note="0.35 s, bounce 0.25">
        <view spring={[0.35, 0.25]} style={{ w, h: 16 }} /><Dot />
      </Track>
      <Track label="spring-settle" note="0.35 s, bounce 0.15">
        <view spring={[0.35, 0.15]} style={{ w, h: 16 }} /><Dot />
      </Track>
      <Track label="spring-snappy" note="utility: 0.3 s, 0.1">
        <SpringSpacer $width={width} $spring="snappy" /><Dot />
      </Track>
      <Track label="spring-bouncy" note="utility: 0.55 s, 0.45">
        <SpringSpacer $width={width} $spring="bouncy" /><Dot />
      </Track>
    </Stack>
  );
}, { group: "Foundations/Motion", size: [640, 360], center: true });

// A popup that fades and scales in, and fades out: `enter-scale exit-fade` with no motion of its
// own plays on the default enter and exit springs, the standard's Appear (0.25 s in, 0.2 s out).
export const Popup = entry("Popup in and out", () => {
  const cycle = useCycle(1400);
  return (
    <Stack>
      <Controls cycle={cycle} note="enter-scale exit-fade · 0.25 s in, 0.2 s out" />
      <PopupArea>
        <MenuButton>
          <Label>Options ▾</Label>
        </MenuButton>
        {cycle.on && (
          <Menu testID="motion-popup">
            {["Rename", "Duplicate", "Move to…", "Delete"].map((t) => (
              <MenuItem key={t}>
                <Label>{t}</Label>
              </MenuItem>
            ))}
          </Menu>
        )}
      </PopupArea>
    </Stack>
  );
}, { group: "Foundations/Motion", size: [420, 280], center: true });

// Layout animation: a panel changes size on a spring. Rows that enter, leave and move in a list
// are not animated for now (the owner, 2026-12-16: no list animation until it can be done right,
// also while the list scrolls); the rows that were here return with that design (T045).
export const Layout = entry("Layout", () => {
  const cycle = useCycle(1600);
  return (
    <Stack>
      <Controls cycle={cycle} note="spring-snappy panel" />
      <PanelRow>
        <Panel testID="motion-panel" $size={cycle.on ? "large" : "small"} />
      </PanelRow>
    </Stack>
  );
}, { group: "Foundations/Motion", size: [560, 280], center: true });

export const Loops = entry("Loops", () => (
  <LoopRow>
    <LoopItem>
      <Spinner>
        <SpinnerDot />
      </Spinner>
      <Caption>spinner · 1 s</Caption>
    </LoopItem>
    <LoopItem>
      <Pulse />
      <Caption>pulse</Caption>
    </LoopItem>
  </LoopRow>
), { group: "Foundations/Motion", size: "popup" });
