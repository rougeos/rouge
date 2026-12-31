// Back and forward by a sideways swipe: how it looks (T973, a design round; the design is
// docs/proposals/back-swipe.md). The entries to try are for two fingers on a touchpad: the two
// looks behind a switch, the arrow's two shapes behind another, and the distances and sizes on sliders.
// One entry opens on each look. The held ones show the looks still, twice each on the way.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { BackSwipeWindow, type ArrowShape, type SwipeLook } from "./backSwipeWindow.tsx";
import type { Swipe, SwipeResult, SwipeValues } from "./useSwipe.ts";

//
// Constants.
//

const GROUP = "Prototypes/Back and forward";

const LOOKS: { value: SwipeLook; label: string }[] = [
  { value: "arrow", label: "A: an arrow at the edge" },
  { value: "follow", label: "B: the page follows" },
];

const SHAPES: { value: ArrowShape; label: string }[] = [
  { value: "round", label: "Round button" },
  { value: "tab", label: "Edge tab" },
];

const VALUES: SwipeValues = { distance: 120, quickDistance: 40, quickSpeed: 600 };

/** The arrow's own size, in either shape. */
const ARROW = 28;

/** How far the tab comes out of the edge. */
const TAB = 48;

const HELD: { look: SwipeLook; shape?: ArrowShape; label: string; swipes: Swipe[] }[] = [
  { look: "arrow", shape: "tab", label: "A, the edge tab: halfway, then where lifting goes back", swipes: [{ way: -1, travel: 60, isArmed: false }, { way: -1, travel: 150, isArmed: true }] },
  { look: "arrow", shape: "tab", label: "A, the edge tab, going forward: halfway, then where lifting goes forward", swipes: [{ way: 1, travel: 60, isArmed: false }, { way: 1, travel: 150, isArmed: true }] },
  { look: "arrow", label: "A, the round button: halfway, then where lifting goes back", swipes: [{ way: -1, travel: 60, isArmed: false }, { way: -1, travel: 150, isArmed: true }] },
  { look: "follow", label: "B: the page follows, going back: a quarter of the way, then three quarters", swipes: [{ way: -1, travel: 117, isArmed: true }, { way: -1, travel: 350, isArmed: true }] },
  { look: "follow", label: "B: going forward: a quarter of the way, then three quarters", swipes: [{ way: 1, travel: 117, isArmed: true }, { way: 1, travel: 350, isArmed: true }] },
];

const HOW = "Swipe with two fingers sideways over the window: right goes back, left goes forward, and it counts when you lift. Move back before you lift, or press Escape, to take it back. Over the row of cards the same stroke scrolls the row, unless the row is already at its end.";

const FAKE = "What is fake: the folders. The arrow keys, the mouse's buttons and the menus are left out.";

//
// Props.
//

interface ValueProps {
  readonly label: string;
  readonly value: number;
  readonly unit: string;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  readonly onChange: (value: number) => void;
}

interface TryProps {
  /** The look it opens on. */
  readonly look: SwipeLook;
}

interface HeldProps {
  readonly look: SwipeLook;
  readonly shape: ArrowShape;
  readonly label: string;
  readonly swipes: readonly Swipe[];
  readonly height: number;
}

//
// Style.
//

// The entries fit a focused canvas's stage at 100% beside its thread: 1036 points wide with their
// padding, so the controls are in a column beside the window.
const Layout = tiwi(Column)`
  items-start
  gap-3
`;

const Note = tiwi.text`
  w-[988px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Body = tiwi(Row)`
  items-start
  gap-4
`;

const Side = tiwi(Column)`
  w-[212px]
  items-start
  gap-3
`;

const Field = tiwi(Column)`
  w-full
  gap-1.5
`;

const FieldText = tiwi.text`
  text-xs
  text-secondary
`;

const Pair = tiwi(Row)`
  gap-6
