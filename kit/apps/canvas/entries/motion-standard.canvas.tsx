// The standard motion, to feel and compare (T291; the research and the proposal are
// kit/design/motion.md, the values motion-set.ts). Two entries:
//
// - "Motion: the standard set (compare)": seven small real motions, each played by its own
//   buttons, with a set chosen at the top: the three candidates (A, B, C), today's values, and the
//   reference systems' published ones. A tempo for the candidates, slow motion, reduced motion.
// - "Motion: the curves, plotted (compare)": each purpose's curve, place against time, for every
//   candidate and one reference, with the end magnified so that a soft end can be seen.
//
// How each motion is played. A spring is the renderer's own (the `spring` prop): it retargets from
// where it is drawn, keeping its speed, as it would in an app. A cubic curve or a path is stepped
// by the page, every 8 ms, inside `instantly` (as the window animations' page does): the
// framework cannot run it on a change today (a cubic inside 0..1 becomes a spring of its
// duration; an accelerating one does not compile; a path has no class). The readouts say which.
//
// Knobs (for agents and checks; the controls set the same ones): set, tempo, slow, reduce, and one
// boolean per motion: panel, popover, card, toggle, row, notice (true: in, shown, large, on).
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { instantly, notifyOnNextCommit } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl, Select, Slider, Switch } from "@rouge-kit/components";
import {
  A_BOUNCE, PLACES, PURPOSES, SETS, SLOW, STAGE, STANDARD_ID, TEMPOS, at, describe, isRendererCurve, reduced, scaled, setById, springsWithBounce, stats, summary,
  type Curve, type MotionSet, type PurposeId, type Tempo, type Use,
} from "./motion-set.ts";

//
// Types.
//

type Ink = "accent" | "warning" | "violet" | "positive" | "neutral" | "danger";

type CellKey = "panel" | "popover" | "card" | "toggle" | "row" | "notice";

/** A moving part of a motion: which purpose's curves it takes, for place and size or for fading. */
interface Channel {
  readonly purpose: PurposeId;
  readonly part: "space" | "fade";
}

type Channels = Readonly<Record<string, Channel>>;

interface Played {
  /** Each channel's progress from out (0) to in (1); a spring channel is at its target, and the
   *  renderer moves it. */
  readonly p: Readonly<Record<string, number>>;
  /** Each channel's curve for the way it is going now. */
  readonly curves: Readonly<Record<string, Curve>>;
  readonly isOn: boolean;
  readonly play: (isIn: boolean) => void;
}

interface Settings {
  readonly set: MotionSet;
  readonly factor: number;
  readonly isReduced: boolean;
}

//
// Constants.
//

const GROUP = "Foundations/Motion";
const DEFAULTS = {
  set: knob<string>(STANDARD_ID, SETS.map((s) => s.id)),
  tempo: knob<Tempo>("proposed", ["quicker", "proposed", "calmer"]),
  slow: knob<boolean>(false, [true, false]),
  reduce: knob<boolean>(false, [true, false]),
  bounce: knob<number>(A_BOUNCE, [0, 0.05, 0.1, 0.15, 0.2, 0.25, 0.3]),
  panel: knob<boolean>(true, [true, false]),
  popover: knob<boolean>(true, [true, false]),
  card: knob<boolean>(true, [true, false]),
  toggle: knob<boolean>(true, [true, false]),
  row: knob<boolean>(true, [true, false]),
  notice: knob<boolean>(true, [true, false]),
};

const SET_OPTIONS = [
  { group: "Candidates" },
  ...SETS.filter((s) => s.kind === "candidate").map((s) => ({ value: s.id, label: s.label })),
  { group: "Today" },
  ...SETS.filter((s) => s.kind === "today").map((s) => ({ value: s.id, label: s.label })),
  { group: "References" },
  ...SETS.filter((s) => s.kind === "reference").map((s) => ({ value: s.id, label: s.label })),
];

