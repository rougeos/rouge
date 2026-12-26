// Back and forward by a sideways swipe: how it looks (T973, a design round; the design is
// docs/proposals/back-swipe.md). The first entry is to try with two fingers on a touchpad: the two
// looks behind a switch, and the distances on sliders. The second is the looks held still, twice each
// on the way.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { BackSwipeWindow, type SwipeLook } from "./backSwipeWindow.tsx";
import type { Swipe, SwipeResult, SwipeValues } from "./useSwipe.ts";

//
// Constants.
//

const GROUP = "Prototypes/Back and forward";

const LOOKS: { value: SwipeLook; label: string }[] = [
  { value: "arrow", label: "A: an arrow at the edge" },
  { value: "follow", label: "B: the page follows" },
];

const VALUES: SwipeValues = { distance: 120, quickDistance: 40, quickSpeed: 600 };

/** The arrow's size in its button of 40 points. */
const ARROW = 28;

const HELD: { look: SwipeLook; label: string; swipes: Swipe[] }[] = [
  { look: "arrow", label: "A: an arrow at the edge, halfway, then where lifting goes back", swipes: [{ way: -1, travel: 60, isArmed: false }, { way: -1, travel: 150, isArmed: true }] },
  { look: "follow", label: "B: the page follows, going back: a quarter of the way, then three quarters", swipes: [{ way: -1, travel: 126, isArmed: true }, { way: -1, travel: 378, isArmed: true }] },
  { look: "follow", label: "B: going forward: a quarter of the way, then three quarters", swipes: [{ way: 1, travel: 126, isArmed: true }, { way: 1, travel: 378, isArmed: true }] },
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

interface HeldProps {
  readonly look: SwipeLook;
  readonly label: string;
  readonly swipes: readonly Swipe[];
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-start
  gap-4
`;

const Note = tiwi.text`
  w-[760px]
  text-xs
  text-secondary
  whitespace-normal
`;

const Values = tiwi(Row)`
  w-[760px]
  gap-6
`;

const Field = tiwi(Column)`
  grow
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

const Try: FC = () => {
  const k = useKnobs({ look: knob<SwipeLook>("arrow", LOOKS.map(l => l.value)), ...VALUES, arrow: ARROW });
  const [result, setResult] = useState<SwipeResult>();
  return (
    <Layout>
      <SegmentedControl label="Look" options={LOOKS} value={k.look} onChange={look => setKnobs({ look })} testID="swipe-look" />
      <Note>{HOW}</Note>
      <BackSwipeWindow key={k.look} look={k.look} values={k} arrowSize={k.arrow} width={760} height={460} testID="swipe" onResult={setResult} />
      <Note testID="swipe-result">{said(result)}</Note>
      <Values>
        <Value label="Counts after" unit="pt" value={k.distance} min={40} max={300} step={10} onChange={distance => setKnobs({ distance })} />
        <Value label="A quick one after" unit="pt" value={k.quickDistance} min={10} max={150} step={5} onChange={quickDistance => setKnobs({ quickDistance })} />
        <Value label="Quick from" unit="pt a second" value={k.quickSpeed} min={200} max={2000} step={100} onChange={quickSpeed => setKnobs({ quickSpeed })} />
        {k.look === "arrow" ? <Value label="The arrow" unit="pt" value={k.arrow} min={16} max={36} step={1} onChange={arrow => setKnobs({ arrow })} /> : undefined}
      </Values>
      <Note>{FAKE}</Note>
    </Layout>
  );
};

const Held: FC<HeldProps> = props => {
  const { look, label, swipes } = props;
  return (
    <Column className="gap-2">
      <FieldText>{label}</FieldText>
      <Pair>
        {swipes.map(s => (
          <BackSwipeWindow key={s.travel} look={look} values={VALUES} arrowSize={ARROW} width={520} height={320} held={s} testID={`${look}-${s.way < 0 ? "back" : "forward"}-${s.travel}`} />
        ))}
      </Pair>
    </Column>
  );
};

export const BackSwipe = entry("Back by a swipe: to try", () => <Try />, { group: GROUP, size: [808, 800], padding: 24, keywords: ["swipe", "gesture", "touchpad"] });

export const BackSwipeHeld = entry("Back by a swipe: the looks, held", () => (
  <Layout>
    {HELD.map(h => <Held key={h.label} look={h.look} label={h.label} swipes={h.swipes} />)}
  </Layout>
), { group: GROUP, size: [1114, 1160], padding: 24, keywords: ["swipe", "gesture", "touchpad"] });
