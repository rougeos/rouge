// One direction's opacity on the window animations' page (T183): where the fade starts or ends,
// its delay, its own duration (and its share of the movement's), its curve, and a plot of the
// opacity against time with the movement's progress drawn under it in a quieter ink, so that the
// fade can be placed within the movement. The page owns the values (its knobs `openFade` and
// `closeFade`); this only shows them and reports changes.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, Select, Slider } from "@rouge-kit/components";
import {
  CUSTOM_POINTS, FADE_CURVES, REST, planSettle, poseAt, scrubSpan, springAt,
  type Bezier, type Direction, type Fade, type FadeCurve, type Plan,
} from "./motion.ts";

//
// Constants.
//

/** The plot's height and the room kept above 1 and below 0 for a bounce, in points. */
const PLOT_H = 64;
const PLOT_PAD = 8;
/** A sample every this many points across the plot, each drawn as a stroke this wide, so that
 *  the strokes join into a line. */
const SAMPLE_EVERY = 2;

//
// Props.
//

interface OpacityControlsProps {
  readonly direction: Direction;
  /** The fade as it is now: set from the page, or the kind's own. */
  readonly fade: Fade;
  /** The side's plan at 1×, with this fade: what the plot draws. */
  readonly plan: Plan;
  /** The movement's duration, in seconds, for the fade's share of it. */
  readonly movement: number;
  /** The plot's width, in points. */
  readonly width: number;
  /** Where the scrubber holds this side, in seconds into the plot; none if it does not. */
  readonly heldAt: number | undefined;
  readonly onChange: (fade: Fade) => void;
  readonly onReset: () => void;
}

interface SliderRowProps {
  readonly label: string;
  readonly value: number;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  /** The value as shown beside the slider. */
  readonly shown: string;
  readonly testID: string;
  readonly onChange: (value: number) => void;
}

interface PlotProps {
  readonly direction: Direction;
  readonly plan: Plan;
  readonly width: number;
  readonly heldAt: number | undefined;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
  w-0
  gap-1
  p-4
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
`;

const Header = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const Heading = tiwi.text`
  grow
  text-xs
  font-semibold
  text-primary
`;

const Line = tiwi(Row)`
  items-center
  gap-2
  h-6
`;

const Label = tiwi.text`
  w-24
  shrink-0
  text-xs
  text-secondary
`;

const Cell = tiwi.view`
  grow
  min-w-0
`;

const Value = tiwi.text`
  w-24
  shrink-0
  text-xs
  text-primary
  tabular-nums
  text-end
`;

const Chart = tiwi.view`
  relative
  overflow-hidden
  h-16
  mt-1
  rounded-md
  corner-continuous
  bg-fill-1
`;

const Mark = tiwi.view`
  absolute

  ${{
    series: {
      opacity: `bg-accent`,
      movement: `bg-line-3`,
      guide: `bg-line-1`,
      held: `bg-line-3`,
    },
  }}
`;

const Legend = tiwi(Row)`
  items-center
  gap-1.5
  h-5
`;

const Swatch = tiwi.view`
  w-3
  h-0.5
  rounded-full