`;

//
// Component.
//

const Value: FC<ValueProps> = props => {
  const { label, value, unit, min, max, step, onChange } = props;
  return (
    <Field>
      <FieldText>{`${label}: ${value} ${unit}`}</FieldText>
      <Slider label={label} value={value} min={min} max={max} step={step} onChange={onChange} />
    </Field>
  );
};

/** What the last swipe was, to set the distances by. */
function said(r: SwipeResult | undefined): string {
  if (!r) {
    return "The last swipe: none yet.";
  }
  const what = r.hasCounted ? (r.way < 0 ? "went back" : "went forward") : "did not count";
  return `The last swipe: ${Math.round(r.travel)} pt, ${Math.round(r.speed)} pt a second at the lift; it ${what}.`;
}

const Try: FC<TryProps> = props => {
  const { look: first } = props;
  const k = useKnobs({ look: knob<SwipeLook>(first, LOOKS.map(l => l.value)), ...VALUES, shape: knob<ArrowShape>("tab", SHAPES.map(s => s.value)), arrow: ARROW, tab: TAB });
  const [result, setResult] = useState<SwipeResult>();
  return (
    <Layout>
      <SegmentedControl label="Look" options={LOOKS} value={k.look} onChange={look => setKnobs({ look })} testID="swipe-look" />
      <Note>{HOW}</Note>
      <Body>
        <BackSwipeWindow key={k.look} look={k.look} values={k} arrowShape={k.shape} arrowSize={k.arrow} tabWidth={k.tab} width={760} height={460} testID="swipe" onResult={setResult} />
        <Side>
          <FieldText className="w-full whitespace-normal" testID="swipe-result">{said(result)}</FieldText>
          <Value label="A swipe counts after" unit="pt" value={k.distance} min={40} max={300} step={10} onChange={distance => setKnobs({ distance })} />
          <Value label="A quick swipe counts after" unit="pt" value={k.quickDistance} min={10} max={150} step={5} onChange={quickDistance => setKnobs({ quickDistance })} />
          <Value label="Quick is, at the lift" unit="pt a second" value={k.quickSpeed} min={200} max={2000} step={100} onChange={quickSpeed => setKnobs({ quickSpeed })} />
          {k.look === "arrow" ? <SegmentedControl label="Shape" options={SHAPES} value={k.shape} onChange={shape => setKnobs({ shape })} testID="swipe-shape" /> : undefined}
          {k.look === "arrow" ? <Value label="The arrow" unit="pt" value={k.arrow} min={16} max={36} step={1} onChange={arrow => setKnobs({ arrow })} /> : undefined}
          {k.look === "arrow" && k.shape === "tab" ? <Value label="The tab's width" unit="pt" value={k.tab} min={24} max={72} step={2} onChange={tab => setKnobs({ tab })} /> : undefined}
        </Side>
      </Body>
      <Note>{FAKE}</Note>
    </Layout>
  );
};

const Held: FC<HeldProps> = props => {
  const { look, shape, label, swipes, height } = props;
  return (
    <Column className="gap-2">
      <FieldText>{label}</FieldText>
      <Pair>
        {swipes.map(s => (
          <BackSwipeWindow key={s.travel} look={look} values={VALUES} arrowShape={shape} arrowSize={ARROW} tabWidth={TAB} width={482} height={height} held={s} testID={`${look}-${shape}-${s.way < 0 ? "back" : "forward"}-${s.travel}`} />
        ))}
      </Pair>
    </Column>
  );
};

export const PageFollows = entry("Back by a swipe: the page on top slides", () => <Try look="follow" />, { group: GROUP, size: [1036, 620], padding: 24, keywords: ["swipe", "gesture", "touchpad", "card"] });

export const BackSwipe = entry("Back by a swipe: to try", () => <Try look="arrow" />, { group: GROUP, size: [1036, 620], padding: 24, keywords: ["swipe", "gesture", "touchpad"] });

export const PageFollowsHeld = entry("Back by a swipe: the page on top, held", () => (
  <Layout>
    {HELD.filter(h => h.look === "follow").map(h => <Held key={h.label} look={h.look} shape="round" label={h.label} swipes={h.swipes} height={300} />)}
  </Layout>
), { group: GROUP, size: [1036, 712], padding: 24, keywords: ["swipe", "gesture", "touchpad", "card"] });

export const BackSwipeHeld = entry("Back by a swipe: the arrow, held", () => (
  <Layout>
    {HELD.filter(h => h.look === "arrow").map(h => <Held key={h.label} look={h.look} shape={h.shape ?? "round"} label={h.label} swipes={h.swipes} height={190} />)}
  </Layout>
), { group: GROUP, size: [1036, 724], padding: 24, keywords: ["swipe", "gesture", "touchpad"] });