const TEMPO_OPTIONS: { value: Tempo; label: string }[] = [
  { value: "quicker", label: "Quicker (×0.8)" },
  { value: "proposed", label: "As proposed" },
  { value: "calmer", label: "Calmer (×1.25)" },
];

/** The plot's time axis and the magnified end's range. */
const PLOT = { w: 560, h: 220, ms: 900, end: { lo: 0.94, hi: 1.03, h: 120 }, dots: 120 };

/** The candidates' and today's ink in the plots, by set id. */
const INKS: Readonly<Record<string, Ink>> = {
  a: "accent", "a-bounce": "warning", b: "violet", c: "positive", today: "neutral",
};

//
// Props.
//

interface MotionCellProps {
  readonly title: string;
  readonly what: string;
  readonly inLabel: string;
  readonly outLabel: string;
  readonly lines: readonly string[];
  readonly testID: string;
  readonly children: ReactNode;
  readonly onPlay: (isIn: boolean) => void;
}

interface CellProps {
  readonly settings: Settings;
  readonly isOn: boolean;
}

interface DragCellProps {
  readonly settings: Settings;
}

interface PlotProps {
  readonly curves: readonly { readonly id: string; readonly ink: Ink; readonly curve: Curve }[];
  readonly lo: number;
  readonly hi: number;
  readonly h: number;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  w-[1260px]
`;

const Controls = tiwi(Row)`
  items-center
  gap-4
  flex-wrap
`;

const BounceControl = tiwi(Row)`
  items-center
  gap-2
`;

const SliderBox = tiwi.view`
  w-[200px]
`;

const Note = tiwi.text`
  w-[960px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Grid = tiwi(Row)`
  flex-wrap
  gap-4
`;

const Cell = tiwi(Column)`
  gap-2
  w-[300px]
`;

const CellTitle = tiwi.text`
  text-sm
  font-semibold
  text-primary
`;

const CellWhat = tiwi.text`
  w-[300px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Stage = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  bg-fill-1
`;

const Buttons = tiwi(Row)`
  gap-2
`;

const Readout = tiwi.text`
  w-[300px]
  text-xs
  text-secondary
  whitespace-normal
`;

const LegendText = tiwi.text`
  text-xs
  text-secondary
`;

const NoticeText = tiwi.text`
  text-xs
  text-secondary
`;

const Desk = tiwi.view`
  absolute
  rounded-md
  bg-fill-2
`;

const Panel = tiwi.view`
  absolute
  rounded-lg
  bg-surface-1
  shadow-floating
`;

const Trigger = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  h-7
  w-24
  rounded-lg
  bg-fill-3
`;

const Label = tiwi.text`
  text-xs
  text-primary
`;

const Popup = tiwi.view`
  absolute
  rounded-xl
  bg-surface-1
  shadow-floating
`;

const PopupLine = tiwi.view`
  h-2
  mx-3
  mt-3
  rounded-full
  bg-fill-3
`;

const Card = tiwi.view`
  absolute
  rounded-xl
  bg-accent-tint
`;

const Track = tiwi.view`
  absolute
  rounded-full
  bg-fill-4
  overflow-hidden
`;

const TrackOn = tiwi.view`
  absolute
  inset-0
  bg-accent
`;

const Thumb = tiwi.view`
  absolute
  rounded-full
  bg-knob
  shadow-floating
`;

const List = tiwi(Column)`
  absolute
  gap-1
`;

const RowBox = tiwi.view`
  relative
  overflow-hidden
`;

const RowFace = tiwi(Row)`
  absolute
  items-center
  px-3
  rounded-md
  bg-surface-1
`;

const Notice = tiwi(Column)`
  absolute
  justify-center
  gap-1
  px-3
  rounded-xl
  bg-surface-1
  shadow-floating
`;

const Dragged = tiwi.view`
  absolute
  flex
  items-center
  justify-center
  rounded-xl
  bg-accent-tint
`;

const PlotBox = tiwi.view`
  relative
  overflow-hidden
  rounded-md
  bg-fill-1
`;

const Rule = tiwi.view`
  absolute
  bg-line-2
`;

const Dot = tiwi.view`
  absolute
  size-[3px]
  rounded-full

  ${{
    ink: {
      accent: "bg-accent",
      warning: "bg-warning",
      violet: "bg-status-violet",
      positive: "bg-positive",
      neutral: "bg-line-3",
      danger: "bg-danger",
    },
  }}
`;

const Legend = tiwi(Row)`
  items-center
  gap-2
`;

const Swatch = tiwi.view`
  size-2
  rounded-full

  ${{
    ink: {
      accent: "bg-accent",
      warning: "bg-warning",
      violet: "bg-status-violet",
      positive: "bg-positive",
      neutral: "bg-line-3",
      danger: "bg-danger",
    },
  }}
`;

const Table = tiwi(Column)`
  gap-1
`;

//
// Component.
//

const lerp = (a: number, b: number, p: number) => a + (b - a) * p;
const clock = () => globalThis.performance?.now?.() ?? Date.now();
const springOf = (c: Curve): [number, number] | undefined => (c.kind === "spring" ? [c.duration, c.bounce] : undefined);

/** The settings the knobs ask for. */
function settingsOf(k: { set: string; tempo: Tempo; slow: boolean; reduce: boolean; bounce: number }): Settings {
  const set = k.set === "a-bounce" ? springsWithBounce(k.bounce) : setById(k.set);
  return { set, factor: (k.slow ? SLOW : 1) * (set.kind === "reference" ? 1 : TEMPOS[k.tempo]), isReduced: k.reduce };
}

/** The use of a purpose under these settings: the set's, reduced if asked, at the tempo and speed. */
function curvesOf(s: Settings, purpose: PurposeId): Use {
  const base = s.set.uses[purpose];
  const u = s.isReduced && purpose !== "follow" ? reduced(base) : base;
  const k = (c: Curve) => scaled(c, s.factor);
  return { space: { in: k(u.space.in), out: k(u.space.out) }, fade: { in: k(u.fade.in), out: k(u.fade.out) } };
}

/**
 * One motion's progress. Its knob says where it is going (true: in). Spring channels are put at
 * their target and the renderer moves them; the others are stepped here from where they are, a
 * reversal taking the share of the curve's duration it has to travel back (as the core turns a
 * tween back). `play` replays a way: if the motion is already there, it first jumps to the other
 * end at once, then goes.
 */
function usePlayed(key: CellKey, isOn: boolean, s: Settings, channels: Channels): Played {
  const curves = Object.fromEntries(Object.entries(channels).map(([name, ch]) => {
    const u = curvesOf(s, ch.purpose)[ch.part];
    return [name, isOn ? u.in : u.out];
  }));
  const target = isOn ? 1 : 0;
  const now = useRef<Record<string, number>>(Object.fromEntries(Object.keys(channels).map((n) => [n, target])));
  const jump = useRef(false);
  const [, setTick] = useState(0);
  const signature = JSON.stringify(curves);

  useEffect(() => {
    const names = Object.keys(channels);
    if (jump.current || isSnapshot()) {
      jump.current = false;
      now.current = Object.fromEntries(names.map((n) => [n, target]));
      instantly(() => setTick((n) => n + 1));
      return;
    }
    const start = { ...now.current };
    const t0 = clock();
    const stepped = names.filter((n) => !isRendererCurve(curves[n]!) && Math.abs((start[n] ?? target) - target) > 1e-9);
    for (const n of names) {
      if (!stepped.includes(n)) {
        now.current[n] = target;
      }
    }
    if (!stepped.length) {
      return;
    }
    const step = () => {
      const t = (clock() - t0) / 1000;
      let isDone = true;
      for (const n of stepped) {
        const c = curves[n]!;
        const from = start[n] ?? target;
        const span = (c.kind === "none" ? 0 : c.duration) * Math.abs(target - from);
        const x = span <= 0 ? 1 : Math.min(1, t / span);
        if (x < 1) {
          isDone = false;
        }
        now.current[n] = x >= 1 ? target : lerp(from, target, at({ ...c, duration: span } as Curve, t));
      }
      instantly(() => setTick((n) => n + 1));
      return isDone;
    };
    const timer = setInterval(() => {
      if (step()) {
        clearInterval(timer);
      }
    }, 8);
    return () => clearInterval(timer);
  }, [isOn, signature]);

  const play = (isIn: boolean) => {
    if (isOn !== isIn) {
      setKnobs({ [key]: isIn });
      return;
    }
    jump.current = true;
    instantly(() => setKnobs({ [key]: !isIn }));
    void Promise.race([notifyOnNextCommit(), new Promise((r) => setTimeout(r, 100))])
      .then(() => new Promise((r) => setTimeout(r, 34)))
      .then(() => setKnobs({ [key]: isIn }));
  };

  // A spring channel is drawn at its target (the renderer moves it); a stepped one where it is.
  const p = Object.fromEntries(Object.keys(channels).map((n) => [n, isRendererCurve(curves[n]!) ? target : now.current[n] ?? target]));
  return { p, curves, isOn, play };
}

/** The readout's lines: each channel's curve for the way it last went, and how it is played. */
function readout(m: Played, names: Readonly<Record<string, string>>): string[] {
  return Object.entries(names).map(([n, label]) => {
    const c = m.curves[n]!;
    const how = c.kind === "none" ? "" : isRendererCurve(c) ? " · renderer" : " · stepped by the page";
    const s = summary(c);
    return `${label} ${m.isOn ? "in" : "out"}: ${describe(c)}${how}${s ? ` · ${s}` : ""}`;
  });
}

const MotionCell: FC<MotionCellProps> = props => {
  const { title, what, inLabel, outLabel, lines, testID, children, onPlay } = props;
  return (
    <Cell testID={testID}>
      <CellTitle>{title}</CellTitle>
      <CellWhat>{what}</CellWhat>
      <Stage style={{ w: STAGE.w, h: STAGE.h }}>{children}</Stage>
      <Buttons>
        <Button size="small" testID={`${testID}-in`} onPress={() => onPlay(true)}>{inLabel}</Button>
        <Button size="small" testID={`${testID}-out`} onPress={() => onPlay(false)}>{outLabel}</Button>
      </Buttons>
      {lines.map((l) => <Readout key={l}>{l}</Readout>)}
    </Cell>
  );
};

const PanelCell: FC<CellProps> = props => {
  const { settings, isOn } = props;
  // The panel fades only under reduced motion, so its fade is stepped only then: stepping a value
  // nothing draws would only make commits that change nothing.
  const m = usePlayed("panel", isOn, settings, settings.isReduced
    ? { slide: { purpose: "move", part: "space" }, fade: { purpose: "move", part: "fade" } }
    : { slide: { purpose: "move", part: "space" } });
  const x = lerp(PLACES.panel.hidden, PLACES.panel.shown, settings.isReduced ? 1 : m.p.slide!);
  const opacity = settings.isReduced ? m.p.fade! : 1;
  return (
    <MotionCell title="A panel from the edge" what="Move: a side panel slides in and out." inLabel="Slide in" outLabel="Slide out"
      lines={readout(m, settings.isReduced ? { fade: "Fade" } : { slide: "Place" })} testID="ms-panel-cell" onPlay={m.play}>
      <Desk style={{ abs: [16, 16], w: 140, h: 88 }} />
      <Panel testID="ms-panel" spring={springOf(m.curves.slide!)} style={{ abs: [x, 0], w: PLACES.panel.w, h: STAGE.h }}>
        <view testID="ms-panel-fade" spring={m.curves.fade && springOf(m.curves.fade)} style={{ w: PLACES.panel.w, h: STAGE.h, opacity }} />
      </Panel>
    </MotionCell>
  );
};

const PopoverCell: FC<CellProps> = props => {
  const { settings, isOn } = props;
  const m = usePlayed("popover", isOn, settings, { zoom: { purpose: "appear", part: "space" }, fade: { purpose: "appear", part: "fade" } });
  const scale = lerp(PLACES.popover.scale, 1, settings.isReduced ? 1 : m.p.zoom!);
  return (
    <MotionCell title="A popover" what="Appear: it fades in with a 4% scale from its trigger, and out." inLabel="Open" outLabel="Close"
      lines={readout(m, settings.isReduced ? { fade: "Fade" } : { zoom: "Scale", fade: "Fade" })} testID="ms-popover-cell" onPlay={m.play}>
      <Trigger style={{ abs: [20, 16] }}><Label>Options</Label></Trigger>
      <view testID="ms-popover" spring={springOf(m.curves.zoom!)} style={{ abs: [20, 50], w: 180, h: 100, scale, transformOrigin: "top left" }}>
        <Popup testID="ms-popover-fade" spring={springOf(m.curves.fade!)} style={{ abs: [0, 0], w: 180, h: 100, opacity: m.p.fade }}>
          <PopupLine style={{ w: 120 }} />
          <PopupLine style={{ w: 90 }} />
          <PopupLine style={{ w: 140 }} />
        </Popup>
      </view>
    </MotionCell>
  );
};

const CardCell: FC<CellProps> = props => {
  const { settings, isOn } = props;
  const m = usePlayed("card", isOn, settings, { size: { purpose: "resize", part: "space" } });
  const [w0, h0] = PLACES.card.small, [w1, h1] = PLACES.card.large;
  return (
    <MotionCell title="A card changing size" what="Resize: it grows and shrinks from its corner." inLabel="Grow" outLabel="Shrink"
      lines={readout(m, { size: "Size" })} testID="ms-card-cell" onPlay={m.play}>
      <Card testID="ms-card" spring={springOf(m.curves.size!)} style={{ abs: [16, 16], w: lerp(w0, w1, m.p.size!), h: lerp(h0, h1, m.p.size!) }} />
    </MotionCell>
  );
};

const ToggleCell: FC<CellProps> = props => {
  const { settings, isOn } = props;
  const m = usePlayed("toggle", isOn, settings, { thumb: { purpose: "state", part: "space" }, color: { purpose: "state", part: "fade" } });
  return (
    <MotionCell title="A toggle" what="State: the thumb moves, the track's color changes." inLabel="On" outLabel="Off"
      lines={readout(m, { thumb: "Thumb", color: "Color" })} testID="ms-toggle-cell" onPlay={m.play}>
      <Track style={{ abs: [124, 66], w: 52, h: 30 }}>
        <TrackOn testID="ms-toggle-color" spring={springOf(m.curves.color!)} style={{ opacity: m.p.color }} />
        <Thumb testID="ms-thumb" spring={springOf(m.curves.thumb!)} style={{ abs: [lerp(PLACES.toggle.off, PLACES.toggle.on, m.p.thumb!), 3], w: 24, h: 24 }} />
      </Track>
    </MotionCell>
  );
};

const RowCell: FC<CellProps> = props => {
  const { settings, isOn } = props;
  const m = usePlayed("row", isOn, settings, {
    height: { purpose: "resize", part: "space" }, slide: { purpose: "dismiss", part: "space" }, fade: { purpose: "dismiss", part: "fade" },
  });
  const h = PLACES.row.h;
  const face = (label: string) => <RowFace style={{ abs: [0, 0], w: 268, h }}><Label>{label}</Label></RowFace>;
  return (
    <MotionCell title="A list row leaving" what="Dismiss: the row slides and fades away while the rows below close the gap (Resize)." inLabel="Restore" outLabel="Remove"
      lines={readout(m, settings.isReduced ? { height: "Height", fade: "Fade" } : { height: "Height", slide: "Place", fade: "Fade" })} testID="ms-row-cell" onPlay={m.play}>
      <List style={{ abs: [16, 12] }}>
        <RowBox style={{ w: 268, h }}>{face("Quarterly report")}</RowBox>
        <RowBox testID="ms-row" spring={springOf(m.curves.height!)} style={{ w: 268, h: lerp(0, h, m.p.height!) }}>
          <view testID="ms-row-slide" spring={springOf(m.curves.slide!)} style={{ abs: [lerp(PLACES.row.slide, 0, settings.isReduced ? 1 : m.p.slide!), 0], w: 268, h }}>
            <view testID="ms-row-fade" spring={springOf(m.curves.fade!)} style={{ w: 268, h, opacity: m.p.fade }}>{face("Draft, to remove")}</view>
          </view>
        </RowBox>
        <RowBox style={{ w: 268, h }}>{face("Budget")}</RowBox>
        <RowBox style={{ w: 268, h }}>{face("Roadmap")}</RowBox>
      </List>
    </MotionCell>
  );
};

const NoticeCell: FC<CellProps> = props => {
  const { settings, isOn } = props;
  const m = usePlayed("notice", isOn, settings, { slide: { purpose: "dismiss", part: "space" }, fade: { purpose: "dismiss", part: "fade" } });
  const x = lerp(PLACES.notice.hidden, PLACES.notice.shown, settings.isReduced ? 1 : m.p.slide!);
  return (
    <MotionCell title="A dismissal" what="Dismiss: a notification is cleared off the end edge, fading; brought back on the way in." inLabel="Bring back" outLabel="Clear"
      lines={readout(m, settings.isReduced ? { fade: "Fade" } : { slide: "Place", fade: "Fade" })} testID="ms-notice-cell" onPlay={m.play}>
      <view testID="ms-notice" spring={springOf(m.curves.slide!)} style={{ abs: [x, 52], w: 220, h: 64 }}>
        <Notice testID="ms-notice-fade" spring={springOf(m.curves.fade!)} style={{ abs: [0, 0], w: 220, h: 64, opacity: m.p.fade }}>
          <Label>Build finished</Label>
          <NoticeText>The nightly image is ready.</NoticeText>
        </Notice>
      </view>
    </MotionCell>
  );
};

const DragCell: FC<DragCellProps> = props => {
  const { settings } = props;
  const c = curvesOf(settings, "follow").space.in;
  const spring = springOf(c) ?? [0.3, 0];
  return (
    <Cell testID="ms-drag-cell">
      <CellTitle>Under the finger</CellTitle>
      <CellWhat>Follow: drag the card sideways and let go; it returns on the set's release spring, from the speed it had.</CellWhat>
      <Stage style={{ w: STAGE.w, h: STAGE.h }}>
        <Dragged testID="ms-drag" drag={{ axis: "x", spring }} style={{ abs: [90, 44], w: 120, h: 80 }}><Label>Drag me</Label></Dragged>
      </Stage>
      <Readout>{`Release: ${describe(c)} · renderer · ${summary(c)}`}</Readout>
      <Readout>The renderer's drag binding hands the release its speed; app code cannot yet hand a gesture's speed to a spring.</Readout>
    </Cell>
  );
};

/** Place against time: one dot every few milliseconds of each curve, the target as a line. */
const Plot: FC<PlotProps> = props => {
  const { curves, lo, hi, h, testID } = props;
  const y = (v: number) => h - ((v - lo) / (hi - lo)) * h;
  const ticks = [100, 200, 300, 400, 500, 600, 700, 800];
  return (
    <PlotBox testID={testID} style={{ w: PLOT.w, h }}>
      {ticks.map((t) => <Rule key={t} style={{ abs: [(t / PLOT.ms) * PLOT.w, 0], w: 1, h, opacity: 0.35 }} />)}
      <Rule style={{ abs: [0, y(1)], w: PLOT.w, h: 1 }} />
      {lo < 0 ? <Rule style={{ abs: [0, y(0)], w: PLOT.w, h: 1, opacity: 0.5 }} /> : undefined}
      {curves.flatMap((c) => Array.from({ length: PLOT.dots + 1 }, (_, i) => {
        const t = (i / PLOT.dots) * PLOT.ms;
        const v = at(c.curve, t / 1000);
        return v < lo || v > hi ? undefined : <Dot key={`${c.id}-${i}`} $ink={c.ink} style={{ abs: [(t / PLOT.ms) * PLOT.w - 1.5, y(v) - 1.5] }} />;
      }))}
    </PlotBox>
  );
};

//
// Entries.
//

export const StandardSet = entry("Motion: the standard set (compare)", () => {
  const k = useKnobs(DEFAULTS);
  const settings = settingsOf(k);
  const playAll = (isIn: boolean) => setKnobs({ panel: isIn, popover: isIn, card: isIn, toggle: isIn, row: isIn, notice: isIn });
  return (
    <Page testID="ms-page">
      <Controls>
        <Select label="Set" options={SET_OPTIONS} value={k.set} size="small" width={300} testID="ms-set" onChange={(v) => setKnobs({ set: v })} />
        <SegmentedControl label="Tempo" options={TEMPO_OPTIONS} value={k.tempo} size="small" isDisabled={settings.set.kind === "reference"} testID="ms-tempo" onChange={(v) => setKnobs({ tempo: v })} />
        {k.set === "a-bounce" ? (
          <BounceControl>
            <LegendText>{`Bounce ${k.bounce.toFixed(2)}`}</LegendText>
            <SliderBox>
              <Slider label="Bounce" value={k.bounce} min={0} max={0.4} step={0.01} ticks={9} size="small" testID="ms-bounce" onChange={(v) => setKnobs({ bounce: +v.toFixed(2) })} />
            </SliderBox>
          </BounceControl>
        ) : undefined}
        <Switch label="Slow motion" isChecked={k.slow} size="small" testID="ms-slow" onChange={(v) => setKnobs({ slow: v })}>{`Slow motion (×${SLOW})`}</Switch>
        <Switch label="Reduced motion" isChecked={k.reduce} size="small" testID="ms-reduce" onChange={(v) => setKnobs({ reduce: v })}>Reduced motion</Switch>
        <Button size="small" testID="ms-all-out" onPress={() => playAll(false)}>All out</Button>
        <Button size="small" testID="ms-all-in" onPress={() => playAll(true)}>All in</Button>
      </Controls>
      <Note testID="ms-source">{settings.set.source}</Note>
      <Note>Springs are the renderer's own and retarget keeping their speed: press a button again mid-way. Cubic curves and paths are stepped by the page every 8 ms, because the framework cannot run them on a change today (a cubic that stays inside 0..1 runs as a spring of its duration; an accelerating one does not compile; a path has no class). Reduced motion is shown as proposed: nothing travels, scales or resizes; fades last at most 180 ms.</Note>
      <Grid>
        <PanelCell settings={settings} isOn={k.panel} />
        <PopoverCell settings={settings} isOn={k.popover} />
        <CardCell settings={settings} isOn={k.card} />
        <ToggleCell settings={settings} isOn={k.toggle} />
        <RowCell settings={settings} isOn={k.row} />
        <NoticeCell settings={settings} isOn={k.notice} />
        <DragCell settings={settings} />
      </Grid>
    </Page>
  );
}, { group: GROUP, size: [1300, 960], padding: 20, center: false });

export const Curves = entry("Motion: the curves, plotted (compare)", () => {
  const k = useKnobs({
    purpose: knob<PurposeId>("move", PURPOSES.map((p) => p.id)),
    way: knob<"in" | "out">("in", ["in", "out"]),
    part: knob<"space" | "fade">("space", ["space", "fade"]),
    reference: knob<string>("swiftui", ["none", ...SETS.filter((s) => s.kind === "reference").map((s) => s.id)]),
    tempo: knob<Tempo>("proposed", ["quicker", "proposed", "calmer"]),
    bounce: DEFAULTS.bounce,
  });
  const shown = SETS.filter((s) => s.kind !== "reference" || s.id === k.reference).map((s) => (s.id === "a-bounce" ? springsWithBounce(k.bounce) : s));
  const curves = shown.map((s) => ({
    id: s.id,
    ink: INKS[s.id] ?? ("danger" as const),
    label: s.label,
    curve: scaled(s.uses[k.purpose][k.part][k.way], s.kind === "reference" ? 1 : TEMPOS[k.tempo]),
  }));
  const purpose = PURPOSES.find((p) => p.id === k.purpose)!;
  return (
    <Page testID="mc-page" style={{ w: 1000 }}>
      <Controls>
        <SegmentedControl label="Purpose" options={PURPOSES.map((p) => ({ value: p.id, label: p.label }))} value={k.purpose} size="small" testID="mc-purpose" onChange={(v) => setKnobs({ purpose: v })} />
        <SegmentedControl label="Way" options={[{ value: "in" as const, label: "In" }, { value: "out" as const, label: "Out" }]} value={k.way} size="small" testID="mc-way" onChange={(v) => setKnobs({ way: v })} />
        <SegmentedControl label="Part" options={[{ value: "space" as const, label: "Place and size" }, { value: "fade" as const, label: "Opacity and color" }]} value={k.part} size="small" testID="mc-part" onChange={(v) => setKnobs({ part: v })} />
        <Select label="Reference" options={[{ value: "none", label: "No reference" }, ...SETS.filter((s) => s.kind === "reference").map((s) => ({ value: s.id, label: s.label }))]} value={k.reference} size="small" width={300} testID="mc-reference" onChange={(v) => setKnobs({ reference: v })} />
        <SegmentedControl label="Tempo" options={TEMPO_OPTIONS} value={k.tempo} size="small" testID="mc-tempo" onChange={(v) => setKnobs({ tempo: v })} />
        <BounceControl>
          <LegendText>{`A+ bounce ${k.bounce.toFixed(2)}`}</LegendText>
          <SliderBox>
            <Slider label="A+ bounce" value={k.bounce} min={0} max={0.4} step={0.01} ticks={9} size="small" testID="mc-bounce" onChange={(v) => setKnobs({ bounce: +v.toFixed(2) })} />
          </SliderBox>
        </BounceControl>
      </Controls>
      <Note>{`${purpose.label}: ${purpose.what} Place against time, 0 to ${PLOT.ms} ms (a line every 100 ms); the line across is the target. At rest means within 0.1% of the travel from then on. Where two sets share a curve, the later one is drawn over the earlier.`}</Note>
      <Plot curves={curves} lo={-0.05} hi={1.12} h={PLOT.h} testID="mc-plot" />
      <Note>{`The end, magnified: ${PLOT.end.lo} to ${PLOT.end.hi} of the travel. A soft end flattens onto the line; a curve that ends at speed meets it at an angle; one that passes it rises above.`}</Note>
      <Plot curves={curves} lo={PLOT.end.lo} hi={PLOT.end.hi} h={PLOT.end.h} testID="mc-end" />
      <Table>
        {curves.map((c) => {
          const s = stats(c.curve);
          return (
            <Legend key={c.id}>
              <Swatch $ink={c.ink} />
              <LegendText>{`${c.label}: ${describe(c.curve)} · 50% at ${s.t50} ms · ${summary(c.curve)}`}</LegendText>
            </Legend>
          );
        })}
      </Table>
    </Page>
  );
}, { group: GROUP, size: [1040, 720], padding: 20, center: false });