  ${{
    series: {
      opacity: `bg-accent`,
      movement: `bg-line-3`,
    },
  }}
`;

const LegendText = tiwi.text`
  text-xs
  text-secondary
`;

const Span = tiwi.text`
  grow
  text-xs
  text-secondary
  tabular-nums
  text-end
`;

//
// Component.
//

const SliderRow: FC<SliderRowProps> = props => {
  const { label, value, min, max, step, shown, testID, onChange } = props;

  return (
    <Line>
      <Label>{label}</Label>
      <Cell>
        <Slider value={value} min={min} max={max} step={step} label={label} size="small" testID={testID} onChange={onChange} />
      </Cell>
      <Value>{shown}</Value>
    </Line>
  );
};

/** Opacity (accent) and the movement's progress (quieter) against time, both read as how far
 *  toward shown: rising when opening, falling when closing. */
const Plot: FC<PlotProps> = props => {
  const { direction, plan, width, heldAt } = props;
  const rest = { ...REST, pivot: plan.hidden.pivot };
  const [from, to] = direction === "open" ? [plan.hidden, rest] : [rest, plan.hidden];
  const moving = plan.springs.zoom ?? plan.springs.travel ?? plan.springs.tilt;
  const total = Math.max(planSettle(plan), scrubSpan(plan), 0.05);
  const count = Math.max(2, Math.floor(width / SAMPLE_EVERY));
  const yOf = (v: number) => PLOT_PAD + (1 - v) * (PLOT_H - 2 * PLOT_PAD);
  const xOf = (t: number) => (t / total) * (width - SAMPLE_EVERY);
  const times = Array.from({ length: count + 1 }, (_, i) => (total * i) / count);
  const opacity = times.map((t) => poseAt(from, to, plan.springs, t, plan.fade).opacity);
  const movement = times.map((t) => {
    const m = moving ? springAt(moving, t) : t > 0 ? 1 : 0;
    return direction === "open" ? m : 1 - m;
  });
  // Each sample is a short upright stroke from the previous value to its own, so that a steep
  // stretch of a curve is drawn whole; level samples in a row join into one stroke, so that a
  // curve at rest costs one element, not one a sample.
  const strokes = (values: number[]) => values.reduce<{ x: number; w: number; top: number; h: number }[]>((out, v, i) => {
    const a = yOf(v), b = yOf(values[Math.max(0, i - 1)]);
    const top = Math.round(2 * Math.min(PLOT_H - 2, Math.max(0, Math.min(a, b)))) / 2;
    const h = Math.round(2 * (Math.min(PLOT_H, Math.max(top + 2, Math.max(a, b) + 1)) - top)) / 2;
    const last = out.at(-1);
    if (last && last.top === top && last.h === h) {
      last.w = xOf(times[i]) + SAMPLE_EVERY - last.x;
      return out;
    }
    return [...out, { x: xOf(times[i]), w: SAMPLE_EVERY, top, h }];
  }, []);

  return (
    <Column>
      <Chart testID={`wa-${direction}-fade-plot`} style={{ w: width }}>
        <Mark $series="guide" style={{ abs: [0, yOf(1)], w: width, h: 1 }} />
        <Mark $series="guide" style={{ abs: [0, yOf(0)], w: width, h: 1 }} />
        {heldAt === undefined ? null : <Mark $series="held" style={{ abs: [xOf(Math.min(heldAt, total)), 0], w: 1, h: PLOT_H }} />}
        {strokes(movement).map((s, i) => <Mark key={`m${i}`} $series="movement" style={{ abs: [s.x, s.top], w: s.w, h: s.h }} />)}
        {strokes(opacity).map((s, i) => <Mark key={`o${i}`} $series="opacity" style={{ abs: [s.x, s.top], w: s.w, h: s.h }} />)}
      </Chart>
      <Legend>
        <Swatch $series="opacity" />
        <LegendText>Opacity</LegendText>
        <Swatch $series="movement" />
        <LegendText>Movement</LegendText>
        <Span>{`0 to ${Math.round(total * 1000)} ms at 1×`}</Span>
      </Legend>
    </Column>
  );
};

export const OpacityControls: FC<OpacityControlsProps> = props => {
  const { direction, fade, plan, movement, width, heldAt, onChange, onReset } = props;
  const id = (name: string) => `wa-${direction}-fade-${name}`;
  const ms = (s: number) => `${Math.round(s * 1000)} ms`;
  const share = movement > 0 ? `${Math.round((fade.duration / movement) * 100)}%` : "–";
  const setPoint = (i: number) => (v: number) => onChange({ ...fade, points: fade.points.map((p, j) => (j === i ? v : p)) as Bezier });
  const pickCurve = (value: string) => {
    const curve = value as FadeCurve;
    // Custom starts from the curve it replaces, so that it can be bent from there.
    const named = FADE_CURVES.find((c) => c.value === fade.curve)?.points;
    onChange({ ...fade, curve, points: curve === "custom" && fade.curve !== "custom" ? [...(named ?? CUSTOM_POINTS)] as Bezier : fade.points });
  };
  const isOpening = direction === "open";

  return (
    <Layout>
      <Header>
        <Heading>{isOpening ? "Opening opacity" : "Closing opacity"}</Heading>
        <Button size="small" testID={id("reset")} onPress={onReset}>Reset opacity</Button>
      </Header>
      <SliderRow label={isOpening ? "Start opacity" : "End opacity"} value={fade.hidden} min={0} max={1} step={0.01} shown={fade.hidden.toFixed(2)} testID={id("hidden")} onChange={(v) => onChange({ ...fade, hidden: v })} />
      <SliderRow label="Delay" value={fade.delay} min={0} max={0.5} step={0.005} shown={ms(fade.delay)} testID={id("delay")} onChange={(v) => onChange({ ...fade, delay: v })} />
      <SliderRow label="Duration" value={fade.duration} min={0} max={1} step={0.005} shown={`${ms(fade.duration)} · ${share}`} testID={id("duration")} onChange={(v) => onChange({ ...fade, duration: v })} />
      <Line>
        <Label>Curve</Label>
        <Cell>
          <Select label={isOpening ? "Opening opacity curve" : "Closing opacity curve"} options={FADE_CURVES.map((c) => ({ value: c.value, label: c.label }))} value={fade.curve} size="small" testID={id("curve")} onChange={pickCurve} />
        </Cell>
      </Line>
      {fade.curve === "custom" ? (
        <Column>
          <SliderRow label="First point x" value={fade.points[0]} min={0} max={1} step={0.01} shown={fade.points[0].toFixed(2)} testID={id("x1")} onChange={setPoint(0)} />
          <SliderRow label="First point y" value={fade.points[1]} min={-0.5} max={1.5} step={0.01} shown={fade.points[1].toFixed(2)} testID={id("y1")} onChange={setPoint(1)} />
          <SliderRow label="Second point x" value={fade.points[2]} min={0} max={1} step={0.01} shown={fade.points[2].toFixed(2)} testID={id("x2")} onChange={setPoint(2)} />
          <SliderRow label="Second point y" value={fade.points[3]} min={-0.5} max={1.5} step={0.01} shown={fade.points[3].toFixed(2)} testID={id("y2")} onChange={setPoint(3)} />
        </Column>
      ) : null}
      <Plot direction={direction} plan={plan} width={width} heldAt={heldAt} />
    </Layout>
  );
};
